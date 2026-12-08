//! Distance between two points.
//!
//! Pattern: Strategy – one object per way of measuring, each an Adapter over a metric of `geo`.

use fs_types::{GeoPoint, Measure};

use crate::GeoProblem;

/// Pattern: Strategy – a way of measuring the distance between two points.
pub trait Metric {
    /// The distance as a measure with its unit.
    ///
    /// # Errors
    /// [`GeoProblem::Measure`] when the result cannot be written as one.
    fn distance(&self, from: &GeoPoint, to: &GeoPoint) -> Result<Measure, GeoProblem>;
}

/// The shortest way on the WGS 84 ellipsoid (Karney's geodesic). Metres (UN/ECE `MTR`) to the millimetre;
/// height and uncertainty of the points are not part of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wgs84Geodesic;

impl Metric for Wgs84Geodesic {
    fn distance(&self, _from: &GeoPoint, _to: &GeoPoint) -> Result<Measure, GeoProblem> {
        todo!()
    }
}
