//! Checksum types for integrity verification.

#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::boxed::Box;
#[cfg(all(feature = "alloc", not(feature = "std")))]
use alloc::string::String;

use crate::traits::integrity::IntegrityVerifier;

/// A checksum expectation for verifying downloaded data
///
/// **Note:** This type intentionally does not implement `Clone` because
/// the `Custom` variant contains a trait object (`Box<dyn IntegrityVerifier>`)
/// which cannot be cloned generically.
///
/// # Examples
///
/// ```
/// use download_manager_core::types::checksum::Checksum;
///
/// let checksum = Checksum::Sha256("abc123".into());
/// assert_eq!(checksum.to_string(), "sha256:abc123");
/// ```
#[non_exhaustive]
#[cfg(feature = "alloc")]
pub enum Checksum {
    /// MD5 hex digest
    Md5(String),
    /// SHA-256 hex digest
    Sha256(String),
    /// SHA-512 hex digest
    Sha512(String),
    /// User-provided algorithm and verifier
    Custom {
        /// Name of the algorithm (for display purposes)
        algorithm: String,
        /// Expected hex digest
        expected: String,
        /// The verifier implementation
        verifier: Box<dyn IntegrityVerifier>,
    },
}

#[cfg(feature = "alloc")]
impl core::fmt::Display for Checksum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Md5(h) => write!(f, "md5:{h}"),
            Self::Sha256(h) => write!(f, "sha256:{h}"),
            Self::Sha512(h) => write!(f, "sha512:{h}"),
            Self::Custom {
                algorithm,
                expected,
                ..
            } => {
                write!(f, "{algorithm}:{expected}")
            }
        }
    }
}

#[cfg(feature = "alloc")]
impl core::fmt::Debug for Checksum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Md5(h) => write!(f, "Md5({h})"),
            Self::Sha256(h) => write!(f, "Sha256({h})"),
            Self::Sha512(h) => write!(f, "Sha512({h})"),
            Self::Custom {
                algorithm,
                expected,
                ..
            } => {
                write!(f, "Custom({algorithm}: {expected})")
            }
        }
    }
}

// ── Send + Sync assertion ───────────────────────────────────────────

#[cfg(feature = "alloc")]
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Checksum>();
};
