import VectorImageLayer from "ol/layer/VectorImage.js";
import VectorSource from "ol/source/Vector.js";
import Feature from "ol/Feature.js";
import Point from "ol/geom/Point.js";
import { fromLonLat } from "ol/proj.js";
import { Style, Circle, Fill, Stroke, Text } from "ol/style.js";

const colors = { CW: "#f1b95b", SSB: "#75a1cf", FT8: "#a7b5fa", FT4: "#a7b5fa" };

export function createSpotLayer() {
  const source = new VectorSource();
  // Reuse a rendered image during drags and animated pans instead of painting
  // every station label each frame. The extra border covers nearby pans.
  const layer = new VectorImageLayer({ source, imageRatio: 1.5 });

  function update(spots, selection) {
    const remaining = new Set();
    const added = [];
    for (const spot of spots) {
      if (!Number.isFinite(spot.latitude) || !Number.isFinite(spot.longitude) ||
          Math.abs(spot.latitude) > 90 || Math.abs(spot.longitude) > 180) continue;
      const id = String(spot.spotId);
      remaining.add(id);
      let feature = source.getFeatureById(id);
      const coordinate = fromLonLat([spot.longitude, spot.latitude]);
      if (!feature) {
        feature = new Feature(new Point(coordinate));
        feature.setId(id);
        added.push(feature);
      } else {
        const previous = feature.getGeometry().getCoordinates();
        if (previous[0] !== coordinate[0] || previous[1] !== coordinate[1])
          feature.getGeometry().setCoordinates(coordinate);
      }
      // Keep click data current without invalidating the renderer for metadata.
      feature.set("spot", spot, true);
      const selected = id === selection;
      const key = JSON.stringify([spot.activator, spot.age, spot.mode, !!spot.worked, selected]);
      if (feature.get("styleKey") === key) continue;
      feature.set("styleKey", key, true);
      feature.setStyle(new Style({
        image: new Circle({
          radius: selected ? 12 : 8,
          fill: new Fill({ color: spot.worked ? "#889095" : colors[spot.mode] || "#bad4db" }),
          stroke: new Stroke({ color: selected ? "#fff" : "#182a3d", width: selected ? 3 : 2 }),
        }),
        text: new Text({
          text: `${spot.activator}\n${spot.age || ""}`,
          offsetY: -21,
          font: "600 12px system-ui",
          fill: new Fill({ color: "#152435" }),
          stroke: new Stroke({ color: "#ffffffef", width: 4 }),
        }),
        zIndex: selected ? 100 : 1,
      }));
    }
    for (const feature of source.getFeatures()) {
      if (!remaining.has(String(feature.getId()))) source.removeFeature(feature);
    }
    if (added.length) source.addFeatures(added);
  }
  return { layer, source, update };
}
