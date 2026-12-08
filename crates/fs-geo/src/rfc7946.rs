//! `GeoJSON`, RFC 7946, with positions inside the WGS 84 ranges.
//!
//! Pattern: Specification – one object per strictness; `geojson` reads the JSON, the rules of the RFC that it does
//! not check are ours: length and range of every position, length of lines, closing of rings.

use crate::{GeoProblem, Shape, Specification};

/// What a new geometry must be: positions valid and shape as RFC 7946 asks. Empty `coordinates` are allowed
/// (section 3.1); an empty line or ring inside them is not.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rfc7946;

/// What a geometry stored earlier must be: positions valid, shape not asked, so that a rule added later does not
/// take a stored geometry away.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoredGeometry;

/// The geometry of a `GeoJSON` feature, `None` for a null geometry; positions valid as for [`StoredGeometry`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Rfc7946Feature;

impl Specification for Rfc7946 {
    type Met = Shape;

    fn admit(&self, _wire: &str) -> Result<Shape, GeoProblem> {
        todo!()
    }
}

impl Specification for StoredGeometry {
    type Met = Shape;

    fn admit(&self, _wire: &str) -> Result<Shape, GeoProblem> {
        todo!()
    }
}

impl Specification for Rfc7946Feature {
    type Met = Option<Shape>;

    fn admit(&self, _wire: &str) -> Result<Option<Shape>, GeoProblem> {
        todo!()
    }
}
