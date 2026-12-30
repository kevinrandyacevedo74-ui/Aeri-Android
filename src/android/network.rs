//! Android sends a single snapshot per default route change. Epochs prevent
//! approval for one cellular transfer from authorizing a later connection.
use std::sync::{LazyLock, atomic::{AtomicBool, AtomicU64, Ordering}};
use tokio::sync::watch;
use super::policy;

static STATE: AtomicU64 = AtomicU64::new(0);
static CHANGES: LazyLock<watch::Sender<u64>> = LazyLock::new(|| watch::channel(0).0);
pub static RECONNECTED: AtomicBool = AtomicBool::new(false);
pub static VOICE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn update(value: u64) {
    let old = STATE.swap(value, Ordering::AcqRel);
    if value == old { return; }
    if policy::reconnected(old, value) {
        RECONNECTED.store(true, Ordering::Release);
    }
    CHANGES.send_replace(value);
    super::wake();
}

pub fn route() -> u64 { policy::route(STATE.load(Ordering::Acquire)) }
pub fn repair_allowed() -> bool { policy::repair_allowed(STATE.load(Ordering::Acquire)) }
pub async fn until_repair_paused() {
    let mut rx = CHANGES.subscribe();
    let _ = rx.wait_for(|v| !policy::repair_allowed(*v)).await;
}

pub fn disconnected() -> bool { policy::disconnected(STATE.load(Ordering::Acquire)) }
pub fn mobile() -> bool { policy::cellular(STATE.load(Ordering::Acquire)) }
pub fn enabled() -> bool { STATE.load(Ordering::Acquire) & 2 != 0 }
pub fn saving() -> bool { policy::audio_only(STATE.load(Ordering::Acquire)) }

/// Only race idempotent media reads. If another validated route takes over,
/// let the existing bounded retry loop issue the range on the fresh client.
pub async fn handover(start: u64) {
    let mut rx = CHANGES.subscribe();
    let _ = rx.wait_for(|v| policy::reconnected(start, *v)).await;
}

pub async fn retry(delay: std::time::Duration) {
    let mut rx = CHANGES.subscribe();
    let old = *rx.borrow_and_update();
    let wait = if old & 4 == 0 { std::time::Duration::from_secs(8) } else { delay };
    let _ = tokio::time::timeout(wait, rx.wait_for(|v| *v & 4 != 0 && (*v >> 4 != old >> 4 || old & 4 == 0))).await;
}

pub async fn until_saving() {
    let mut rx = CHANGES.subscribe();
    let _ = rx.wait_for(|v| policy::audio_only(*v)).await;
}

// Only a worker may wait for the native confirmation dialog. No async lock
// or queue lock is held across the prompt.
pub async fn permit(title: String) -> Option<u64> {
    tokio::task::spawn_blocking(move || {
        let permit = super::call("download-permit", &title).ok()?.parse().ok();
        super::music::refresh();
        permit
    }).await.ok().flatten()
}

pub async fn guarded<T>(permit: u64, work: impl Future<Output = anyhow::Result<T>>) -> anyhow::Result<T> {
    let mut rx = CHANGES.subscribe();
    tokio::select! {
        biased;
        _ = rx.wait_for(|s| !policy::permitted(*s, permit)) => {
            anyhow::bail!("{}", crate::tr!("android-download-network"))
        }
        value = work => value,
    }
}
