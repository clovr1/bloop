//! A clock the portable code can use anywhere. On Windows and Linux it is `std::time::Instant`; in the browser (the web demo) `Instant::now()`
//! of the standard library does not exist, so there the page tells the program what time it is (`set_now_ms`) before every picture.

#[cfg(not(target_arch = "wasm32"))]
pub use std::time::Instant;

#[cfg(not(target_arch = "wasm32"))]
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    static NOW_US: AtomicU64 = AtomicU64::new(0);

    pub fn set_now_ms(ms: f64) {
        NOW_US.store((ms.max(0.0) * 1000.0) as u64, Ordering::Relaxed);
    }

    pub fn now_ms() -> u64 {
        NOW_US.load(Ordering::Relaxed) / 1000
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Instant(u64);

    impl Instant {
        pub fn now() -> Instant {
            Instant(NOW_US.load(Ordering::Relaxed))
        }
        pub fn elapsed(&self) -> Duration {
            Duration::from_micros(NOW_US.load(Ordering::Relaxed).saturating_sub(self.0))
        }
        pub fn duration_since(&self, earlier: Instant) -> Duration {
            Duration::from_micros(self.0.saturating_sub(earlier.0))
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::{now_ms, set_now_ms, Instant};
