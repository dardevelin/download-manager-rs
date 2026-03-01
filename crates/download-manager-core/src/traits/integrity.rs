//! Integrity verification trait.
//!
//! Implement [`IntegrityVerifier`] to check downloaded data against a known
//! checksum.  Feed chunks incrementally via [`update`](IntegrityVerifier::update),
//! then call [`verify`](IntegrityVerifier::verify) at the end.

/// Verifies downloaded data integrity by incrementally hashing data
/// and comparing against an expected checksum
///
/// # Examples
///
/// ```
/// use download_manager_core::traits::integrity::IntegrityVerifier;
///
/// struct AlwaysValid;
///
/// impl IntegrityVerifier for AlwaysValid {
///     fn update(&mut self, _data: &[u8]) {}
///
///     fn verify(&self) -> bool { true }
///
///     fn reset(&mut self) {}
/// }
/// ```
pub trait IntegrityVerifier: Send + Sync {
    /// Feed a chunk of data into the verifier
    fn update(&mut self, data: &[u8]);

    /// Check whether the accumulated hash matches the expected value
    #[must_use]
    fn verify(&self) -> bool;

    /// Reset the verifier for reuse
    fn reset(&mut self);
}
