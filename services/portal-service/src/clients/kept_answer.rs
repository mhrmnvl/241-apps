use std::future::Future;
use std::time::{Duration, Instant};

use service_kit::error::AppError;
use tokio::sync::Mutex;

pub(crate) const DEFAULT_STALE_IF_ERROR_TTL: Duration = Duration::from_hours(1);
const RETRY_AFTER_FAILURE: Duration = Duration::from_secs(30);

struct Kept<T> {
    answer: Option<(T, Instant)>,
    ask_again_at: Option<Instant>,
}

pub(crate) struct KeptAnswer<T> {
    source: &'static str,
    ttl: Duration,
    stale_ttl: Duration,
    kept: Mutex<Kept<T>>,
}

impl<T: Clone> KeptAnswer<T> {
    pub(crate) fn new(source: &'static str, ttl: Duration) -> Self {
        Self {
            source,
            ttl,
            stale_ttl: DEFAULT_STALE_IF_ERROR_TTL,
            kept: Mutex::new(Kept {
                answer: None,
                ask_again_at: None,
            }),
        }
    }

    pub(crate) const fn set_stale_ttl(&mut self, stale_ttl: Duration) {
        self.stale_ttl = stale_ttl;
    }

    pub(crate) async fn get<F>(&self, load: impl FnOnce() -> F + Send) -> Option<T>
    where
        F: Future<Output = Result<T, AppError>> + Send,
    {
        let mut kept = self.kept.lock().await;
        if kept.ask_again_at.is_none_or(|at| at <= Instant::now()) {
            let wait = match load().await {
                Ok(answer) => {
                    kept.answer = Some((answer, Instant::now()));
                    self.ttl
                }
                Err(err) => {
                    tracing::warn!(source = self.source, error = %err, "other app failed; keeping the last answer");
                    self.ttl.min(RETRY_AFTER_FAILURE)
                }
            };
            kept.ask_again_at = Instant::now().checked_add(wait);
        }
        kept.answer
            .as_ref()
            .filter(|(_, loaded_at)| loaded_at.elapsed() <= self.stale_ttl)
            .map(|(answer, _)| answer.clone())
    }
}
