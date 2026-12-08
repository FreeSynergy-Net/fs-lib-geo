//! `geo:` URIs, RFC 5870, read strictly.
//!
//! Pattern: Specification – the grammar of the RFC in front of the reader of `fs-types` (`GeoPoint::from_geo_uri`,
//! on the crate `geo-uri`).
//!
//! Ours because `geo-uri` 0.2.5 is more liberal than the RFC: it takes `+1`, `1.`, `.5`, empty and badly named
//! parameters, and silently ignores a `u` or `crs` it does not find in front. It also leaves the longitude of a
//! pole as written, which the RFC wants compared as 0. Writing a URI is `GeoPoint::to_geo_uri`.

use fs_types::GeoPoint;

use crate::{GeoProblem, Specification};

/// The rule of RFC 5870 with the coordinate system `wgs84`, the only one the RFC defines.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rfc5870;

impl Specification for Rfc5870 {
    type Met = GeoPoint;

    /// Free parameters are admitted and not kept (`GeoPoint` is only the coordinate).
    fn admit(&self, _wire: &str) -> Result<GeoPoint, GeoProblem> {
        todo!()
    }
}
