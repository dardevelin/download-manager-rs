//! Progress reporting implementations (callback, channel, polling, stream)

pub mod callback;
pub mod channel;
pub mod polling;
pub mod stream;

#[doc(inline)]
pub use callback::CallbackReporter;
#[doc(inline)]
pub use channel::{progress_channel, ChannelReporter};
#[doc(inline)]
pub use polling::{PollingHandle, PollingReporter};
#[doc(inline)]
pub use stream::{ProgressStream, StreamReporter};
