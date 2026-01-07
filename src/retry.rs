use rand::random_range;
use std::{fmt::Display, ops::Range, thread::sleep, time::Duration};
use tracing::trace;

pub trait RetryPolicy {
    fn record(&mut self);
    fn retry_on(&self, _error: &impl std::error::Error) -> bool {
        true
    }
    fn again(&self) -> bool;
}

pub trait DelayPolicy {
    fn delay_for(&mut self) -> Duration;
}

#[derive(Clone, Debug)]
pub struct FixedRetryCountPolicy {
    tries: u32,
    max_retry_count: u32,
}

#[derive(Clone, Debug)]
pub struct RetryWithDelayPolicy<R: RetryPolicy, D: DelayPolicy>
where 
    R: RetryPolicy + Display, 
    D: DelayPolicy + Display,
{
    retry: R,
    delay: D,
}

#[derive(Clone, Debug)]
pub struct FixedDurationPolicy {duration: Duration,}

#[derive(Clone, Debug)]
pub struct RandomDurationPolicy {duration_range: Range<Duration>}

#[derive(Clone, Debug)]
pub struct LinearBackoffDurationPolicy {duration: Duration,
        addition: Duration,}

#[derive(Clone, Debug)]
pub struct ExponentialBackoffDurationPolicy {duration: Duration}

// ----------------------------------------------------------------------------

impl Default for FixedRetryCountPolicy {
    fn default() -> Self {
        Self {
            tries: 0,
            max_retry_count: 10,
        }
    }
}

impl Display for FixedRetryCountPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "retrying a maximum of {} times, {} tries so far",
            self.max_retry_count, self.tries,
        )
    }
}

impl RetryPolicy for FixedRetryCountPolicy {
    fn record(&mut self) {
        if self.again() {
            self.tries += 1;
        }
    }

    fn again(&self) -> bool {
        self.tries < self.max_retry_count
    }
}

impl FixedRetryCountPolicy {
    pub fn with_max_retry_count(mut self, max_retry_count: u32) -> Self {
        self.max_retry_count = max_retry_count;
        self
    }
}

// ----------------------------------------------------------------------------

impl<R, D> RetryPolicy for RetryWithDelayPolicy<R, D> 
where 
    R: RetryPolicy + Display, 
    D: DelayPolicy + Display,
{
    fn record(&mut self) {
        trace!(
            "MaxRetryWithDelayPolicy::record => {}, and {}",
            self.retry, self.delay,
        );
        if self.retry.again() {
            self.retry.record();
            sleep(self.delay.delay_for());
        }
    }

    fn again(&self) -> bool {
        self.retry.again()
    }
}

impl<R, D> RetryWithDelayPolicy<R, D> 
where 
    R: RetryPolicy + Display, 
    D: DelayPolicy + Display,
{
    pub fn new(retry: R, delay: D) -> Self {
        Self { retry, delay }
    }
}

// ----------------------------------------------------------------------------

impl Display for FixedDurationPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "delay for {:?}", self.duration)
    }
}

impl DelayPolicy for FixedDurationPolicy {
    fn delay_for(&mut self) -> Duration {
        self.duration
    }
}

impl FixedDurationPolicy {
    pub fn new(delay: Duration) -> Self {
        Self { duration: delay }
    }
}

// ----------------------------------------------------------------------------

impl Display for RandomDurationPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "random delay in range {:?}", self.duration_range)
    }
}

impl DelayPolicy for RandomDurationPolicy {
    fn delay_for(&mut self) -> Duration {
        random_range(self.duration_range.clone())
    }
}

impl RandomDurationPolicy {
    pub fn new(value_range: Range<Duration>) -> Self {
        Self { duration_range: value_range }
    }
}

// ----------------------------------------------------------------------------

impl Display for LinearBackoffDurationPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "delay for {:?}, then add {:?} for the next call", self.duration, self.addition)
    }
}

impl DelayPolicy for LinearBackoffDurationPolicy {
    fn delay_for(&mut self) -> Duration {
        let current_value = self.duration;
        self.duration = self.duration + self.addition;
        current_value
    }
}

impl LinearBackoffDurationPolicy {
    pub fn new(initial_delay: Duration, backoff: Duration) -> Self {
        Self {
            duration: initial_delay,
            addition: backoff,
        }
    }
}

// ----------------------------------------------------------------------------

impl Display for ExponentialBackoffDurationPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "delay for {:?}, then double for next time", self.duration)
    }
}

impl DelayPolicy for ExponentialBackoffDurationPolicy {
    fn delay_for(&mut self) -> Duration {
        let current_value = self.duration;
        self.duration = self.duration + self.duration;
        current_value
    }
}

impl ExponentialBackoffDurationPolicy {
    pub fn new(initial_delay: Duration) -> Self {
        Self {
            duration: initial_delay,
        }
    }
}
