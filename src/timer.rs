use chrono::{DateTime, Local};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct TimerSpec {
    pub name: String,
    pub duration: Duration,
}

#[derive(Debug, Clone)]
pub struct RunningTimer {
    pub spec: TimerSpec,
    pub started_at: Instant,
    pub wall_start: DateTime<Local>,
}

impl RunningTimer {
    pub fn new(spec: TimerSpec) -> Self {
        Self {
            spec,
            started_at: Instant::now(),
            wall_start: Local::now(),
        }
    }

    pub fn elapsed(&self) -> Duration {
        self.started_at.elapsed()
    }

    pub fn remaining(&self) -> Duration {
        self.spec.duration.saturating_sub(self.elapsed())
    }

    pub fn percent(&self) -> f64 {
        let total = self.spec.duration.as_nanos();
        if total == 0 {
            return 100.0;
        }
        let elapsed = self.elapsed().as_nanos().min(total);
        (elapsed as f64 / total as f64) * 100.0
    }

    pub fn is_finished(&self) -> bool {
        self.elapsed() >= self.spec.duration
    }

    pub fn wall_end(&self) -> DateTime<Local> {
        self.wall_start + chrono::Duration::from_std(self.spec.duration).unwrap_or_default()
    }
}
