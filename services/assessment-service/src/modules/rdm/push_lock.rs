use std::sync::Arc;

use platform_core::error::AppError;
use tokio::sync::Semaphore;

pub const RDM_PUSH_BUSY_MESSAGE: &str = "Pengiriman ke RDM sedang berjalan";

pub trait RdmPushLock: Send + Sync {
    fn try_acquire(&self) -> Result<Box<dyn Send + Sync + 'static>, AppError>;
}

#[derive(Debug, Clone)]
pub struct SingleFlightPushLock {
    semaphore: Arc<Semaphore>,
}

impl Default for SingleFlightPushLock {
    fn default() -> Self {
        Self::new()
    }
}

impl SingleFlightPushLock {
    pub fn new() -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(1)),
        }
    }
}

impl RdmPushLock for SingleFlightPushLock {
    fn try_acquire(&self) -> Result<Box<dyn Send + Sync + 'static>, AppError> {
        let permit = Arc::clone(&self.semaphore)
            .try_acquire_owned()
            .map_err(|_| AppError::Conflict {
                code: None,
                message: RDM_PUSH_BUSY_MESSAGE.to_owned(),
            })?;
        Ok(Box::new(permit))
    }
}
