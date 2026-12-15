//! Calculations on WGS 84: the strict reading of `geo:` URIs (RFC 5870), the check of `GeoJSON` geometries
//! (RFC 7946), their bounding box, and the geodesic distance and straight line between two points.
//!
//! Pattern: Adapter – a thin hull around `fs-kernel-types` (`GeoPoint`, which reads with `geo-uri`), `geojson` and `geo`;
//! no type of the three foreign crates is in a public signature.
//!
//! Not here: storage, places, tiles, drawing, routes, boundary data. No size limit on a text either: the door that
//! takes the bytes bounds them.

mod bounds;
mod code;
#[cfg(feature = "conformance")]
pub mod kit;
mod line;
mod metric;
mod rfc5870;
mod rfc7946;
mod shape;
mod specification;

pub use bounds::{Bounds, Latitude, Longitude};
pub use code::GeoCode;
pub use line::StraightLine;
pub use metric::{Metric, Wgs84Geodesic};
pub use rfc5870::Rfc5870;
pub use rfc7946::{Rfc7946, Rfc7946Feature, StoredGeometry};
pub use shape::Shape;
pub use specification::Specification;
