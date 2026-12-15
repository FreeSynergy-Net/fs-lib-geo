//! A bounding box in WGS 84.
//!
//! Pattern: Value object – four named edges. Not two `GeoPoint`s: a point stores longitude 180 as -180, a box
//! whose eastern edge is 180 must keep it.

use std::fmt;

use fs_kernel_types::coded::Coded;

use crate::GeoCode;

/// A number inside `-limit..=limit`; NaN and infinity are outside.
fn within(degrees: f64, limit: f64) -> Result<f64, Coded<GeoCode>> {
    if (-limit..=limit).contains(&degrees) {
        Ok(degrees + 0.0)
    } else {
        Err(GeoCode::OutsideWgs84.failure())
    }
}

/// A latitude in degrees, -90 to 90.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Latitude(pub(crate) f64);

/// A longitude in degrees, -180 to 180.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Longitude(pub(crate) f64);

impl Latitude {
    /// A checked latitude.
    ///
    /// # Errors
    /// [`GeoCode::OutsideWgs84`] outside -90..90.
    pub fn new(degrees: f64) -> Result<Self, Coded<GeoCode>> {
        within(degrees, 90.0).map(Self)
    }

    /// The number, for the wire or a projection.
    #[must_use]
    pub fn degrees(self) -> f64 {
        self.0
    }
}

impl Longitude {
    /// A checked longitude. -180 and 180 are both kept as written: they are different edges of a box.
    ///
    /// # Errors
    /// [`GeoCode::OutsideWgs84`] outside -180..180.
    pub fn new(degrees: f64) -> Result<Self, Coded<GeoCode>> {
        within(degrees, 180.0).map(Self)
    }

    /// The number, for the wire or a projection.
    #[must_use]
    pub fn degrees(self) -> f64 {
        self.0
    }
}

/// The box between a western and an eastern, a southern and a northern edge. A western edge east of the eastern
/// one means the box crosses the antimeridian (RFC 7946 section 5.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub(crate) west: Longitude,
    pub(crate) south: Latitude,
    pub(crate) east: Longitude,
    pub(crate) north: Latitude,
}

impl Bounds {
    /// A box from its four edges, in the order of a `GeoJSON` `bbox`.
    ///
    /// # Errors
    /// [`GeoCode::BoxOrder`] when the southern edge is north of the northern one. West greater than east is no
    /// error: the box crosses the antimeridian.
    pub fn new(
        west: Longitude,
        south: Latitude,
        east: Longitude,
        north: Latitude,
    ) -> Result<Self, Coded<GeoCode>> {
        if south > north {
            return Err(GeoCode::BoxOrder.failure());
        }
        Ok(Self {
            west,
            south,
            east,
            north,
        })
    }

    /// The box as boxes that do not cross the antimeridian: itself, or its part up to 180 and its part from -180.
    #[must_use]
    pub fn parts(&self) -> Vec<Self> {
        if self.west <= self.east {
            return vec![*self];
        }
        let up_to = Self {
            east: Longitude(180.0),
            ..*self
        };
        let from = Self {
            west: Longitude(-180.0),
            ..*self
        };
        vec![up_to, from]
    }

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
