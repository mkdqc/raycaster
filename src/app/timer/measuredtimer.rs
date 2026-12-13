use super::Timer;
use super::TimerPollResult;

use std::time::Instant;

/// A wrapper around timer with an extra average_fps method
pub struct MeasuredTimer {
    timer: Timer,
    earlier: Instant,
    average_fps: f32,
}

impl MeasuredTimer {
    pub fn new(hz_s: f32) -> Self {
        Self {
            timer: Timer::new(hz_s),
            earlier: Instant::now(),
            average_fps: -1.0,
        }
    }

    pub fn average_fps(&self) -> f32 {
        self.average_fps
    }

    pub fn hz_s(&self) -> f32 {
        self.timer.hz_s
    }

    pub fn locked(&self) -> bool {
        self.timer.locked.get()
    }

    pub fn poll(&mut self) -> TimerPollResult {
        let result = self.timer.poll();
        match result {
            TimerPollResult::Ready { .. } => {
                let now = Instant::now();
                let elapsed = now - self.earlier;
                self.earlier = now;

                self.average_fps = elapsed.as_secs_f32().recip();
            }
            TimerPollResult::Remaining { .. } => {}
        };

        result
    }

    pub fn reset(&self) {
        self.timer.reset()
    }
}
