//! Integrity verification implementations for download-manager-rs.

#[cfg(feature = "md5")]
pub mod md5;
#[cfg(feature = "md5")]
pub use md5::Md5Verifier;

#[cfg(feature = "sha256")]
pub mod sha256;
#[cfg(feature = "sha256")]
pub use sha256::Sha256Verifier;

#[cfg(feature = "sha512")]
pub mod sha512;
#[cfg(feature = "sha512")]
pub use sha512::Sha512Verifier;

#[cfg(test)]
mod tests {
    #[cfg(feature = "sha256")]
    mod sha256_tests {
        use crate::Sha256Verifier;
        use download_manager_core::traits::integrity::IntegrityVerifier;

        #[test]
        fn sha256_verify_known_data() {
            // SHA-256 of "hello world"
            let expected = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
            let mut verifier = Sha256Verifier::new(expected);
            verifier.update(b"hello world");
            assert!(verifier.verify());
        }

        #[test]
        fn sha256_incremental_update() {
            let expected = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
            let mut verifier = Sha256Verifier::new(expected);
            verifier.update(b"hello ");
            verifier.update(b"world");
            assert!(verifier.verify());
        }

        #[test]
        fn sha256_wrong_hash_fails() {
            let mut verifier = Sha256Verifier::new("0000000000000000000000000000000000000000000000000000000000000000");
            verifier.update(b"hello world");
            assert!(!verifier.verify());
        }

        #[test]
        fn sha256_reset_clears_state() {
            let expected = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
            let mut verifier = Sha256Verifier::new(expected);
            verifier.update(b"garbage data");
            verifier.reset();
            verifier.update(b"hello world");
            assert!(verifier.verify());
        }

        #[test]
        fn sha256_empty_data() {
            // SHA-256 of empty string
            let expected = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
            let verifier = Sha256Verifier::new(expected);
            assert!(verifier.verify());
        }
    }
}
