//! MD5 integrity verifier.

use download_manager_core::traits::integrity::IntegrityVerifier;
use md5::Md5;
use md5::Digest;

/// Verifies data integrity using MD5.
#[derive(Debug)]
pub struct Md5Verifier {
    expected_hex: String,
    hasher: Md5,
}

impl Md5Verifier {
    /// Create a new MD5 verifier that will check against the given hex digest.
    pub fn new(expected_hex: &str) -> Self {
        Self {
            expected_hex: expected_hex.to_lowercase(),
            hasher: Md5::new(),
        }
    }
}

impl IntegrityVerifier for Md5Verifier {
    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn verify(&self) -> bool {
        let digest = self.hasher.clone().finalize();
        format!("{:x}", digest) == self.expected_hex
    }

    fn reset(&mut self) {
        self.hasher = Md5::new();
    }
}
