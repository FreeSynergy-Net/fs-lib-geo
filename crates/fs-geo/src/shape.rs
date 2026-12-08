//! A checked `GeoJSON` geometry.
//!
//! Pattern: Adapter – our object around the geometry of `geojson`; `geo` computes on it. It is only made by a
//! [`crate::Specification`] or from our own objects, so it is always valid WGS 84.

use geo::BoundingRect;

use crate::{Bounds, Latitude, Longitude};

/// A geometry whose positions are all valid.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape(pub(crate) geojson::Geometry);

impl Shape {
    /// The smallest box around all positions, `None` without a position. A geometry that crosses the
    /// antimeridian gives a box over the whole longitude (RFC 7946 section 5 allows that).
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        let geometry = geo::Geometry::<f64>::try_from(&self.0).ok()?;
        let rect = geometry.bounding_rect()?;
        Some(Bounds {
            west: Longitude(rect.min().x),
            south: Latitude(rect.min().y),
            east: Longitude(rect.max().x),
            north: Latitude(rect.max().y),
        })
    }

    /// The geometry as `GeoJSON` text, for the wire or a file.
    #[must_use]
    pub fn to_geojson(&self) -> String {
        self.0.to_string()
    }
}
