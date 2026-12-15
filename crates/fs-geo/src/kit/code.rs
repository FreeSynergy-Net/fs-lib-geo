//! What a rule of the kit reports (ADR 0057).
//!
//! Pattern: Value object – the catalog of the kit behind `ErrorCode`.

use fs_kernel_types_conformance::{Coded, ErrorCode, Verdict};

/// The promise that was broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GeoKitCode {
    /// A distance that is not what the rule expects.
    Distance,
    /// A case that had to be admitted was refused.
    Refused,
    /// What was admitted is not admitted again, equal, from its own wire form.
    RoundTrip,
    /// A hostile text made the reader panic.
    Panic,
}

impl ErrorCode for GeoKitCode {
    const PREFIX: &'static str = "geo-kit-error-";

    const ALL: &'static [Self] = &[Self::Distance, Self::Refused, Self::RoundTrip, Self::Panic];

    fn as_str(self) -> &'static str {
        match self {
            Self::Distance => "distance",
            Self::Refused => "refused",
            Self::RoundTrip => "round-trip",
            Self::Panic => "panic",
        }
    }
}

impl GeoKitCode {
    /// Pass when the promise holds, else this code.
    pub(super) fn unless(self, holds: bool) -> Verdict {
        if holds {
            Verdict::Pass
        } else {
            Verdict::Fail(Coded::new(self).erase())
        }
    }
}
