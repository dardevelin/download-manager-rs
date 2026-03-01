//! Cooperative cancellation tokens for download lifecycle management.
//!
//! # Overview
//!
//! A [`CancellationToken`] is a shared, cooperative signal that lets one
//! part of the system request cancellation and other parts observe it.
//! Tokens are cheaply cloneable — every clone shares the same underlying
//! state, so cancelling any clone cancels all of them.
//!
//! # Parent/child hierarchy
//!
//! Call [`CancellationToken::child_token`] to create a child token. Cancelling
//! a parent automatically cancels all of its children; cancelling a child does
//! **not** affect the parent.  This lets you cancel the entire manager
//! (parent) or individual downloads (child) independently.
//!
//! # Usage
//!
//! ```rust
//! use download_manager::CancellationToken;
//!
//! let parent = CancellationToken::new();
//! let child  = parent.child_token();
//!
//! // From an async context, await cancellation:
//! // child.cancelled().await;
//!
//! // From any context, check synchronously:
//! assert!(!child.is_cancelled());
//! parent.cancel();
//! assert!(child.is_cancelled());
//! ```

pub mod token;

#[doc(inline)]
pub use token::CancellationToken;
