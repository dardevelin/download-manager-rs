//! Byte size newtype for expressing data quantities.

use core::fmt;

/// Default buffer size used by [`BufferStrategy::Default`](crate::types::policy::BufferStrategy).
///
/// 8 KiB is chosen as a balance between minimizing system-call overhead
/// (larger buffers reduce calls) and keeping memory usage reasonable when
/// many downloads run concurrently.
pub const DEFAULT_BUFFER_SIZE: ByteSize = ByteSize::from_bytes(8192);

/// One kibibyte in bytes
pub const KIB: u64 = 1024;
/// One mebibyte in bytes
pub const MIB: u64 = 1024 * 1024;
/// One gibibyte in bytes
pub const GIB: u64 = 1024 * 1024 * 1024;

/// One kibibyte as `f64`
pub const KIB_F64: f64 = KIB as f64;
/// One mebibyte as `f64`
pub const MIB_F64: f64 = MIB as f64;
/// One gibibyte as `f64`
pub const GIB_F64: f64 = GIB as f64;

/// A quantity of bytes, used for expressing sizes, limits, and transfer rates
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteSize(u64);

impl ByteSize {
    /// Zero bytes
    pub const ZERO: Self = Self(0);

    /// Create from a raw byte count
    #[must_use]
    pub const fn from_bytes(bytes: u64) -> Self {
        Self(bytes)
    }

    /// Create from kibibytes (KiB)
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_core::types::byte_size::ByteSize;
    ///
    /// let size = ByteSize::kib(4);
    /// assert_eq!(size.as_bytes(), 4096);
    /// ```
    #[must_use]
    pub const fn kib(kib: u64) -> Self {
        Self(kib * KIB)
    }

    /// Create from mebibytes (MiB)
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_core::types::byte_size::ByteSize;
    ///
    /// let size = ByteSize::mib(2);
    /// assert_eq!(size.as_bytes(), 2 * 1024 * 1024);
    /// ```
    #[must_use]
    pub const fn mib(mib: u64) -> Self {
        Self(mib * MIB)
    }

    /// Create from gibibytes (GiB)
    #[must_use]
    pub const fn gib(gib: u64) -> Self {
        Self(gib * GIB)
    }

    /// Return the value as a raw byte count
    #[must_use]
    pub const fn as_bytes(self) -> u64 {
        self.0
    }

    /// Return the value in kibibytes (truncated)
    #[must_use]
    pub const fn as_kib(self) -> u64 {
        self.0 / KIB
    }

    /// Return the value in mebibytes (truncated)
    #[must_use]
    pub const fn as_mib(self) -> u64 {
        self.0 / MIB
    }
}

impl Default for ByteSize {
    fn default() -> Self {
        Self::ZERO
    }
}

impl fmt::Display for ByteSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 >= GIB {
            write!(f, "{:.1} GiB", self.0 as f64 / GIB_F64)
        } else if self.0 >= MIB {
            write!(f, "{:.1} MiB", self.0 as f64 / MIB_F64)
        } else if self.0 >= KIB {
            write!(f, "{:.1} KiB", self.0 as f64 / KIB_F64)
        } else {
            write!(f, "{} B", self.0)
        }
    }
}

impl From<u64> for ByteSize {
    fn from(bytes: u64) -> Self {
        Self(bytes)
    }
}

impl From<ByteSize> for u64 {
    fn from(size: ByteSize) -> u64 {
        size.0
    }
}

// ── Send + Sync assertion ───────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ByteSize>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kb_returns_1024_bytes() {
        assert_eq!(ByteSize::kib(1).as_bytes(), 1024);
    }

    #[test]
    fn mb_returns_1048576_bytes() {
        assert_eq!(ByteSize::mib(1).as_bytes(), 1_048_576);
    }

    #[test]
    fn gb_returns_correct_bytes() {
        assert_eq!(ByteSize::gib(1).as_bytes(), 1_073_741_824);
    }

    #[test]
    fn from_bytes_roundtrip() {
        let size = ByteSize::from_bytes(42);
        assert_eq!(size.as_bytes(), 42);
    }

    #[test]
    fn zero_constant() {
        assert_eq!(ByteSize::ZERO.as_bytes(), 0);
    }

    #[test]
    fn as_kb_and_as_mb() {
        assert_eq!(ByteSize::mib(1).as_kib(), 1024);
        assert_eq!(ByteSize::gib(1).as_mib(), 1024);
    }

    #[test]
    fn u64_conversions() {
        let size = ByteSize::from_bytes(500);
        let raw: u64 = size.into();
        assert_eq!(raw, 500);
        let back: ByteSize = 500u64.into();
        assert_eq!(back, size);
    }

    #[test]
    fn display_formatting() {
        assert_eq!(format!("{}", ByteSize::from_bytes(100)), "100 B");
        assert!(format!("{}", ByteSize::kib(1)).contains("KiB"));
        assert!(format!("{}", ByteSize::mib(1)).contains("MiB"));
        assert!(format!("{}", ByteSize::gib(1)).contains("GiB"));
    }
}
