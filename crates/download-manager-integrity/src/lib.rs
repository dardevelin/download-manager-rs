//! Integrity verification implementations for download-manager-rs

use std::fmt;

#[cfg(feature = "md5")]
pub mod md5;
#[cfg(feature = "md5")]
#[doc(inline)]
pub use md5::Md5Verifier;

#[cfg(feature = "sha256")]
pub mod sha256;
#[cfg(feature = "sha256")]
#[doc(inline)]
pub use sha256::Sha256Verifier;

#[cfg(feature = "sha512")]
pub mod sha512;
#[cfg(feature = "sha512")]
#[doc(inline)]
pub use sha512::Sha512Verifier;

// ── HexDecodeError ──────────────────────────────────────────────────

/// Error returned when decoding a hexadecimal string fails
///
/// This is an opaque struct — callers inspect errors via `is_*()` query
/// methods rather than matching on variants directly.
#[non_exhaustive]
pub struct HexDecodeError {
    kind: HexDecodeErrorKind,
    backtrace: std::backtrace::Backtrace,
}

/// Private error kinds — not part of the public API.
enum HexDecodeErrorKind {
    OddLength,
    InvalidCharacter { offset: usize },
}

impl HexDecodeError {
    // ── Private constructor ──

    fn new(kind: HexDecodeErrorKind) -> Self {
        Self {
            kind,
            backtrace: std::backtrace::Backtrace::capture(),
        }
    }

    // ── Crate-visible constructors ──

    /// Create an "odd length" error
    pub(crate) fn odd_length() -> Self {
        Self::new(HexDecodeErrorKind::OddLength)
    }

    /// Create an "invalid character" error at the given byte offset
    pub(crate) fn invalid_character(offset: usize) -> Self {
        Self::new(HexDecodeErrorKind::InvalidCharacter { offset })
    }

    // ── Query methods ──

    /// Returns `true` if the hex string had an odd number of characters
    #[must_use]
    pub fn is_odd_length(&self) -> bool {
        matches!(self.kind, HexDecodeErrorKind::OddLength)
    }

    /// Returns `true` if the hex string contained a non-hex character
    #[must_use]
    pub fn is_invalid_character(&self) -> bool {
        matches!(self.kind, HexDecodeErrorKind::InvalidCharacter { .. })
    }

    // ── Contextual accessors ──

    /// Returns the byte offset of the invalid character, or `None` if this is an `OddLength` error
    #[must_use]
    pub fn offset(&self) -> Option<usize> {
        match &self.kind {
            HexDecodeErrorKind::InvalidCharacter { offset } => Some(*offset),
            HexDecodeErrorKind::OddLength => None,
        }
    }

    /// Returns the captured backtrace
    pub fn backtrace(&self) -> &std::backtrace::Backtrace {
        &self.backtrace
    }
}

impl fmt::Debug for HexDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = f.debug_struct("HexDecodeError");
        match &self.kind {
            HexDecodeErrorKind::OddLength => {
                s.field("kind", &"OddLength");
            }
            HexDecodeErrorKind::InvalidCharacter { offset } => {
                s.field("kind", &"InvalidCharacter").field("offset", offset);
            }
        }
        s.finish_non_exhaustive()
    }
}

impl fmt::Display for HexDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            HexDecodeErrorKind::OddLength => write!(f, "hex string has odd length"),
            HexDecodeErrorKind::InvalidCharacter { offset } => {
                write!(f, "invalid hex character at byte offset {offset}")
            }
        }
    }
}

impl std::error::Error for HexDecodeError {}

/// Lossy clone: backtrace is not preserved
impl Clone for HexDecodeError {
    fn clone(&self) -> Self {
        Self {
            kind: match &self.kind {
                HexDecodeErrorKind::OddLength => HexDecodeErrorKind::OddLength,
                HexDecodeErrorKind::InvalidCharacter { offset } => {
                    HexDecodeErrorKind::InvalidCharacter { offset: *offset }
                }
            },
            backtrace: std::backtrace::Backtrace::disabled(),
        }
    }
}

/// Discriminant-based comparison; variant payloads are not compared
impl PartialEq for HexDecodeError {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(&self.kind) == core::mem::discriminant(&other.kind)
    }
}

impl Eq for HexDecodeError {}

// ── decode_hex utility ──────────────────────────────────────────────

/// Decode a hexadecimal string into bytes
///
/// Returns an error if the string has an odd length or contains
/// non-hexadecimal characters.
pub(crate) fn decode_hex(hex: &str) -> Result<Vec<u8>, HexDecodeError> {
    if hex.len() % 2 != 0 {
        return Err(HexDecodeError::odd_length());
    }

    hex.as_bytes()
        .chunks(2)
        .enumerate()
        .map(|(i, pair)| {
            let high = hex_val(pair[0], i * 2)?;
            let low = hex_val(pair[1], i * 2 + 1)?;
            Ok(high << 4 | low)
        })
        .collect()
}

/// Convert a single ASCII hex digit to its numeric value
fn hex_val(byte: u8, offset: usize) -> Result<u8, HexDecodeError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(HexDecodeError::invalid_character(offset)),
    }
}

// ── Send + Sync assertion ───────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<HexDecodeError>();
};

// ── Tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    mod hex_decode_tests {
        use super::*;

        #[test]
        fn decode_hex_valid() {
            let bytes = decode_hex("48656c6c6f").unwrap();
            assert_eq!(bytes, b"Hello");
        }

        #[test]
        fn decode_hex_empty() {
            let bytes = decode_hex("").unwrap();
            assert!(bytes.is_empty());
        }

        #[test]
        fn decode_hex_odd_length() {
            let err = decode_hex("abc").unwrap_err();
            assert!(err.is_odd_length());
            assert!(!err.is_invalid_character());
            assert!(err.offset().is_none());
        }

        #[test]
        fn decode_hex_invalid_character() {
            let err = decode_hex("zz").unwrap_err();
            assert!(!err.is_odd_length());
            assert!(err.is_invalid_character());
            assert_eq!(err.offset(), Some(0));
        }

        #[test]
        fn decode_hex_invalid_character_at_offset() {
            let err = decode_hex("abcXyz").unwrap_err();
            assert!(err.is_invalid_character());
            assert_eq!(err.offset(), Some(3));
        }
    }

    #[cfg(feature = "sha256")]
    mod sha256_tests {
        use crate::Sha256Verifier;
        use download_manager_core::traits::integrity::IntegrityVerifier;

        #[test]
        fn sha256_verify_known_data() {
            // SHA-256 of "hello world"
            let expected = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
            let mut verifier = Sha256Verifier::new(expected).unwrap();
            verifier.update(b"hello world");
            assert!(verifier.verify());
        }

        #[test]
        fn sha256_incremental_update() {
            let expected = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
            let mut verifier = Sha256Verifier::new(expected).unwrap();
            verifier.update(b"hello ");
            verifier.update(b"world");
            assert!(verifier.verify());
        }

        #[test]
        fn sha256_wrong_hash_fails() {
            let mut verifier = Sha256Verifier::new(
                "0000000000000000000000000000000000000000000000000000000000000000",
            )
            .unwrap();
            verifier.update(b"hello world");
            assert!(!verifier.verify());
        }

        #[test]
        fn sha256_reset_clears_state() {
            let expected = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
            let mut verifier = Sha256Verifier::new(expected).unwrap();
            verifier.update(b"garbage data");
            verifier.reset();
            verifier.update(b"hello world");
            assert!(verifier.verify());
        }

        #[test]
        fn sha256_empty_data() {
            // SHA-256 of empty string
            let expected = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
            let verifier = Sha256Verifier::new(expected).unwrap();
            assert!(verifier.verify());
        }
    }

    #[cfg(feature = "md5")]
    mod md5_tests {
        use crate::Md5Verifier;
        use download_manager_core::traits::integrity::IntegrityVerifier;

        #[test]
        fn md5_verify_correct_digest_matches() {
            // MD5 of "hello"
            let expected = "5d41402abc4b2a76b9719d911017c592";
            let mut verifier = Md5Verifier::new(expected).unwrap();
            verifier.update(b"hello");
            assert!(verifier.verify());
        }

        #[test]
        fn md5_wrong_digest_rejects() {
            let mut verifier = Md5Verifier::new("00000000000000000000000000000000").unwrap();
            verifier.update(b"hello");
            assert!(!verifier.verify());
        }

        #[test]
        fn md5_reset_allows_reuse() {
            let expected = "5d41402abc4b2a76b9719d911017c592";
            let mut verifier = Md5Verifier::new(expected).unwrap();
            verifier.update(b"garbage data that is wrong");
            verifier.reset();
            verifier.update(b"hello");
            assert!(verifier.verify());
        }
    }

    #[cfg(feature = "sha512")]
    mod sha512_tests {
        use crate::Sha512Verifier;
        use download_manager_core::traits::integrity::IntegrityVerifier;

        #[test]
        fn sha512_verify_correct_digest_matches() {
            // SHA-512 of "hello"
            let expected = "9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043";
            let mut verifier = Sha512Verifier::new(expected).unwrap();
            verifier.update(b"hello");
            assert!(verifier.verify());
        }

        #[test]
        fn sha512_wrong_digest_rejects() {
            let mut verifier = Sha512Verifier::new(
                "0000000000000000000000000000000000000000000000000000000000000000\
                 0000000000000000000000000000000000000000000000000000000000000000",
            )
            .unwrap();
            verifier.update(b"hello");
            assert!(!verifier.verify());
        }
    }
}
