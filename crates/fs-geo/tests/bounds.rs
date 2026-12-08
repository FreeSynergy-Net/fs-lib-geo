//! The checked box (T0).

use fs_geo::{Bounds, GeoCode, Latitude, Longitude};

fn lon(degrees: f64) -> Longitude {
    Longitude::new(degrees).unwrap()
}

fn lat(degrees: f64) -> Latitude {
    Latitude::new(degrees).unwrap()
}

#[test]
fn edges_are_checked() {
    for bad in [90.5, -91.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Latitude::new(bad).unwrap_err().code(),
            GeoCode::OutsideWgs84
        );
    }
    for bad in [180.5, -181.0, f64::NAN] {
        assert_eq!(
            Longitude::new(bad).unwrap_err().code(),
            GeoCode::OutsideWgs84
        );
    }
    let upside_down = Bounds::new(lon(0.0), lat(2.0), lon(1.0), lat(1.0));
    assert_eq!(upside_down.unwrap_err().code(), GeoCode::BoxOrder);
    let plain = Bounds::new(lon(0.0), lat(0.0), lon(2.0), lat(1.0)).unwrap();
    assert_eq!(plain.to_string(), "0,0,2,1");
    assert_eq!(plain.parts(), vec![plain]);
}

#[test]
fn west_of_greater_than_east_crosses_the_antimeridian() {
    let fiji = Bounds::new(lon(177.0), lat(-20.0), lon(-178.0), lat(-16.0)).unwrap();
    let parts: Vec<String> = fiji.parts().iter().map(Bounds::to_string).collect();
    assert_eq!(parts, ["177,-20,180,-16", "-180,-20,-178,-16"]);
}
