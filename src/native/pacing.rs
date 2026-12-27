use std::time::{Duration, Instant};
use windows::Win32::{Foundation::*, System::Threading::*, UI::WindowsAndMessaging::*};

/// Wait for a deadline or an input event without spinning or changing the
/// system timer resolution. A missed deadline never causes a burst of frames.
pub struct Pacer {
    timer: Option<HANDLE>,
    deadline: Instant,
}

impl Pacer {
    pub fn new() -> Self {
        let timer = unsafe {
            CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS.0,
            )
            .ok()
        };
        Self {
            timer,
            deadline: Instant::now(),
        }
    }

    pub fn idle(&self) {
        unsafe {
            let _ = MsgWaitForMultipleObjectsEx(None, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }

    pub fn ready(&mut self, fps: u32, force: bool) -> bool {
        let now = Instant::now();
        if !force && now < self.deadline {
            self.wait(self.deadline - now);
            return false;
        }
        let step = Duration::from_secs_f64(1. / f64::from(fps.max(1)));
        if force || self.deadline + step <= now {
            self.deadline = now + step;
        } else {
            self.deadline += step;
        }
        true
    }

    fn wait(&self, duration: Duration) {
        unsafe {
            let ticks = -((duration.as_nanos() / 100).max(1) as i64);
            if let Some(handle) = self.timer
                && SetWaitableTimer(handle, &ticks, 0, None, None, false).is_ok()
            {
                let _ = MsgWaitForMultipleObjectsEx(
                    Some(&[handle]),
                    INFINITE,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                );
                return;
            }
            let ms = duration.as_millis() as u32 + 1;
            let _ = MsgWaitForMultipleObjectsEx(None, ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
}

impl Drop for Pacer {
    fn drop(&mut self) {
        if let Some(timer) = self.timer {
            unsafe {
                let _ = CloseHandle(timer);
            }
        }
    }
}
