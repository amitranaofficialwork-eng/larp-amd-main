use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Off,
    Report,
    Watchdog,
}

pub(super) fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(
        || match std::env::var("LARP_CARD_WAIT").as_deref().map(str::trim) {
            Ok("0" | "off") => Mode::Off,
            Ok("report") => Mode::Report,
            _ => Mode::Watchdog,
        },
    )
}

pub(super) fn bound() -> Option<Duration> {
    static SECONDS: OnceLock<u64> = OnceLock::new();
    let seconds = *SECONDS.get_or_init(|| {
        std::env::var("LARP_CARD_WAIT_BOUND_S")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(30)
    });
    (seconds != 0).then(|| Duration::from_secs(seconds))
}

fn signalled(result: WAIT_EVENT, timeout: u32) -> Result<bool, WAIT_EVENT> {
    match result {
        WAIT_OBJECT_0 => Ok(true),
        WAIT_TIMEOUT if timeout != INFINITE => Ok(false),
        other => Err(other),
    }
}

/// A failed wait must never authorize retirement, even with the watchdog off.
pub(super) fn wait_event(event: HANDLE, timeout: u32, what: &str) -> bool {
    // SAFETY: the caller owns this event for the duration of the wait.
    signalled(unsafe { WaitForSingleObject(event, timeout) }, timeout)
        .unwrap_or_else(|err| super::fail(format_args!("card wait for {what} failed ({:#x})", err.0)))
}

#[test]
fn only_a_signalled_event_completes_a_wait() {
    use windows::Win32::Foundation::WAIT_FAILED;
    for timeout in [1000, INFINITE] {
        assert_eq!(signalled(WAIT_OBJECT_0, timeout), Ok(true));
        assert_eq!(signalled(WAIT_FAILED, timeout), Err(WAIT_FAILED));
    }
    assert_eq!(signalled(WAIT_TIMEOUT, 1000), Ok(false));
    assert_eq!(signalled(WAIT_TIMEOUT, INFINITE), Err(WAIT_TIMEOUT));
}

/// Waits in one-second slices so removal and a stuck GPU are recognized
/// before the title's own watchdog times out.
pub(super) fn wait(event: HANDLE, what: &str, on_slow: impl FnOnce()) {
    let mode = mode();
    let start = Instant::now();
    let bound = bound();
    let mut on_slow = Some(on_slow);
    loop {
        let slice = if mode == Mode::Watchdog {
            1000
        } else {
            INFINITE
        };
        if wait_event(event, slice, what) {
            let elapsed = start.elapsed();
            if elapsed >= Duration::from_secs(1) {
                tracing::warn!(what, ms = elapsed.as_millis() as u64, "card wait ended");
            }
            return;
        }
        // SAFETY: a plain query on the live device.
        if let Some(host) = super::host()
            && unsafe { host.device.GetDeviceRemovedReason() }.is_err()
        {
            super::fail(format_args!(
                "host GPU device removed while waiting for {what}"
            ));
        }
        let elapsed = start.elapsed();
        if bound.is_some_and(|bound| elapsed >= bound) {
            let context = format!(
                "card wait for {what} exceeded LARP_CARD_WAIT_BOUND_S after {} s, submissions started {}, finished {}",
                elapsed.as_secs(),
                super::started(),
                super::finished(),
            );
            crate::stall::say(&context);
            super::fail(format_args!("{context}"));
        }
        if elapsed >= Duration::from_secs(5)
            && let Some(on_slow) = on_slow.take()
        {
            on_slow();
        }
    }
}
