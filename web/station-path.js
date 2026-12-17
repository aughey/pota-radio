const radians = Math.PI / 180;
const earthRadius = 6371008.8;

export function gridSquare(value) {
  const grid = String(value || "").trim().toUpperCase();
  if (!/^[A-R]{2}\d{2}(?:[A-X]{2}(?:\d{2})?)?$/.test(grid)) return null;
  let lon = (grid.charCodeAt(0) - 65) * 20 - 180 + Number(grid[2]) * 2;
  let lat = (grid.charCodeAt(1) - 65) * 10 - 90 + Number(grid[3]);
  let width = 2, height = 1;
  if (grid.length >= 6) {
    width /= 24;
    height /= 24;
    lon += (grid.charCodeAt(4) - 65) * width;
    lat += (grid.charCodeAt(5) - 65) * height;
  }
  if (grid.length === 8) {
    width /= 10;
    height /= 10;
    lon += Number(grid[6]) * width;
    lat += Number(grid[7]) * height;
  }
  return { grid, center: [lon + width / 2, lat + height / 2], bounds: [lon, lat, lon + width, lat + height] };
}

export function gridForCoordinate(lon, lat) {
  if (!Number.isFinite(lon) || !Number.isFinite(lat) || Math.abs(lon) > 180 || Math.abs(lat) > 90) return null;
  let x = Math.min(lon + 180, 360 - 1e-9), y = Math.min(lat + 90, 180 - 1e-9);
  const letter = (n) => String.fromCharCode(65 + n);
  const field = letter(Math.floor(x / 20)) + letter(Math.floor(y / 10));
  x %= 20; y %= 10;
  const square = `${Math.floor(x / 2)}${Math.floor(y)}`;
  x %= 2; y %= 1;
  return field + square + letter(Math.floor(x * 12)) + letter(Math.floor(y * 24));
}

export function stationGrid(spot) {
  return gridSquare(spot?.grid6) || gridSquare(spot?.grid4) ||
    gridSquare(gridForCoordinate(spot?.longitude, spot?.latitude));
}

// Sample the shortest spherical arc, keeping longitude continuous across 180°.
export function greatCircle(start, end) {
  const vector = ([lon, lat]) => [Math.cos(lat * radians) * Math.cos(lon * radians), Math.cos(lat * radians) * Math.sin(lon * radians), Math.sin(lat * radians)];
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const a = vector(start), b = vector(end);
  const axis = cross(a, b);
  const norm = Math.hypot(...axis);
  const angle = Math.atan2(norm, Math.max(-1, Math.min(1, a.reduce((sum, v, i) => sum + v * b[i], 0))));
  // Antipodal points have no unique shortest arc; choose a stable great circle.
  const normal = norm > 1e-12 ? axis.map(v => v / norm) : (() => {
    const fallback = cross(a, Math.abs(a[2]) < .9 ? [0, 0, 1] : [0, 1, 0]);
    const length = Math.hypot(...fallback);
    return fallback.map(v => v / length);
  })();
  const tangent = cross(normal, a);
  const coordinates = [];
  let previousLon = start[0];
  for (let i = 0; i <= 128; i++) {
    const theta = angle * i / 128;
    const p = a.map((v, j) => v * Math.cos(theta) + tangent[j] * Math.sin(theta));
    let lon = Math.atan2(p[1], p[0]) / radians;
    while (lon - previousLon > 180) lon -= 360;
    while (lon - previousLon < -180) lon += 360;
    coordinates.push([lon, Math.atan2(p[2], Math.hypot(p[0], p[1])) / radians]);
    previousLon = lon;
  }
  return { coordinates, meters: angle * earthRadius };
}

export function distanceLabel(meters) {
  return `${Math.round(meters / 1000).toLocaleString()} km / ${Math.round(meters / 1609.344).toLocaleString()} mi`;
}
