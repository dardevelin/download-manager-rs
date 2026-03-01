//! Download execution runtimes (async, sync, parallel).
//!
//! # Executor types
//!
//! | Executor | Use when | Status |
//! |---|---|---|
//! | [`AsyncExecutor`] | You already have a tokio runtime and want non-blocking downloads | Scaffold |
//! | [`SyncExecutor`] | CLI tools or environments without an async runtime | Scaffold |
//! | [`ParallelExecutor`] | CPU-bound or blocking I/O workloads on a thread pool | Scaffold |
//!
//! All three executors are currently scaffolds that return immediately with
//! zero bytes. Wiring to the transport/writer pipeline will be added in a
//! future phase.

pub mod async_executor;
pub mod parallel_executor;
pub mod sync_executor;

#[doc(inline)]
pub use async_executor::AsyncExecutor;
#[doc(inline)]
pub use parallel_executor::ParallelExecutor;
#[doc(inline)]
pub use sync_executor::SyncExecutor;
