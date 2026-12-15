//! The way back to the wire, for the round trip of the kit.
//!
//! Pattern: Adapter – what a rule admits writes itself as the text that rule reads.

use fs_kernel_types::GeoPoint;

use crate::Shape;

/// Pattern: Adapter – an admitted object as the text its rule reads.
pub trait ToWire {
    /// The text.
    fn to_wire(&self) -> String;
}

impl ToWire for GeoPoint {
    fn to_wire(&self) -> String {
        self.to_geo_uri()
    }
}

impl ToWire for Shape {
    fn to_wire(&self) -> String {
        self.to_geojson()
    }
}

/// The geometry of a feature, written as a feature.
impl ToWire for Option<Shape> {
    fn to_wire(&self) -> String {
        let geometry = self
            .as_ref()
            .map_or_else(|| "null".to_owned(), Shape::to_geojson);
        format!(r#"{{"type":"Feature","geometry":{geometry},"properties":null}}"#)
    }
}
