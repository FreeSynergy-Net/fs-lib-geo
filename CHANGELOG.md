# Changelog

## Unreleased

- `Shape::contains(&GeoPoint)`: whether a point lies in a checked geometry, its edge counted as in (additive; for the area match of CUT-alert AL-2a).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- `fs-geo`: strict `geo:` URI reading (RFC 5870), `GeoJSON` geometry check (RFC 7946), bounding box, geodesic distance
  and straight line on WGS 84. Moved from fs-maps.
- Failures are `Coded<GeoCode>`; checked `Latitude`, `Longitude` and `Bounds` (a box may cross the antimeridian);
  conformance kit behind the feature `conformance`.
