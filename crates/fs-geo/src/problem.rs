//! Why something is not valid WGS 84 data.
//!
//! Pattern: Value object – one closed set of reasons, so no caller compares message texts.

use std::fmt;

use fs_types::TypeProblem;

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GeoProblem {
    /// The text does not start with `geo:`.
    NotGeoUri,
    /// Not `lat,lon[,alt]` in the number form of RFC 5870.
    UriCoordinates,
    /// A parameter that is empty, badly named, without a needed value, or `crs`/`u` out of their place.
    UriParameter,
    /// A coordinate system other than WGS 84.
    UriCrs,
    /// The numbers are no point on Earth.
    Point(TypeProblem),
    /// Not a `GeoJSON` geometry or feature.
    NotGeoJson,
    /// A position that is not `[lon, lat]` or `[lon, lat, alt]`.
    Position,
    /// A position outside the WGS 84 ranges.
    OutsideWgs84,
    /// A `LineString` with fewer than two positions.
    Line,
    /// A linear ring with fewer than four positions or one that does not end where it begins.
    Ring,
    /// The result cannot be written as a measure.
    Measure,
}

impl fmt::Display for GeoProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::NotGeoUri => "not a geo: URI",
            Self::UriCoordinates => "geo: URI coordinates are not lat,lon[,alt]",
            Self::UriParameter => "bad geo: URI parameter",
            Self::UriCrs => "unsupported coordinate system (only wgs84)",
            Self::Point(_) => "not a point on Earth",
            Self::NotGeoJson => "not GeoJSON",
            Self::Position => "position must be [lon, lat(, alt)]",
            Self::OutsideWgs84 => "position outside the WGS 84 ranges",
            Self::Line => "a LineString needs two or more positions",
            Self::Ring => "a linear ring needs four or more positions and ends where it begins",
            Self::Measure => "the result is no measure",
        };
        f.write_str(text)
    }
}

impl std::error::Error for GeoProblem {}
