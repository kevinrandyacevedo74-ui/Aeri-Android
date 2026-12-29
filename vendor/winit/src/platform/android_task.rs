//! Optional, thread-local work between Android event dispatches. Unlike redrawing,
//! handling a media button must not require an ANativeWindow.
use std::cell::RefCell;
use std::time::Duration;

type Task = Box<dyn FnMut(bool) -> Option<Duration>>;
thread_local! {
    static TASK: RefCell<Option<Task>> = const { RefCell::new(None) };
}

/// Install work for the native event-loop thread. The argument indicates a
/// paused activity. Return a deadline relative to now, or None to wait for I/O.
pub fn set_poll_task(task: Option<Task>) {
    TASK.with(|slot| *slot.borrow_mut() = task);
}

// Distinguish no installed task from one that can sleep indefinitely.
pub(crate) fn before_poll(paused: bool) -> Option<Option<Duration>> {
    TASK.with(|slot| slot.borrow_mut().as_mut().map(|task| task(paused)))
}

/// Set at activity startup. TV has a dedicated editor for text input.
pub static TV: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Android pauses a visible picture-in-picture activity. It can still render
/// until the window is destroyed or the activity stops.
pub static PICTURE_IN_PICTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn can_draw(resumed: bool, started: bool, window: bool, pip: bool) -> bool {
    window && (resumed || (started && pip))
}
