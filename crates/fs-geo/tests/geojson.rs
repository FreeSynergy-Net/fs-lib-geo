//! The geometry cases of the former `tests/places.rs` of fs-maps (the place and store cases stay there).

use fs_geo::{GeoCode, Rfc7946, Rfc7946Feature, Specification, StoredGeometry};

#[test]
fn what_rfc_7946_allows_passes() {
    for geometry in [
        r#"{"type":"LineString","coordinates":[]}"#,
        r#"{"type":"LineString","coordinates":[[1,2],[3,4]]}"#,
        r#"{"type":"Polygon","coordinates":[]}"#,
        r#"{"type":"Polygon","coordinates":[[[0,0],[2,0],[2,1],[0.0,0.0]]]}"#,
        r#"{"type":"MultiPoint","coordinates":[]}"#,
        r#"{"type":"MultiPolygon","coordinates":[]}"#,
        r#"{"type":"GeometryCollection","geometries":[]}"#,
    ] {
        let shape = Rfc7946.admit(geometry).unwrap();
        // empty coordinates have no box and must not panic
        let _ = shape.bounds();
        assert_eq!(Rfc7946.admit(&shape.to_geojson()).unwrap(), shape);
    }
}

#[test]
fn rejects_bad_geometries() {
    use GeoCode::{Line, NotGeoJson, OutsideWgs84, Position, Ring};
    for (geometry, why) in [
        (r#"{"type":"Point","coordinates":[200,0]}"#, OutsideWgs84),
        (r#"{"type":"Point","coordinates":[1]}"#, NotGeoJson),
        (r#"{"type":"MultiPoint","coordinates":[[]]}"#, NotGeoJson),
        (r#"{"type":"Point","coordinates":[1,2,3,4]}"#, Position),
        (r#"{"type":"Circle","coordinates":[1,2]}"#, NotGeoJson),
        (r#"{"type":"Point","coordinates":["a",2]}"#, NotGeoJson),
        (r#"{"type":"LineString","coordinates":[[1,2]]}"#, Line),
        (
            r#"{"type":"MultiLineString","coordinates":[[[1,2],[3,4]],[]]}"#,
            Line,
        ),
        (
            r#"{"type":"Polygon","coordinates":[[[0,0],[2,0],[2,1],[0,1]]]}"#,
            Ring,
        ),
        (
            r#"{"type":"Polygon","coordinates":[[[0,0],[2,0],[0,0]]]}"#,
            Ring,
        ),
        (r#"{"type":"Polygon","coordinates":[[]]}"#, Ring),
        (
            r#"{"type":"MultiPolygon","coordinates":[[[[0,0],[2,0],[2,1],[0,1]]]]}"#,
            Ring,
        ),
        (
            r#"{"type":"GeometryCollection","geometries":[{"type":"LineString","coordinates":[[1,2]]}]}"#,
            Line,
        ),
    ] {
        assert_eq!(
            Rfc7946.admit(geometry).unwrap_err().code(),
            why,
            "{geometry}"
        );
    }
}

#[test]
fn a_stored_geometry_needs_only_valid_positions() {
    let open = r#"{"type":"Polygon","coordinates":[[[0,0],[2,0],[2,1],[0,1]]]}"#;
    assert!(StoredGeometry.admit(open).is_ok());
    let outside = r#"{"type":"Point","coordinates":[0,91]}"#;
    assert_eq!(
        StoredGeometry.admit(outside).unwrap_err().code(),
        GeoCode::OutsideWgs84
    );
}

#[test]
fn polygon_and_feature_boxes() {
    let polygon = r#"{"type":"Polygon","coordinates":[[[0,0],[2,0],[2,1],[0,1],[0,0]]]}"#;
    let bounds = Rfc7946.admit(polygon).unwrap().bounds().unwrap();
    assert_eq!(bounds.to_string(), "0,0,2,1");
    let nowhere = r#"{"type":"Feature","geometry":null,"properties":{"title":"Somewhere"}}"#;
    assert_eq!(Rfc7946Feature.admit(nowhere), Ok(None));
}

#[test]
fn geometry_collection_bbox() {
    let feature = r#"{"type":"Feature","properties":{"name":"g"},"geometry":{"type":"GeometryCollection","geometries":[
        {"type":"Point","coordinates":[1,2]},{"type":"LineString","coordinates":[[-3,4],[5,-6]]}]}}"#;
    let b = Rfc7946Feature
        .admit(feature)
        .unwrap()
        .unwrap()
        .bounds()
        .unwrap();
    assert_eq!(b.to_string(), "-3,-6,5,4");
    assert_eq!((b.west().degrees(), b.north().degrees()), (-3.0, 4.0));
}

#[test]
fn the_eastern_edge_keeps_180() {
    let line = r#"{"type":"LineString","coordinates":[[170,0],[180,1]]}"#;
    let bounds = Rfc7946.admit(line).unwrap().bounds().unwrap();
    assert_eq!(bounds.to_string(), "170,0,180,1");
}

#[test]
fn the_box_covers_a_hole_outside_the_outer_ring() {
    let polygon = r#"{"type":"Polygon","coordinates":[[[0,0],[1,0],[1,1],[0,0]],[[50,50],[51,50],[51,51],[50,50]]]}"#;
    let bounds = StoredGeometry.admit(polygon).unwrap().bounds().unwrap();
    assert_eq!(bounds.to_string(), "0,0,51,51");
    let multi = format!(
        r#"{{"type":"MultiPolygon","coordinates":[{}]}}"#,
        "[[[0,0],[1,0],[1,1],[0,0]],[[50,50],[51,50],[51,51],[50,50]]]"
    );
    let bounds = StoredGeometry.admit(&multi).unwrap().bounds().unwrap();
    assert_eq!(bounds.to_string(), "0,0,51,51");
}
