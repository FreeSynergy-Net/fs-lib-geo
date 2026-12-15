//! Geodesic distance and the straight line (W1), against known lengths on the WGS 84 ellipsoid.

use fs_geo::{Metric, Rfc7946, Specification, StraightLine, Wgs84Geodesic};
use fs_kernel_types::GeoPoint;

fn at(lat: f64, lon: f64) -> GeoPoint {
    GeoPoint::from_lat_lon(lat, lon).unwrap()
}

fn metres(from: GeoPoint, to: GeoPoint) -> (String, String) {
    Wgs84Geodesic.distance(&from, &to).unwrap().to_parts()
}

#[test]
fn known_lengths() {
    // one degree of the equator: a * pi / 180
    assert_eq!(metres(at(0.0, 0.0), at(0.0, 1.0)).0, "111319.491");
    // the meridian quadrant
    assert_eq!(metres(at(0.0, 0.0), at(90.0, 0.0)).0, "10001965.729");
    assert!(metres(at(0.0, 0.0), at(0.0, 1.0)).1.ends_with("MTR"));
}

#[test]
fn the_short_way_over_the_antimeridian() {
    assert_eq!(metres(at(0.0, 179.5), at(0.0, -179.5)).0, "111319.491");
}

#[test]
fn a_line_knows_its_ends_length_and_shape() {
    let line = StraightLine::between(at(53.55, 9.99), at(53.08, 8.80));
    let back = StraightLine::between(line.to_point(), line.from_point());
    let length = line.length(&Wgs84Geodesic).unwrap();
    assert_eq!(length, back.length(&Wgs84Geodesic).unwrap());
    let shape = line.shape();
    assert_eq!(Rfc7946.admit(&shape.to_geojson()).unwrap(), shape);
    assert_eq!(shape.bounds().unwrap().to_string(), "8.8,53.08,9.99,53.55");
}
