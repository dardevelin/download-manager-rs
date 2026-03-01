//! Integrity verification trait.
//!
//! Implement [`IntegrityVerifier`] to check downloaded data against a known
//! checksum.  Feed chunks incrementally via [`update`](IntegrityVerifier::update),
//! then call [`verify`](IntegrityVerifier::verify) at the end.

/// Verifies downloaded data integrity by incrementally hashing data
/// and comparing against an expected checksum.
pub trait IntegrityVerifier: Send + Sync {
    /// Feed a chunk of data into the verifier.
    fn update(&mut self, data: &[u8]);

    /// Check whether the accumulated hash matches the expected value.
    fn verify(&self) -> bool;

    /// Reset the verifier for reuse.
    fn reset(&mut self);
}
