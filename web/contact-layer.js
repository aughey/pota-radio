import Feature from "ol/Feature.js";
import VectorLayer from "ol/layer/Vector.js";
import VectorSource from "ol/source/Vector.js";
import Point from "ol/geom/Point.js";
import { fromLonLat } from "ol/proj.js";
import { Style, RegularShape, Fill, Stroke, Text } from "ol/style.js";
import { gridSquare } from "./station-path.js";

export function createContactLayer() {
  const source = new VectorSource({ wrapX: false });
  const layer = new VectorLayer({ source, zIndex: 6 });
  let previousKey = "";
  function update(contacts, now = Date.now()) {
    const startOfDay = new Date(now).setUTCHours(0, 0, 0, 0);
    const recent = contacts.filter(contact => {
      const timestamp = Date.parse(contact.utc);
      return timestamp >= startOfDay && timestamp <= now;
    });
    const key = JSON.stringify(recent);
    if (key === previousKey) return;
    previousKey = key;
    source.clear();
    const locations = new Map();
    for (const contact of recent) {
      const coordinate = contact.map_location;
      const valid = Array.isArray(coordinate) && coordinate.length === 2 &&
        coordinate.every(Number.isFinite) && Math.abs(coordinate[0]) <= 180 && Math.abs(coordinate[1]) <= 90;
      const center = valid ? coordinate : gridSquare(contact.park_grid || contact.grid)?.center;
      if (!center) continue;
      const locationKey = JSON.stringify(center);
      const location = locations.get(locationKey) || { center, calls: new Set() };
      location.calls.add(contact.call);
      locations.set(locationKey, location);
    }
    for (const location of locations.values()) {
      const feature = new Feature(new Point(fromLonLat(location.center)));
      feature.setStyle(new Style({
        image: new RegularShape({ points: 5, radius: 12, radius2: 5,
          fill: new Fill({ color: "#26856b" }), stroke: new Stroke({ color: "#fff", width: 2 }) }),
        text: new Text({ text: [...location.calls].join(" / "), offsetY: -21,
          font: "600 12px system-ui", fill: new Fill({ color: "#154d40" }),
          stroke: new Stroke({ color: "#fff", width: 4 }) }),
      }));
      source.addFeature(feature);
    }
  }
  return { source, layer, update };
}
