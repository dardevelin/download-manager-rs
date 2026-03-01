//! Download priority levels.

/// Priority level for scheduling downloads.
///
/// Higher-priority downloads are started before lower-priority ones
/// when the queue is constrained.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Priority {
    /// Priority level assigned to background tasks that should not compete
    /// with interactive downloads.
    Background = 0,
    /// Below-normal priority.
    Low = 1,
    /// The default priority level.
    Normal = 2,
    /// Above-normal priority.
    High = 3,
    /// Highest priority — processed before all others.
    Critical = 4,
}

impl Default for Priority {
    fn default() -> Self {
        Self::Normal
    }
}

impl core::fmt::Display for Priority {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Background => "Background",
            Self::Low        => "Low",
            Self::Normal     => "Normal",
            Self::High       => "High",
            Self::Critical   => "Critical",
        })
    }
}
