//! Back pressure for Android catalog reads. Audio, login and mutations never
//! queue behind the optional shelves of a search.
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::{Semaphore, SemaphorePermit, oneshot};
use tokio::time::Instant;

/// Claim synchronously, before spawning: tasks can start out of order.
/// Dropping the previous sender cancels its request including queued retries.
#[derive(Default)]
pub struct Latest(Mutex<Option<oneshot::Sender<()>>>);

impl Latest {
    pub fn claim(&self) -> Ticket {
        let (send, receive) = oneshot::channel();
        *self.0.lock().unwrap() = Some(send);
        Ticket(receive)
    }
}

pub struct Ticket(oneshot::Receiver<()>);

impl Ticket {
    pub async fn run<T>(self, work: impl Future<Output = T>) -> Option<T> {
        tokio::select! {
            biased;
            _ = self.0 => None,
            result = work => Some(result),
        }
    }
}

pub struct Catalog {
    search: Lane,
    browse: Lane,
}

impl Default for Catalog {
    fn default() -> Self {
        Self { search: Lane::new(4), browse: Lane::new(3) }
    }
}

impl Catalog {
    pub fn lane(&self, endpoint: &str) -> Option<&Lane> {
        match endpoint {
            "search" | "music/get_search_suggestions" => Some(&self.search),
            "browse" => Some(&self.browse),
            _ => None,
        }
    }
}

pub struct Lane {
    slots: Semaphore,
    pause: Mutex<Option<(Instant, u16)>>,
}

impl Lane {
    fn new(limit: usize) -> Self {
        Self { slots: Semaphore::new(limit), pause: Mutex::new(None) }
    }

    pub fn check(&self) -> Result<(), u16> {
        match *self.pause.lock().unwrap() {
            Some((until, status)) if until > Instant::now() => Err(status),
            _ => Ok(()),
        }
    }

    pub async fn enter(&self) -> Result<SemaphorePermit<'_>, u16> {
        self.check()?;
        let permit = self.slots.acquire().await.expect("catalog lanes are never closed");
        // Another request can receive Retry-After while this one is waiting.
        self.check()?;
        Ok(permit)
    }

    /// A limit applies to all requests of this kind, including new searches.
    /// Fail fast while paused rather than leave old requests queued to burst
    /// at the deadline. Bound untrusted values and use a monotonic clock.
    pub fn observe(&self, status: u16, retry_after: Option<&str>, jitter_ms: u64) {
        let seconds = match (status, retry_after) {
            (429, _) | (503, Some(_)) => retry_after.and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(5).clamp(1, 3600),
            _ => return,
        };
        let until = Instant::now() + Duration::from_secs(seconds) + Duration::from_millis(jitter_ms % 1000);
        let mut pause = self.pause.lock().unwrap();
        if pause.is_none_or(|(old, _)| until > old) {
            *pause = Some((until, status));
        }
    }
}

/// Check decoded chunks as well as Content-Length (which gzip may omit).
pub const MAX_JSON: usize = 16 * 1024 * 1024;

pub fn fits(used: usize, incoming: usize) -> bool {
    used.checked_add(incoming).is_some_and(|size| size <= MAX_JSON)
}
