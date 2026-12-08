# Changelog

## 0.0.1 (not released)

- `fs-geo`: strict `geo:` URI reading (RFC 5870), `GeoJSON` geometry check (RFC 7946), bounding box, geodesic distance
  and straight line on WGS 84. Moved from fs-maps.
- Failures are `Coded<GeoCode>`; checked `Latitude`, `Longitude` and `Bounds` (a box may cross the antimeridian);
  conformance kit behind the feature `conformance`.
