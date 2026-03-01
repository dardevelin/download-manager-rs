//! Extension traits defining the plugin interfaces.
//!
//! Each trait in this module represents a pluggable component of the download
//! pipeline.  Implement one or more to customise behavior:
//!
//! | Trait | Purpose |
//! |---|---|
//! | [`Transport`](transport::Transport) | Fetch data over a protocol (HTTP, FTP, S3, …) |
//! | [`DownloadWriter`](writer::DownloadWriter) | Write downloaded bytes to a destination |
//! | [`IntegrityVerifier`](integrity::IntegrityVerifier) | Verify data with a rolling hash |
//! | [`BandwidthThrottle`](throttle::BandwidthThrottle) | Rate-limit byte transfers |
//! | [`DownloadScheduler`](scheduler::DownloadScheduler) | Control download ordering |
//! | [`BufferAllocator`](allocator::BufferAllocator) | Manage I/O buffers |
//! | [`ProgressObserver`](progress::ProgressObserver) | Receive progress events |
//! | [`ConflictResolver`](conflict::ConflictResolver) | Decide action when files collide |

pub mod transport;
pub mod writer;
pub mod integrity;
pub mod throttle;
pub mod scheduler;
pub mod allocator;
pub mod progress;
pub mod conflict;
