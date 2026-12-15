//! Distance between two points.
//!
//! Pattern: Strategy – one object per way of measuring, each an Adapter over a metric of `geo`.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{Decimal, GeoPoint, Measure, UnitRef};
use geo::{Distance, Geodesic, Point};

use crate::GeoCode;

/// Pattern: Strategy – a way of measuring the distance between two points. Kit: `fs_geo::kit::MetricSuite` (feature
/// `conformance`), run by every implementor.
pub trait Metric {
    /// The distance as a measure with its unit.
    ///
    /// # Errors
    /// [`GeoCode::Measure`] when the result cannot be written as one.
    fn distance(&self, from: &GeoPoint, to: &GeoPoint) -> Result<Measure, Coded<GeoCode>>;
}

/// The shortest way on the WGS 84 ellipsoid (Karney's geodesic). Metres (UN/ECE `MTR`) to the millimetre;
/// height and uncertainty of the points are not part of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wgs84Geodesic;

impl Metric for Wgs84Geodesic {
    fn distance(&self, from: &GeoPoint, to: &GeoPoint) -> Result<Measure, Coded<GeoCode>> {
        let on_plane = |p: &GeoPoint| Point::new(p.lon(), p.lat());
        let metres = Geodesic.distance(on_plane(from), on_plane(to));
        let value =
            Decimal::parse(&format!("{metres:.3}")).map_err(|_| GeoCode::Measure.failure())?;
        let unit = UnitRef::ece("MTR").map_err(|_| GeoCode::Measure.failure())?;
        Ok(Measure::new(value, unit))
    }
}
