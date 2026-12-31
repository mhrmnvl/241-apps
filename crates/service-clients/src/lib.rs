pub mod academic;
pub mod admission;
pub mod assessment;
mod batch;
pub mod employee;
pub mod identity;
pub mod library;
pub mod presence;
mod provider;
pub mod student;

use std::time::Duration;

pub use batch::fetch_in_batches;

pub use service_kit::ids::MAX_BATCH_IDS;
pub const READ_TIMEOUT: Duration = Duration::from_secs(3);
pub const NESTED_READ_TIMEOUT: Duration = Duration::from_secs(10);
pub const BULK_TIMEOUT: Duration = Duration::from_secs(60);
pub const REFERENCE_TTL: Duration = Duration::from_secs(60);
