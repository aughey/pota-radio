import Map from "ol/Map.js";
import Overlay from "ol/Overlay.js";
import { fromLonLat } from "ol/proj.js";
import { stationGrid } from "./station-path.js";

let overlay: Overlay;
let callsign: HTMLElement, frequency: HTMLElement, name: HTMLElement, age: HTMLElement;

export function initSelectedStationCard(map: Map) {
  const card = document.createElement("div");
  card.className = "selected-station-card";
  card.setAttribute("role", "group");
  card.setAttribute("aria-label", "Selected station on map");
  const heading = document.createElement("div");
  heading.className = "selected-station-card-heading";
  callsign = document.createElement("strong");
  frequency = document.createElement("small");
  frequency.className = "selected-station-card-frequency";
  heading.append(callsign, frequency);
  name = document.createElement("span");
  name.className = "selected-station-card-name";
  age = document.createElement("span");
  age.className = "selected-station-card-age";
  card.append(heading, name, age);
  overlay = new Overlay({ element: card, positioning: "top-center", offset: [0, 22], stopEvent: false, autoPan: false });
  map.addOverlay(overlay);
  // All station labels are drawn on the canvas below this DOM overlay.
  card.parentElement!.style.zIndex = "8";
}

export function updateSelectedStationCard(map: Map, spot: any) {
  if (!spot) { overlay.setPosition(undefined); return; }
  const grid = stationGrid(spot);
  const coordinate = Number.isFinite(spot.longitude) && Number.isFinite(spot.latitude) &&
    Math.abs(spot.longitude) <= 180 && Math.abs(spot.latitude) <= 90
    ? [spot.longitude, spot.latitude] : grid?.center;
  if (!coordinate) { overlay.setPosition(undefined); return; }
  callsign.textContent = spot.activator;
  const khz = Number(spot.frequency);
  frequency.textContent = Number.isFinite(khz) && khz > 0 ? `${(khz / 1000).toFixed(4)} MHz` : "";
  name.textContent = spot.operatorName || spot.lookupStatus || "Operator name unavailable";
  age.textContent = `Last spotted ${spot.age}`;
  const position = fromLonLat(coordinate);
  // Place the card on the same world copy as the selected path at the date line.
  const width = map.getView().getProjection().getExtent()[2] * 2;
  const center = map.getView().getCenter();
  if (center) position[0] += Math.round((center[0] - position[0]) / width) * width;
  overlay.setPosition(position);
}
