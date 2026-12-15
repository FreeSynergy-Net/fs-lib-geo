//! The straight line between two points.
//!
//! Pattern: Value object – two ends; it tells its length (through a [`Metric`]) and its shape itself.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{GeoPoint, Measure};
use geojson::{Geometry, GeometryValue};

use crate::{GeoCode, Metric, Shape};

/// A straight line from one point to another. Not a route: nothing follows roads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StraightLine {
    from: GeoPoint,
    to: GeoPoint,
}

impl StraightLine {
    /// The line between two points.
    #[must_use]
    pub fn between(from: GeoPoint, to: GeoPoint) -> Self {
        Self { from, to }
    }

    /// Where it starts.
    #[must_use]
    pub fn from_point(&self) -> GeoPoint {
        self.from
    }

    /// Where it ends.
    #[must_use]
    pub fn to_point(&self) -> GeoPoint {
        self.to
    }

    /// How long it is, measured the given way.
    ///
    /// # Errors
    /// As [`Metric::distance`].
    pub fn length(&self, metric: &impl Metric) -> Result<Measure, Coded<GeoCode>> {
        metric.distance(&self.from, &self.to)
    }

    /// The line as a `LineString` of its two ends. It is not cut at the antimeridian (RFC 7946 section 3.1.9).
    #[must_use]
    pub fn shape(&self) -> Shape {
        let coordinates = [self.from, self.to]
            .iter()
            .map(|end| end.to_geojson_position().into())
            .collect();
        Shape(Geometry::new(GeometryValue::LineString { coordinates }))
    }
}
