# Checklist: fs-lib-geo

What is left to complete this repo.

- [x] First release `fs-geo` 0.0.1, a working version (2026-12-15, tag v0.0.1, served by the registry).
- [ ] FULL review and mutation tests of the `geo:` URI and `GeoJSON` readers (hostile input: huge coordinates lists, nested geometries, NaN and infinity, antimeridian boxes) before V1.
- [ ] Decide with the places contract (fs-module-place) whether `Latitude`, `Longitude` and `Bounds` move to a shared kernel type; until then they stay here (fs-tiles and fs-map-module use them).
- [ ] `Shape::contains` is plain longitude/latitude geometry: a polygon that crosses the antimeridian uncut is taken the long way round, and a shape near a pole is not treated on the sphere. Decide with the alert cut (AL-1 `AreaMatch`) whether a spherical test is needed before alerts rely on it.
- [ ] `Shape::contains` answers false when the stored geometry cannot be turned into a `geo::Geometry` (read as "not in", a missed warning for alerts). Keep the `geo::Geometry` inside `Shape`, built once when the shape is admitted, so the failure cannot happen (3d N1).
- [ ] Same change: `contains` then needs no conversion on every call (3d N2).
