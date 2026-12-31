# Changelog

## Unreleased

- The registry of our crates is read from the sparse index of the Repository: the address in `.cargo/config.toml` and the source lines of `Cargo.lock` are switched with the tool (`fs-ci pin-deps --registry`); no package or version changes. (AI-assisted by Claude Sonnet 5.5)

## 0.0.2 - 23.12.2026

- Changed: the kernel family is the 0.8 one (`fs-kernel-types` 0.2.1; pin only).
- Added: feature `compute` (on by default) holds the calculations over `geo` and `geojson`; without it the value types (`Bounds`, `Latitude`, `Longitude`, `GeoCode`, RFC 5870, `Specification`) build with no `geo` and no `rstar`, so a crate that only holds values does not pull them in (additive).
- `Shape::contains(&GeoPoint)`: whether a point lies in a checked geometry, its edge counted as in (additive; for the area match of CUT-alert AL-2a).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- `fs-geo`: strict `geo:` URI reading (RFC 5870), `GeoJSON` geometry check (RFC 7946), bounding box, geodesic distance
  and straight line on WGS 84. Moved from fs-maps.
- Failures are `Coded<GeoCode>`; checked `Latitude`, `Longitude` and `Bounds` (a box may cross the antimeridian);
  conformance kit behind the feature `conformance`.
