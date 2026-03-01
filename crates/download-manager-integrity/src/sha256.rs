//! SHA-256 integrity verifier.

use download_manager_core::traits::integrity::IntegrityVerifier;
use sha2::{Sha256, Digest};

/// Verifies data integrity using SHA-256.
#[derive(Debug)]
pub struct Sha256Verifier {
    expected_hex: String,
    hasher: Sha256,
}

impl Sha256Verifier {
    /// Create a new SHA-256 verifier that will check against the given hex digest.
    pub fn new(expected_hex: &str) -> Self {
        Self {
            expected_hex: expected_hex.to_lowercase(),
            hasher: Sha256::new(),
        }
    }
}

impl IntegrityVerifier for Sha256Verifier {
    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn verify(&self) -> bool {
        let digest = self.hasher.clone().finalize();
        format!("{:x}", digest) == self.expected_hex
    }

    fn reset(&mut self) {
        self.hasher = Sha256::new();
    }
}
