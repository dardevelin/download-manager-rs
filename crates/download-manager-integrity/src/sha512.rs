//! SHA-512 integrity verifier.

use download_manager_core::traits::integrity::IntegrityVerifier;
use sha2::{Sha512, Digest};

/// Verifies data integrity using SHA-512.
#[derive(Debug)]
pub struct Sha512Verifier {
    expected_hex: String,
    hasher: Sha512,
}

impl Sha512Verifier {
    /// Create a new SHA-512 verifier that will check against the given hex digest.
    pub fn new(expected_hex: &str) -> Self {
        Self {
            expected_hex: expected_hex.to_lowercase(),
            hasher: Sha512::new(),
        }
    }
}

impl IntegrityVerifier for Sha512Verifier {
    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn verify(&self) -> bool {
        let digest = self.hasher.clone().finalize();
        format!("{:x}", digest) == self.expected_hex
    }

    fn reset(&mut self) {
        self.hasher = Sha512::new();
    }
}
