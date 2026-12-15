# fs-lib-geo

Calculations on WGS 84 for FreeSynergy programs. Built with help from Claude (AI).

## Deutsch

Eine kleine Bibliothek: `geo:`-Adressen streng lesen (RFC 5870), GeoJSON-Geometrien prüfen (RFC 7946), das
umschließende Rechteck bestimmen, die kürzeste Entfernung und die gerade Linie zwischen zwei Punkten berechnen.
Sie speichert nichts, kennt keine Orte, zeichnet nichts und plant keine Routen. Noch nicht veröffentlicht.

## English

A small library: strict reading of `geo:` URIs (RFC 5870), checking of GeoJSON geometries (RFC 7946), bounding box,
geodesic distance and the straight line between two points. It stores nothing, knows no places, draws nothing and
plans no routes. Not released yet.

## For developers

- Crate `fs-geo`. Points are `fs_kernel_types::GeoPoint`, distances are `fs_kernel_types::Measure`.
- It stands on `geo`, `geojson` and (through `fs-kernel-types`) `geo-uri`; none of their types is in the interface.
- Licence: MIT OR Apache-2.0.
