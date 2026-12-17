import Map from "ol/Map.js";
import Feature from "ol/Feature.js";
import VectorLayer from "ol/layer/Vector.js";
import VectorSource from "ol/source/Vector.js";
import Point from "ol/geom/Point.js";
import LineString from "ol/geom/LineString.js";
import Polygon from "ol/geom/Polygon.js";
import { fromLonLat } from "ol/proj.js";
import { Style, Circle, Fill, Stroke, Text } from "ol/style.js";
import { gridSquare, stationGrid, greatCircle, distanceLabel } from "./station-path.js";

const source = new VectorSource({ wrapX: false });
export const stationPathLayer = new VectorLayer({ source, zIndex: 5 });
let previousKey = "", previousMessage = "";

function marker(coordinate: number[], label: string, color: string) {
  const feature = new Feature(new Point(fromLonLat(coordinate)));
  feature.setStyle(new Style({
    image: new Circle({ radius: 8, fill: new Fill({ color }), stroke: new Stroke({ color: "#fff", width: 3 }) }),
    text: new Text({ text: label, offsetY: 23, font: "600 12px system-ui", fill: new Fill({ color: "#152435" }), stroke: new Stroke({ color: "#fff", width: 4 }) }),
  }));
  source.addFeature(feature);
}

function square(grid: any, longitude: number) {
  const [west, south, east, north] = grid.bounds;
  const shift = Math.round((longitude - grid.center[0]) / 360) * 360;
  const feature = new Feature(new Polygon([[
    [west + shift, south], [east + shift, south], [east + shift, north], [west + shift, north], [west + shift, south],
  ].map(point => fromLonLat(point))]));
  feature.setStyle(new Style({ stroke: new Stroke({ color: "#357fc5", width: 1.5 }), fill: new Fill({ color: "#357fc51a" }) }));
  source.addFeature(feature);
}

function fitPath(map: Map) {
  // Reserve space for the fixed header and side panes when the viewport allows.
  let left = 50, right = 50;
  if (innerWidth > 1100) {
    document.querySelectorAll<HTMLElement>(".floating-pane:not(.collapsed)").forEach(pane => {
      const rect = pane.getBoundingClientRect();
      if (rect.right < innerWidth / 2) left = Math.max(left, rect.right + 80);
      if (rect.left > innerWidth / 2) right = Math.max(right, innerWidth - rect.left + 80);
    });
  }
  if (innerWidth - left - right < 240) { left = 40; right = 40; }
  map.getView().cancelAnimations();
  map.getView().fit(source.getExtent(), { padding: [100, right, 90, left], maxZoom: 11, duration: 400 });
}

export function updateStationPath(map: Map, homeValue: string, spot: any) {
  const home = gridSquare(homeValue);
  const target = stationGrid(spot);
  const key = JSON.stringify([homeValue, target?.grid, spot?.activator, spot?.reference]);
  if (key === previousKey) return previousMessage;
  previousKey = key;
  source.clear();
  let message = "";
  if (!home) {
    message = homeValue.trim() ? "Enter a valid 4, 6 or 8 character home grid." : "Set your home grid in Radio & station to show the path.";
    if (target) map.getView().animate({ center: fromLonLat(target.center), duration: 300 });
  } else {
    square(home, home.center[0]);
    marker(home.center, `Home · ${home.grid}`, "#2366a2");
    if (spot && !target) message = "No park grid or coordinates available for this station.";
    else if (target) {
      const arc = greatCircle(home.center, target.center);
      const line = new Feature(new LineString(arc.coordinates.map(point => fromLonLat(point))));
      const distance = distanceLabel(arc.meters);
      line.setStyle([
        new Style({ stroke: new Stroke({ color: "#ffffffcc", width: 6 }) }),
        new Style({ stroke: new Stroke({ color: "#2366a2", width: 3 }) }),
      ]);
      source.addFeature(line);
      const midpoint = new Feature(new Point(fromLonLat(arc.coordinates[64])));
      midpoint.setStyle(new Style({ text: new Text({ text: distance, font: "600 12px system-ui", offsetY: -12, padding: [5, 8, 5, 8], backgroundFill: new Fill({ color: "#fffffff2" }), fill: new Fill({ color: "#183e64" }), stroke: new Stroke({ color: "#fff", width: 2 }) }) }));
      source.addFeature(midpoint);
      const destination = arc.coordinates.at(-1)!;
      square(target, destination[0]);
      marker(destination, `${spot.activator} · ${target.grid}`, "#c58e3d");
      message = `${home.grid} → ${target.grid} · ${distance} (grid centres)`;
    }
    fitPath(map);
  }
  previousMessage = message;
  return message;
}
