//! SHA-512 integrity verifier

use download_manager_core::traits::integrity::IntegrityVerifier;
use sha2::{Digest, Sha512};
use subtle::ConstantTimeEq;

use crate::{decode_hex, HexDecodeError};

/// Verifies data integrity using SHA-512
#[derive(Debug)]
pub struct Sha512Verifier {
    expected_bytes: Vec<u8>,
    hasher: Sha512,
}

impl Sha512Verifier {
    /// Create a new SHA-512 verifier that will check against the given hex digest
    ///
    /// # Errors
    ///
    /// Returns [`HexDecodeError`] if `expected_hex` is not valid hex.
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_integrity::Sha512Verifier;
    /// use download_manager_core::traits::integrity::IntegrityVerifier;
    ///
    /// let mut v = Sha512Verifier::new(
    ///     "9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043"
    /// ).unwrap();
    /// v.update(b"hello");
    /// assert!(v.verify());
    /// ```
    pub fn new(expected_hex: &str) -> Result<Self, HexDecodeError> {
        Ok(Self {
            expected_bytes: decode_hex(expected_hex)?,
            hasher: Sha512::new(),
        })
    }
}

impl IntegrityVerifier for Sha512Verifier {
    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn verify(&self) -> bool {
        let digest = self.hasher.clone().finalize();
        digest.as_slice().ct_eq(&*self.expected_bytes).into()
    }

    fn reset(&mut self) {
        self.hasher = Sha512::new();
    }
}

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Sha512Verifier>();
};
