//! `geo:` URIs, RFC 5870, read strictly.
//!
//! Pattern: Specification – the grammar of the RFC in front of the reader of `fs-kernel-types` (`GeoPoint::from_geo_uri`,
//! on the crate `geo-uri`).
//!
//! Ours because `geo-uri` 0.2.5 is more liberal than the RFC: it takes `+1`, `1.`, `.5`, empty and badly named
//! parameters, and silently ignores a `u` or `crs` it does not find in front. It also leaves the longitude of a
//! pole as written, which the RFC wants compared as 0. Writing a URI is `GeoPoint::to_geo_uri`.

use fs_kernel_types::GeoPoint;
use fs_kernel_types::coded::Coded;

use crate::{GeoCode, Specification};

/// The rule of RFC 5870 with the coordinate system `wgs84`, the only one the RFC defines.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rfc5870;

impl Specification for Rfc5870 {
    type Met = GeoPoint;

    /// Free parameters are admitted and not kept (`GeoPoint` is only the coordinate).
    fn admit(&self, wire: &str) -> Result<GeoPoint, Coded<GeoCode>> {
        let path = wire
            .get(..4)
            .filter(|scheme| scheme.eq_ignore_ascii_case("geo:"))
            .and_then(|_| wire.get(4..))
            .ok_or_else(|| GeoCode::NotGeoUri.failure())?;
        let mut parts = path.split(';');
        coordinates(parts.next().unwrap_or_default())?;
        parameters(parts)?;
        let point = GeoPoint::from_geo_uri(wire).map_err(GeoCode::refused_point)?;
        at_pole(point)
    }
}

/// `num = [ "-" ] 1*DIGIT [ "." 1*DIGIT ]`
fn is_number(text: &str) -> bool {
    let body = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = body
        .split_once('.')
        .map_or((body, None), |(whole, fraction)| (whole, Some(fraction)));
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    digits(whole) && fraction.is_none_or(digits)
}

fn coordinates(text: &str) -> Result<(), Coded<GeoCode>> {
    let numbers: Vec<&str> = text.split(',').collect();
    if (2..=3).contains(&numbers.len()) && numbers.iter().all(|n| is_number(n)) {
        Ok(())
    } else {
        Err(GeoCode::UriCoordinates.failure())
    }
}

/// `p = [ crsp ] [ uncp ] *parameter`: `crs` only first, `u` only first or right after `crs`.
fn parameters<'a>(parts: impl Iterator<Item = &'a str>) -> Result<(), Coded<GeoCode>> {
    let mut uncertainty_may_follow = true;
    for (index, part) in parts.enumerate() {
        let (name, value) = part
            .split_once('=')
            .map_or((part, None), |(name, value)| (name, Some(value)));
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(GeoCode::UriParameter.failure());
        }
        match (name.to_ascii_lowercase().as_str(), value) {
            ("crs", Some(system)) if index == 0 => {
                if !system.eq_ignore_ascii_case("wgs84") {
                    return Err(GeoCode::UriCrs.failure());
                }
                continue;
            }
            ("u", Some(metres))
                if uncertainty_may_follow && !metres.starts_with('-') && is_number(metres) => {}
            ("crs" | "u", _) => return Err(GeoCode::UriParameter.failure()),
            _ => {}
        }
        uncertainty_may_follow = false;
    }
    Ok(())
}

/// RFC 5870 section 3.4: at the poles every longitude is the same place; it is held as 0.
fn at_pole(point: GeoPoint) -> Result<GeoPoint, Coded<GeoCode>> {
    if point.lat().abs() < 90.0 {
        return Ok(point);
    }
    GeoPoint::new(point.lat(), 0.0, point.alt(), point.uncertainty())
        .map_err(GeoCode::refused_point)
}
