use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Job {
    pub name: String,
    pub every: Duration,
    pub last_run: Option<Instant>,
}

impl Job {
    /// The caller passes `now`, usually from `Instant::now()`.
    pub fn is_due(&self, now: Instant) -> bool {
        match self.last_run {
            Some(last) => now.saturating_duration_since(last) >= self.every,
            None => true,
        }
    }

    pub fn next_run(&self, now: Instant) -> Instant {
        self.last_run.map_or(now, |last| last + self.every)
    }
}

pub fn due<'a>(jobs: &'a [Job], now: Instant) -> impl Iterator<Item = &'a Job> {
    jobs.iter().filter(move |job| job.is_due(now))
}

pub fn describe(job: &Job) -> String {
    format!("{} runs every {}s (was a thread::sleep loop)", job.name, job.every.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_jobs_are_due() {
        let job = Job { name: "sync".into(), every: Duration::from_secs(5), last_run: None };
        assert!(job.is_due(Instant::now()));
        std::thread::sleep(Duration::from_millis(1));
        assert_eq!(due(&[job], Instant::now()).count(), 1);
    }
}
