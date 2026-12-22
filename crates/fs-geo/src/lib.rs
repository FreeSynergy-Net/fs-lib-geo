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
#[cfg(feature = "compute")]
mod line;
#[cfg(feature = "compute")]
mod metric;
mod rfc5870;
#[cfg(feature = "compute")]
mod rfc7946;
#[cfg(feature = "compute")]
mod shape;
mod specification;

pub use bounds::{Bounds, Latitude, Longitude};
pub use code::GeoCode;
#[cfg(feature = "compute")]
pub use line::StraightLine;
#[cfg(feature = "compute")]
pub use metric::{Metric, Wgs84Geodesic};
pub use rfc5870::Rfc5870;
#[cfg(feature = "compute")]
pub use rfc7946::{Rfc7946, Rfc7946Feature, StoredGeometry};
#[cfg(feature = "compute")]
pub use shape::Shape;
pub use specification::Specification;
