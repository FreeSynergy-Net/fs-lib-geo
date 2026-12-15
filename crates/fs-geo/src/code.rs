//! Why something is not valid WGS 84 data, as codes (ADR 0057).
//!
//! Pattern: Value object – the catalog of this crate behind the shared `ErrorCode` of `fs-kernel-types`; a failure is a
//! `Coded<GeoCode>`, and the program words it under `geo-error-<name>`.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::coded::{Coded, ErrorCode};

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GeoCode {
    /// The text does not start with `geo:`.
    NotGeoUri,
    /// Not `lat,lon[,alt]` in the number form of RFC 5870.
    UriCoordinates,
    /// A parameter that is empty, badly named, without a needed value, or `crs`/`u` out of their place.
    UriParameter,
    /// A coordinate system other than WGS 84.
    UriCrs,
    /// The numbers are no point on Earth; the parameter `problem` holds the code of `TypeProblem`.
    Point,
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
    /// A box whose southern edge is north of its northern one.
    BoxOrder,
}

impl ErrorCode for GeoCode {
    const PREFIX: &'static str = "geo-error-";

    const ALL: &'static [Self] = &[
        Self::NotGeoUri,
        Self::UriCoordinates,
        Self::UriParameter,
        Self::UriCrs,
        Self::Point,
        Self::NotGeoJson,
        Self::Position,
        Self::OutsideWgs84,
        Self::Line,
        Self::Ring,
        Self::Measure,
        Self::BoxOrder,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::NotGeoUri => "not-geo-uri",
            Self::UriCoordinates => "uri-coordinates",
            Self::UriParameter => "uri-parameter",
            Self::UriCrs => "uri-crs",
            Self::Point => "point",
            Self::NotGeoJson => "not-geo-json",
            Self::Position => "position",
            Self::OutsideWgs84 => "outside-wgs84",
            Self::Line => "line",
            Self::Ring => "ring",
            Self::Measure => "measure",
            Self::BoxOrder => "box-order",
        }
    }
}

impl GeoCode {
    /// This code as a failure without parameters.
    pub(crate) fn failure(self) -> Coded<Self> {
        Coded::new(self)
    }

    /// The failure of numbers that `GeoPoint` refuses.
    pub(crate) fn refused_point(problem: TypeProblem) -> Coded<Self> {
        Self::Point.failure().with_text("problem", problem.code())
    }
}
