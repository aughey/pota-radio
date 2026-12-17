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
const contactSource = new VectorSource({ wrapX: false });
export const contactLayer = new VectorLayer({ source: contactSource, zIndex: 4, visible: false });
let contactKey = "";
export function updateContactMap(contacts: any[], enabled: boolean) {
  contactLayer.setVisible(enabled);
  const key = JSON.stringify(contacts);
  if (key === contactKey) return;
  contactKey = key;
  contactSource.clear();
  const locations = new globalThis.Map<string, { center: number[], calls: Set<string> }>();
  for (const contact of contacts.filter(c => c.activator)) {
    const grid = gridSquare(contact.grid);
    if (!grid) continue;
    const location = locations.get(grid.grid) || { center: grid.center, calls: new Set<string>() };
    location.calls.add(contact.call);
    locations.set(grid.grid, location);
  }
  for (const [grid, location] of locations) {
    const feature = new Feature(new Point(fromLonLat(location.center)));
    feature.setStyle(new Style({
      image: new Circle({ radius: 7, fill: new Fill({ color: "#26856b" }), stroke: new Stroke({ color: "#fff", width: 2 }) }),
      text: new Text({ text: `${[...location.calls].join(" / ")} · ${grid}`, offsetY: -18, font: "600 12px system-ui", fill: new Fill({ color: "#154d40" }), stroke: new Stroke({ color: "#fff", width: 4 }) }),
    }));
    contactSource.addFeature(feature);
  }
}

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

function panTo(map: Map, coordinate: number[]) {
  map.getView().cancelAnimations();
  map.getView().animate({ center: fromLonLat(coordinate), duration: 400 });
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
    message = homeValue.trim() ? "Enter a valid 4, 6 or 8 character station grid." : "Set your station grid (activation grid or home grid) to show the path.";
    if (target) {
      square(target, target.center[0]);
      marker(target.center, spot?.activator || target.grid, "#c58e3d");
      panTo(map, target.center);
    }
  } else {
    square(home, home.center[0]);
    marker(home.center, `Your station · ${home.grid}`, "#2366a2");
    if (spot && !target) message = "No grid or coordinates available for this station.";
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
      marker(destination, "", "#c58e3d");
      message = `${home.grid} → ${target.grid} · ${distance} (grid centres)`;
      panTo(map, arc.coordinates[64]);
    }
    if (!target) panTo(map, home.center);
  }
  previousMessage = message;
  return message;
}
