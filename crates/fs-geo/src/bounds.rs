//! A bounding box in WGS 84.
//!
//! Pattern: Value object – four named edges. Not two `GeoPoint`s: a point stores longitude 180 as -180, a box
//! whose eastern edge is 180 must keep it.

use std::fmt;

/// A latitude in degrees, -90 to 90.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Latitude(pub(crate) f64);

/// A longitude in degrees, -180 to 180.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Longitude(pub(crate) f64);

impl Latitude {
    /// The number, for the wire or a projection.
    #[must_use]
    pub fn degrees(self) -> f64 {
        self.0
    }
}

impl Longitude {
    /// The number, for the wire or a projection.
    #[must_use]
    pub fn degrees(self) -> f64 {
        self.0
    }
}

/// The box between a western and an eastern, a southern and a northern edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub(crate) west: Longitude,
    pub(crate) south: Latitude,
    pub(crate) east: Longitude,
    pub(crate) north: Latitude,
}

impl Bounds {
    /// Western edge.
    #[must_use]
    pub fn west(&self) -> Longitude {
        self.west
    }

    /// Southern edge.
    #[must_use]
    pub fn south(&self) -> Latitude {
        self.south
    }

    /// Eastern edge.
    #[must_use]
    pub fn east(&self) -> Longitude {
        self.east
    }

    /// Northern edge.
    #[must_use]
    pub fn north(&self) -> Latitude {
        self.north
    }
}

impl fmt::Display for Bounds {
    /// `west,south,east,north`, the order of a `GeoJSON` `bbox` (RFC 7946 section 5).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{},{},{},{}",
            self.west.0, self.south.0, self.east.0, self.north.0
        )
    }
}
