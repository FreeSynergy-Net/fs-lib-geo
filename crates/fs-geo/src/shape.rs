//! A checked `GeoJSON` geometry.
//!
//! Pattern: Adapter – our object around the geometry of `geojson`; `geo` computes on it. It is only made by a
//! [`crate::Specification`] or from our own objects, so it is always valid WGS 84.

use fs_kernel_types::GeoPoint;
use geo::{BoundingRect, CoordsIter, Intersects, MultiPoint, Point};

use crate::{Bounds, Latitude, Longitude};

/// A geometry whose positions are all valid.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape(pub(crate) geojson::Geometry);

impl Shape {
    /// The smallest box around all positions (RFC 7946 section 5), also of a hole outside its outer ring; `None`
    /// without a position. The edges are taken as written: a line that crosses the antimeridian uncut (which
    /// section 3.1.9 asks producers to cut) gives the box of the long way round.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        let geometry = geo::Geometry::<f64>::try_from(&self.0).ok()?;
        // Every position, not `geometry.bounding_rect()`: that looks at the outer ring of a polygon only.
        let all: MultiPoint<f64> = geometry.coords_iter().map(Point::from).collect();
        let rect = all.bounding_rect()?;
        Some(Bounds {
            west: Longitude(rect.min().x),
            south: Latitude(rect.min().y),
            east: Longitude(rect.max().x),
            north: Latitude(rect.max().y),
        })
    }

    /// Whether the point lies in the shape, its edge included: a point on the border of an area, or on a line or
    /// a point of the shape, counts as in. It is plain longitude/latitude geometry (as RFC 7946 section 3.1.1
    /// defines it): a shape that crosses the antimeridian uncut is taken the long way round, and height and
    /// uncertainty of the point are not part of it.
    #[must_use]
    pub fn contains(&self, point: &GeoPoint) -> bool {
        let Ok(geometry) = geo::Geometry::<f64>::try_from(&self.0) else {
            return false;
        };
        geometry.intersects(&Point::new(point.lon(), point.lat()))
    }

    /// The geometry as `GeoJSON` text, for the wire or a file.
    #[must_use]
    pub fn to_geojson(&self) -> String {
        self.0.to_string()
    }
}
