# Checklist: fs-lib-geo

What is left to complete this repo.

- [x] First release `fs-geo` 0.0.1, a working version (2026-12-15, tag v0.0.1, served by the registry).
- [ ] FULL review and mutation tests of the `geo:` URI and `GeoJSON` readers (hostile input: huge coordinates lists, nested geometries, NaN and infinity, antimeridian boxes) before V1.
- [ ] Decide with the places contract (fs-module-place) whether `Latitude`, `Longitude` and `Bounds` move to a shared kernel type; until then they stay here (fs-tiles and fs-map-module use them).
