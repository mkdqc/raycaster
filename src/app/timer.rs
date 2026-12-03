use std::cell::Cell;
use std::time::Instant;

pub enum TimerPollResult {
    Ready { delta_ms: f32 },
    Remaining { ms_remaining: f32 },
}

pub struct Timer {
    last_instant: Cell<Instant>,
    locked: Cell<bool>,
    hz_s: f32,
}

impl Timer {
    pub fn new(hz_s: f32) -> Self {
        let last_instant = Cell::from(Instant::now());
        Self {
            last_instant,
            hz_s,
            locked: Cell::from(false),
        }
    }

    pub fn hz_s(&self) -> f32 {
        self.hz_s
    }

    pub fn locked(&self) -> bool {
        self.locked.get()
    }

    pub fn poll(&self) -> TimerPollResult {
        if self.locked() {
            panic!("Timer was not resetted!!!!!");
        }

        let frametime_s = self.hz_s().recip();
        // inf.recip() is 0.0????? they cooked

        let elapsed_time_s = (Instant::now() - self.last_instant.get()).as_secs_f32();

        if elapsed_time_s >= frametime_s {
            self.locked.set(true);
            TimerPollResult::Ready {
                delta_ms: elapsed_time_s * 1000.0,
            }
        } else {
            TimerPollResult::Remaining {
                ms_remaining: (frametime_s - elapsed_time_s) * 1000.0,
            }
        }
    }

    pub fn reset(&self) {
        self.locked.set(false);
        self.last_instant.set(Instant::now());
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use std::time::Duration;
//
//     #[test]
//     fn test_timer() {
//         let update_interval = Duration::from_millis(1000 / 60); // Call 60 times a second
//         let target_fps = 30; // We're aiming for 30fps
//
//         let mut frames_drawn = 0;
//
//         let mut timer = Timer::new(target_fps);
//
//         for _ in 0..61 {
//             if let PollResult::Ready { delta_ms } = timer.poll() {
//                 frames_drawn += 1;
//             }
//             std::thread::sleep(update_interval);
//         }
//
//         // It should draw 30 frames in a second
//         assert!(frames_drawn >= 30);
//     }
// }
