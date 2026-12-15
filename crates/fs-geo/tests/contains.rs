//! A shape tells whether a point lies in it.

use fs_geo::{Rfc7946, Shape, Specification};
use fs_kernel_types::GeoPoint;

fn at(lat: f64, lon: f64) -> GeoPoint {
    GeoPoint::from_lat_lon(lat, lon).unwrap()
}

fn shape(geojson: &str) -> Shape {
    Rfc7946.admit(geojson).unwrap()
}

const SQUARE: &str = r#"{"type":"Polygon","coordinates":[[[0,0],[4,0],[4,4],[0,4],[0,0]]]}"#;
const WITH_HOLE: &str = r#"{"type":"Polygon","coordinates":[[[0,0],[4,0],[4,4],[0,4],[0,0]],[[1,1],[3,1],[3,3],[1,3],[1,1]]]}"#;

#[test]
fn a_polygon_holds_its_inside_and_its_edge() {
    let square = shape(SQUARE);
    assert!(square.contains(&at(2.0, 2.0)));
    assert!(square.contains(&at(0.0, 2.0)), "the edge counts as in");
    assert!(square.contains(&at(4.0, 4.0)), "a corner counts as in");
    assert!(!square.contains(&at(5.0, 2.0)));
    assert!(!square.contains(&at(-0.1, 2.0)));
}

#[test]
fn a_hole_is_outside() {
    let ring = shape(WITH_HOLE);
    assert!(!ring.contains(&at(2.0, 2.0)));
    assert!(ring.contains(&at(0.5, 0.5)));
    assert!(
        ring.contains(&at(1.0, 2.0)),
        "the edge of the hole counts as in"
    );
}

#[test]
fn a_multipolygon_holds_any_part() {
    let two = shape(
        r#"{"type":"MultiPolygon","coordinates":[[[[0,0],[1,0],[1,1],[0,1],[0,0]]],[[[10,10],[11,10],[11,11],[10,11],[10,10]]]]}"#,
    );
    assert!(two.contains(&at(0.5, 0.5)));
    assert!(two.contains(&at(10.5, 10.5)));
    assert!(!two.contains(&at(5.0, 5.0)));
}

#[test]
fn a_point_and_a_line_hold_what_lies_on_them() {
    let point = shape(r#"{"type":"Point","coordinates":[1,2]}"#);
    assert!(point.contains(&at(2.0, 1.0)));
    assert!(!point.contains(&at(2.0, 1.5)));
    let line = shape(r#"{"type":"LineString","coordinates":[[0,0],[2,2]]}"#);
    assert!(line.contains(&at(1.0, 1.0)));
    assert!(!line.contains(&at(1.0, 0.0)));
}

#[test]
fn an_empty_shape_holds_nothing() {
    assert!(!shape(r#"{"type":"Polygon","coordinates":[]}"#).contains(&at(0.0, 0.0)));
    assert!(!shape(r#"{"type":"GeometryCollection","geometries":[]}"#).contains(&at(0.0, 0.0)));
}
