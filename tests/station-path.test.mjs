import test from "node:test";
import assert from "node:assert/strict";
import { gridSquare, gridForCoordinate, stationGrid, greatCircle, distanceLabel } from "../web/station-path.js";

const near = (actual, expected, tolerance = 1e-8) => assert.ok(Math.abs(actual - expected) < tolerance, `${actual} ≈ ${expected}`);

test("Maidenhead grids resolve to cell centres at each supported precision", () => {
  assert.deepEqual(gridSquare("FN31").center, [-73, 41.5]);
  const six = gridSquare(" fn31pr ");
  assert.equal(six.grid, "FN31PR");
  near(six.center[0], -72.7083333333);
  near(six.center[1], 41.7291666667);
  for (const grid of ["AA00", "RR99", "EM48SS", "FN31PR42", "AA00AA00", "RR99XX99"]) {
    const result = gridSquare(grid);
    assert.ok(result);
    assert.equal(gridForCoordinate(...result.center), grid.length >= 6 ? grid.slice(0, 6) : grid + "MM");
    assert.ok(result.center[0] > result.bounds[0] && result.center[0] < result.bounds[2]);
    assert.ok(result.center[1] > result.bounds[1] && result.center[1] < result.bounds[3]);
  }
  for (const invalid of ["", "FN", "SS00", "FN3", "FN31YY", "FN31PR4", "FN31PR42AA", "1234"]) assert.equal(gridSquare(invalid), null);
});

test("station location prefers POTA grid and falls back to park coordinates", () => {
  assert.equal(stationGrid({ grid6: "FN31PR", grid4: "EM48", longitude: 0, latitude: 0 }).grid, "FN31PR");
  assert.equal(stationGrid({ grid6: "bad", grid4: "EM48" }).grid, "EM48");
  assert.equal(stationGrid({ longitude: -72.7, latitude: 41.72 }).grid, "FN31PR");
  assert.equal(stationGrid({ longitude: null, latitude: null }), null);
  assert.equal(stationGrid(null), null);
  assert.equal(gridForCoordinate(181, 0), null);
});

test("great circle uses spherical distance and curves toward the pole", () => {
  const arc = greatCircle([-90, 40], [0, 40]);
  near(arc.meters, 7293897.181, 1);
  assert.ok(arc.coordinates[64][1] > 49);
  near(arc.coordinates[0][0], -90);
  near(arc.coordinates.at(-1)[0], 0);
  near(arc.coordinates.at(-1)[1], 40);
  near(greatCircle([0, 0], [90, 0]).meters, Math.PI * 6371008.8 / 2);
  near(greatCircle([0, 0], [0, 0]).meters, 0);
  assert.match(distanceLabel(1609344), /1,609 km \/ 1,000 mi/);
});

test("dateline and antipodal paths stay finite and avoid a world-spanning jump", () => {
  const arc = greatCircle([179, 30], [-179, 30]);
  assert.ok(arc.meters < 200000);
  near(arc.coordinates.at(-1)[0], 181);
  for (const route of [arc, greatCircle([0, 0], [180, 0]), greatCircle([0, 89], [180, 89])]) {
    assert.ok(Number.isFinite(route.meters));
    route.coordinates.forEach(([lon, lat], i, points) => {
      assert.ok(Number.isFinite(lon) && Number.isFinite(lat));
      if (i) assert.ok(Math.abs(lon - points[i - 1][0]) <= 180);
    });
  }
});
