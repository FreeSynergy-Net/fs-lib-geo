//! `GeoJSON`, RFC 7946, with positions inside the WGS 84 ranges.
//!
//! Pattern: Specification – one object per strictness; `geojson` reads the JSON, the rules of the RFC that it does
//! not check are ours: length and range of every position, length of lines, closing of rings.

use geojson::{Feature, Geometry, GeometryValue, Position};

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

/// Pattern: Strategy – what a reading asks of lines and rings beyond valid positions; by default nothing.
trait Asked {
    fn line(&self, _positions: &[Position]) -> Result<(), GeoProblem> {
        Ok(())
    }

    fn ring(&self, _positions: &[Position]) -> Result<(), GeoProblem> {
        Ok(())
    }
}

impl Asked for StoredGeometry {}

impl Asked for Rfc7946 {
    fn line(&self, positions: &[Position]) -> Result<(), GeoProblem> {
        if positions.len() < 2 {
            return Err(GeoProblem::Line);
        }
        Ok(())
    }

    fn ring(&self, positions: &[Position]) -> Result<(), GeoProblem> {
        let closed = positions.first() == positions.last();
        if positions.len() < 4 || !closed {
            return Err(GeoProblem::Ring);
        }
        Ok(())
    }
}

/// Length and WGS 84 range of one position. `geojson` refuses fewer than two numbers itself, not more than three.
fn position(position: &Position) -> Result<(), GeoProblem> {
    let ([lon, lat] | [lon, lat, _]) = *position.as_slice() else {
        return Err(GeoProblem::Position);
    };
    if !(-180.0..=180.0).contains(&lon) || !(-90.0..=90.0).contains(&lat) {
        return Err(GeoProblem::OutsideWgs84);
    }
    Ok(())
}

fn positions(list: &[Position]) -> Result<(), GeoProblem> {
    list.iter().try_for_each(position)
}

fn rings(polygon: &[Vec<Position>], asked: &impl Asked) -> Result<(), GeoProblem> {
    polygon.iter().try_for_each(|ring| {
        positions(ring)?;
        asked.ring(ring)
    })
}

/// The one walk over the closed set of geometry kinds of RFC 7946.
fn check(geometry: &Geometry, asked: &impl Asked) -> Result<(), GeoProblem> {
    match &geometry.value {
        GeometryValue::Point { coordinates } => position(coordinates),
        GeometryValue::MultiPoint { coordinates } => positions(coordinates),
        GeometryValue::LineString { coordinates } if coordinates.is_empty() => Ok(()),
        GeometryValue::LineString { coordinates } => {
            positions(coordinates)?;
            asked.line(coordinates)
        }
        GeometryValue::MultiLineString { coordinates } => coordinates.iter().try_for_each(|line| {
            positions(line)?;
            asked.line(line)
        }),
        GeometryValue::Polygon { coordinates } => rings(coordinates, asked),
        GeometryValue::MultiPolygon { coordinates } => coordinates
            .iter()
            .try_for_each(|polygon| rings(polygon, asked)),
        GeometryValue::GeometryCollection { geometries } => geometries
            .iter()
            .try_for_each(|member| check(member, asked)),
    }
}

fn read(wire: &str, asked: &impl Asked) -> Result<Shape, GeoProblem> {
    let geometry: Geometry = wire.parse().map_err(|_| GeoProblem::NotGeoJson)?;
    check(&geometry, asked)?;
    Ok(Shape(geometry))
}

impl Specification for Rfc7946 {
    type Met = Shape;

    fn admit(&self, wire: &str) -> Result<Shape, GeoProblem> {
        read(wire, self)
    }
}

impl Specification for StoredGeometry {
    type Met = Shape;

    fn admit(&self, wire: &str) -> Result<Shape, GeoProblem> {
        read(wire, self)
    }
}

impl Specification for Rfc7946Feature {
    type Met = Option<Shape>;

    fn admit(&self, wire: &str) -> Result<Option<Shape>, GeoProblem> {
        let feature: Feature = wire.parse().map_err(|_| GeoProblem::NotGeoJson)?;
        feature
            .geometry
            .map(|geometry| {
                check(&geometry, &StoredGeometry)?;
                Ok(Shape(geometry))
            })
            .transpose()
    }
}
