//! Byte range for chunk and range requests.

use core::fmt;

/// A contiguous byte range within a resource
///
/// The fields are intentionally public, similar to [`core::ops::Range<u64>`],
/// to allow direct construction and destructuring without accessor ceremony.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ByteRange {
    /// Start offset (inclusive)
    pub start: u64,
    /// End offset (inclusive)
    pub end: u64,
}

impl ByteRange {
    /// Create a new inclusive byte range from `start` to `end`
    ///
    /// # Examples
    ///
    /// ```
    /// use download_manager_core::types::byte_range::ByteRange;
    ///
    /// let range = ByteRange::new(0, 1023);
    /// assert_eq!(range.start, 0);
    /// assert_eq!(range.end, 1023);
    /// assert_eq!(range.len(), 1024);
    /// ```
    #[must_use]
    pub const fn new(start: u64, end: u64) -> Self {
        Self { start, end }
    }

    /// Number of bytes in this range
    #[must_use]
    pub const fn len(&self) -> u64 {
        if self.end < self.start {
            0
        } else {
            self.end - self.start + 1
        }
    }

    /// Returns `true` if the range contains no bytes
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.start > self.end
    }

    /// Split a total size into `count` approximately equal byte ranges
    ///
    /// Returns an empty iterator when `total_size` or `count` is zero.
    pub fn split(total_size: u64, count: u32) -> impl Iterator<Item = ByteRange> {
        let count = u64::from(count);
        let effective = if total_size == 0 || count == 0 {
            0
        } else {
            count
        };
        let chunk_size = if effective == 0 {
            0
        } else {
            total_size / effective
        };
        let remainder = if effective == 0 {
            0
        } else {
            total_size % effective
        };

        (0..effective).map(move |i| {
            let start = i * chunk_size + i.min(remainder);
            let extra = u64::from(i < remainder);
            let end = start + chunk_size + extra - 1;
            ByteRange::new(start, end)
        })
    }
}

impl fmt::Display for ByteRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bytes={}-{}", self.start, self.end)
    }
}

// ── Send + Sync assertion ───────────────────────────────────────────

const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ByteRange>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_1000_bytes_into_4_chunks() {
        let ranges: Vec<ByteRange> = ByteRange::split(1000, 4).collect();
        assert_eq!(ranges.len(), 4);
        // Total bytes covered should equal 1000
        let total: u64 = ranges.iter().map(super::ByteRange::len).sum();
        assert_eq!(total, 1000);
        // Ranges should be contiguous
        assert_eq!(ranges[0].start, 0);
        for i in 1..ranges.len() {
            assert_eq!(ranges[i].start, ranges[i - 1].end + 1);
        }
        assert_eq!(ranges[3].end, 999);
    }

    #[test]
    fn split_10_bytes_into_4_chunks_handles_remainder() {
        let ranges: Vec<ByteRange> = ByteRange::split(10, 4).collect();
        assert_eq!(ranges.len(), 4);
        let total: u64 = ranges.iter().map(super::ByteRange::len).sum();
        assert_eq!(total, 10);
        // First 2 chunks get an extra byte (10 % 4 = 2 remainder)
        assert_eq!(ranges[0].len(), 3); // 2 + 1 extra
        assert_eq!(ranges[1].len(), 3); // 2 + 1 extra
        assert_eq!(ranges[2].len(), 2);
        assert_eq!(ranges[3].len(), 2);
    }

    #[test]
    fn split_0_bytes_returns_empty() {
        let ranges: Vec<ByteRange> = ByteRange::split(0, 4).collect();
        assert!(ranges.is_empty(), "expected empty vec for 0-byte split");
    }

    #[test]
    fn len_returns_zero_when_end_less_than_start() {
        let range = ByteRange::new(10, 5);
        assert_eq!(range.len(), 0);
        assert!(range.is_empty());
    }
}
