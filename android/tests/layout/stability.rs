//! Synthetic catalog load. No accounts, network or live services.
use super::load_control::{Catalog, Latest, MAX_JSON, fits};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;
use tokio::time::{advance, timeout};

#[tokio::test(start_paused = true)]
async fn a_new_query_releases_inflight_slots_but_keeps_suggestions_independent() {
    let searches = Latest::default();
    let suggestions = Latest::default();
    let other = suggestions.claim();
    let api = Arc::new(Catalog::default());
    let ticket = searches.claim();
    let copy = api.clone();
    let (tx, rx) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(ticket.run(async move {
        let lane = copy.lane("search").unwrap();
        let mut slots = Vec::new();
        for _ in 0..4 { slots.push(lane.enter().await.unwrap()); }
        tx.send(()).unwrap();
        std::future::pending::<()>().await
    }));
    rx.await.unwrap();
    let next = searches.claim();
    let lane = api.lane("search").unwrap();
    let newest = next.run(async {
        let _permit = lane.enter().await.unwrap();
        17
    });
    assert_eq!(timeout(Duration::from_secs(1), newest).await.unwrap(), Some(17));
    assert!(task.await.unwrap().is_none());
    assert_eq!(other.run(async { 19 }).await, Some(19));
}

#[tokio::test]
async fn bursts_keep_only_the_latest_query_even_when_tasks_start_in_reverse() {
    let latest = Latest::default();
    let batch: Vec<_> = (0..10_000).map(|i| (i, latest.claim())).collect();
    let mut ran = Vec::new();
    for (i, ticket) in batch.into_iter().rev() {
        ticket.run(async { ran.push(i) }).await;
    }
    assert_eq!(ran, [9_999]);
}

#[tokio::test(start_paused = true)]
async fn queued_calls_honor_the_longest_retry_after_and_resume() {
    let api = Catalog::default();
    let search = api.lane("search").unwrap();
    let suggestions = api.lane("music/get_search_suggestions").unwrap();
    let mut busy = Vec::new();
    for _ in 0..4 { busy.push(search.enter().await.unwrap()); }
    let queued = suggestions.enter();
    tokio::pin!(queued);
    assert!(timeout(Duration::from_millis(1), &mut queued).await.is_err());
    search.observe(429, Some("20"), 300);
    search.observe(503, Some("3"), 0);
    drop(busy);
    assert_eq!(queued.await.err(), Some(429));
    assert!(api.lane("browse").unwrap().check().is_ok());
    for name in ["player", "next", "like/like", "playlist/edit", "account/account_menu"] {
        assert!(api.lane(name).is_none());
    }
    advance(Duration::from_secs(20)).await;
    assert_eq!(search.enter().await.err(), Some(429));
    advance(Duration::from_millis(300)).await;
    assert!(suggestions.enter().await.is_ok());
}

#[tokio::test(start_paused = true)]
async fn transient_errors_do_not_block_other_devices_or_pause_forever() {
    let first = Catalog::default();
    let other = Catalog::default();
    let lane = first.lane("browse").unwrap();
    for status in [200, 401, 403, 500, 503] { lane.observe(status, None, 0); }
    assert!(lane.check().is_ok());
    lane.observe(429, None, 0);
    assert_eq!(lane.check(), Err(429));
    assert!(other.lane("browse").unwrap().check().is_ok());
    advance(Duration::from_secs(5)).await;
    assert!(lane.check().is_ok());
    lane.observe(503, Some("999999999"), 0);
    assert_eq!(lane.check(), Err(503));
    advance(Duration::from_secs(3600)).await;
    assert!(lane.check().is_ok());
    lane.observe(429, Some("invalid"), 0);
    advance(Duration::from_secs(5)).await;
    assert!(lane.check().is_ok());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_hundred_clients_keep_independent_limits_under_load() {
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..200 {
        let api = Arc::new(Catalog::default());
        for (endpoint, limit) in [("search", 4), ("browse", 3)] {
            let count = Arc::new(AtomicUsize::new(0));
            for _ in 0..25 {
                let (api, count) = (api.clone(), count.clone());
                tasks.spawn(async move {
                    let _permit = api.lane(endpoint).unwrap().enter().await.unwrap();
                    assert!(count.fetch_add(1, SeqCst) < limit);
                    tokio::task::yield_now().await;
                    count.fetch_sub(1, SeqCst);
                });
            }
        }
    }
    let mut completed = 0;
    while let Some(task) = tasks.join_next().await {
        task.unwrap();
        completed += 1;
    }
    assert_eq!(completed, 10_000);
}

#[test]
fn size_limit_includes_chunked_and_decoded_responses() {
    assert!(fits(0, MAX_JSON));
    assert!(fits(MAX_JSON - 1, 1));
    assert!(!fits(MAX_JSON, 1));
    assert!(!fits(1, usize::MAX));
}
