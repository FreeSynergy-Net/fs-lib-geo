//! The tests of the former `geouri.rs` of fs-maps, on `Rfc5870` and `GeoPoint`.

use fs_geo::{GeoCode, Rfc5870, Specification};
use fs_kernel_types::GeoPoint;
use fs_kernel_types::coded::{ErrorCode, Param, message_key};
use proptest::prelude::*;

fn read(text: &str) -> GeoPoint {
    Rfc5870.admit(text).unwrap()
}

#[test]
fn rfc_examples() {
    // RFC 5870 section 3.3 / 9.1 examples
    let g = read("geo:13.4125,103.8667");
    assert_eq!(g, GeoPoint::new(13.4125, 103.8667, None, None).unwrap());
    assert_eq!(read("geo:48.2010,16.3695,183").alt(), Some(183.0));
    let g = read("geo:48.198634,16.371648;crs=wgs84;u=40");
    assert_eq!(g.uncertainty(), Some(40.0));
    assert_eq!(g.to_geo_uri(), "geo:48.198634,16.371648;u=40");
    // equality rules: poles and +-180
    assert_eq!(read("geo:90,-22.43;crs=WGS84"), read("geo:90,46"));
    assert_eq!(read("geo:22.3,-118").lon().to_bits(), (-118.0f64).to_bits());
    assert_eq!(read("GEO:0,-180"), read("geo:0,180"));
    // a free parameter is admitted and not kept
    let g = read("geo:52.52,13.405;foo=bar;Baz");
    assert_eq!(g.to_geo_uri(), "geo:52.52,13.405");
}

#[test]
fn rejects_garbage() {
    for s in [
        "",
        "geo:",
        "geo:1",
        "geo:1,2,3,4",
        "geo:a,b",
        "geo:91,0",
        "geo:0,181",
        "geo:+1,2",
        "geo:1.,2",
        "geo:.5,2",
        "geo:1,2;crs=epsg:4326",
        "geo:1,2;u",
        "geo:1,2;u=-3",
        "geo:1,2;;",
        "http://x",
        "geo:1,2;=x",
        "geo:1,2;a b=c",
        // `crs` and `u` out of their place would be ignored by `geo-uri`
        "geo:1,2;foo=1;u=3",
        "geo:1,2;u=3;crs=wgs84",
        "geo:1,2;u=3;u=4",
        "geo:1,2;baz;crs=nad27",
        " geo:1,2",
        "geo:1,2 ",
        "geo:1e1,2",
        "geo:nan,2",
    ] {
        assert!(Rfc5870.admit(s).is_err(), "{s:?} should fail");
    }
}

proptest! {
    #[test]
    fn roundtrip(lat in -89.9f64..=89.9, lon in -180.0f64..=180.0, alt in proptest::option::of(-500.0f64..9000.0), u in proptest::option::of(0.0f64..1000.0)) {
        let g = GeoPoint::new(lat, lon, alt, u).unwrap();
        prop_assert_eq!(read(&g.to_geo_uri()), g);
    }
}

#[test]
fn failures_are_codes() {
    let failure = Rfc5870.admit("geo:91,0").unwrap_err();
    assert_eq!(failure.clone().erase().message_key(), "geo-error-point");
    assert_eq!(
        failure.erase().param("problem"),
        Some(&Param::Text("place.range".to_owned()))
    );
    for code in GeoCode::ALL {
        assert!(message_key(*code).starts_with("geo-error-"));
    }
}
