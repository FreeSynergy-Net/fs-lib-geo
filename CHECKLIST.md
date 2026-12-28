# Checklist: fs-lib-geo

What is left to complete this repo.

- [x] First release `fs-geo` 0.0.1, a working version (2026-12-15, tag v0.0.1, served by the registry).
- [ ] FULL review and mutation tests of the `geo:` URI and `GeoJSON` readers (hostile input: huge coordinates lists, nested geometries, NaN and infinity, antimeridian boxes) before V1.
- [ ] Decide with the places contract (fs-module-place) whether `Latitude`, `Longitude` and `Bounds` move to a shared kernel type; until then they stay here (fs-tiles and fs-map-module use them).
- [ ] `Shape::contains` is plain longitude/latitude geometry: a polygon that crosses the antimeridian uncut is taken the long way round, and a shape near a pole is not treated on the sphere. Decide with the alert cut (AL-1 `AreaMatch`) whether a spherical test is needed before alerts rely on it.
- [ ] `Shape::contains` answers false when the stored geometry cannot be turned into a `geo::Geometry` (read as "not in", a missed warning for alerts). Keep the `geo::Geometry` inside `Shape`, built once when the shape is admitted, so the failure cannot happen (3d N1).
- [ ] Same change: `contains` then needs no conversion on every call (3d N2).
- [ ] 21.12. Antimeridian and pole handling in shape containment · Shape containment is plain longitude and latitude geometry: a polygon crossing the antimeridian is taken the long way, and shapes near a pole are not spherical; decide whether a spherical test is needed before alerts rely on it (decision needed)
- [ ] 21.12. Conformance kit and shared trait for geo · The reviewer must judge whether the crate must implement a shared trait; the specification and metric traits are defined here without a shared standard (decision needed)
- [ ] 21.12. Containment fails silently on bad stored geometry · Shape containment answers false when the stored geometry cannot be converted, which reads as a missed warning for alerts; keep the converted geometry inside the shape, built once at admission
- [ ] 21.12. Decide whether Latitude, Longitude and Bounds move to a shared kernel type · Waits for the places contract; until then they stay here (decision needed)
- [ ] 21.12. Full review and mutation tests of the readers · Full review and mutation tests of the geo URI and GeoJSON readers with hostile input (huge lists, nested geometries, NaN, infinity, antimeridian boxes) before V1
- [ ] 21.12. Geo parsing behaviour changes need confirmation · Free geo parameters are no longer kept; longitude 180 is held as -180; crs after other parameters is refused; polygon box uses the outer ring; positions with fewer than two numbers fail (decision needed)
- [ ] 21.12. Geodesic distance and straight line · Distance between two points
- [ ] 21.12. Maps features not in this step · Point in area, radius and coarsening are not built; the place-within feature needs point in area
- [ ] 21.12. Minimum Rust version conflict (bug) · The geo library says it needs Rust 1.99 while the candidate crates need 1.88 or lower and our floor is 1.89
- [ ] 21.12. Point-in-area check missing · The geo library needs a contains check for area and point; no point-in-polygon exists yet
- [ ] 21.12. Polar day and night behaviour not verified · The sun crate's polar case is only implied in its docs; verify before use
- [ ] 21.12. Prayer time crate candidates not verified · Only one crate read; three others not read; the computus API not verified
- [ ] 21.12. Remaining review cards and checks · Rename of the feature type; the planned step K1 not done; Windows, lint, minimum-version checks and branch CI not run
- [ ] 21.12. Road search needs its own search index per region · Road search needs its own search index per region, not only tiles
- [ ] 21.12. Straight line not densified or cut at the antimeridian · The straight line has two ends only; drawing needs densifying and the antimeridian cut

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Converting every program (blueprint and forms, no own code)
- [ ] Check GeoJSON support for maps; it becomes step P3 in fs-lib-geo.
- [ ] Check point-in-polygon: within tests only bounding boxes; evaluate crate geo 0.33.1 and write an ADR.
- [ ] 28.12.2026 MOVE TO THE CORE LINE (card of the maps module move, fs-module-map CHECKLIST H0; ruled 28.12.2026): the maps module and the component `fs-components-map` move to the core family (`fs-core-value` and friends, no `fs-kernel-*` in new parts). This lib is a consumer of the kernel line: its coordinate and bounds types (today built on fs-kernel-types 0.2.5). The place of the move is the Place of `fs-object-place` (its own small object: the `geo:` URI, RFC 5870; user correction 28.12.2026, not a value of `fs-core-value`); paging is the paging of the host's list read in `fs-core-object` (no domain object); `Zoom`, `Bounds`, `TileCount` and `SourceName` are built on the core `Place` and live in the map module's crate or a small core-family lib (decided in the map card H2), so this lib's types of that kind go there or are rebuilt on the core values in the same wave; no re-export of the old path, no adapter. Consumers to move in the same wave: fs-module-map, fs-components-map. Waits for the repository `fs-object-place`.

