//! MD5 integrity verifier

use download_manager_core::traits::integrity::IntegrityVerifier;
use md5::Digest;
use md5::Md5;
use subtle::ConstantTimeEq;

use crate::{decode_hex, HexDecodeError};

/// Verifies data integrity using MD5
#[derive(Debug)]
pub struct Md5Verifier {
    expected_bytes: Vec<u8>,
    hasher: Md5,
}

impl Md5Verifier {
    /// Create a new MD5 verifier that will check against the given hex digest
    ///
    /// # Errors
    ///
    /// Returns [`HexDecodeError`] if `expected_hex` is not valid hex.
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_integrity::Md5Verifier;
    /// use download_manager_core::traits::integrity::IntegrityVerifier;
    ///
    /// let mut v = Md5Verifier::new("5d41402abc4b2a76b9719d911017c592").unwrap();
    /// v.update(b"hello");
    /// assert!(v.verify());
    /// ```
    pub fn new(expected_hex: &str) -> Result<Self, HexDecodeError> {
        Ok(Self {
            expected_bytes: decode_hex(expected_hex)?,
            hasher: Md5::new(),
        })
    }
}

impl IntegrityVerifier for Md5Verifier {
    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn verify(&self) -> bool {
        let digest = self.hasher.clone().finalize();
        digest.as_slice().ct_eq(&*self.expected_bytes).into()
    }

    fn reset(&mut self) {
        self.hasher = Md5::new();
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Md5Verifier>();
};
