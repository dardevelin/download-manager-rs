//! SHA-256 integrity verifier

use download_manager_core::traits::integrity::IntegrityVerifier;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::{decode_hex, HexDecodeError};

/// Verifies data integrity using SHA-256
#[derive(Debug)]
pub struct Sha256Verifier {
    expected_bytes: Vec<u8>,
    hasher: Sha256,
}

impl Sha256Verifier {
    /// Create a new SHA-256 verifier that will check against the given hex digest
    ///
    /// # Errors
    ///
    /// Returns [`HexDecodeError`] if `expected_hex` is not valid hex.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use download_manager_integrity::Sha256Verifier;
    /// use download_manager_core::traits::integrity::IntegrityVerifier;
    ///
    /// // SHA-256 of "hello world"
    /// let expected = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
    /// let mut verifier = Sha256Verifier::new(expected).unwrap();
    /// verifier.update(b"hello world");
    /// assert!(verifier.verify());
    /// ```
    pub fn new(expected_hex: &str) -> Result<Self, HexDecodeError> {
        Ok(Self {
            expected_bytes: decode_hex(expected_hex)?,
            hasher: Sha256::new(),
        })
    }
}

impl IntegrityVerifier for Sha256Verifier {
    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn verify(&self) -> bool {
        let digest = self.hasher.clone().finalize();
        digest.as_slice().ct_eq(&*self.expected_bytes).into()
    }

    fn reset(&mut self) {
        self.hasher = Sha256::new();
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Sha256Verifier>();
};
