import { initPaneLayout } from "./pane-layout.js";
import { stationPathLayer, updateStationPath } from "./station-map";
import { initSelectedStationCard, updateSelectedStationCard } from "./selected-station-card";
export { lookupCallsign } from "./callsign-lookup.js";
import Map from "ol/Map.js";
import View from "ol/View.js";
import TileLayer from "ol/layer/Tile.js";
import VectorLayer from "ol/layer/Vector.js";
import OSM from "ol/source/OSM.js";
import VectorSource from "ol/source/Vector.js";
import Feature from "ol/Feature.js";
import Point from "ol/geom/Point.js";
import { fromLonLat } from "ol/proj.js";
import { Style, Circle, Fill, Stroke, Text } from "ol/style.js";
import "ol/ol.css";
import {
  createSerial,
  openSerial,
  closeSerial,
  writeSerial,
  readSerial,
  isSerialOpen,
  serialSupported,
} from "./serial-runtime.js";

let map: Map;
export function scrollCwTranscript() {
  requestAnimationFrame(() => {
    const transcript = document.querySelector<HTMLElement>(".cw-transcript");
    if (transcript) transcript.scrollTop = transcript.scrollHeight;
  });
}
export function revealSelectedStation() {
  requestAnimationFrame(() => {
    const list = document.querySelector<HTMLElement>(".spot-list");
    const row = list?.querySelector<HTMLElement>(".spot-row.selected");
    if (!list || !row || !list.clientHeight) return;
    const bounds = list.getBoundingClientRect();
    const item = row.getBoundingClientRect();
    if (item.top < bounds.top) list.scrollTop += item.top - bounds.top;
    else if (item.bottom > bounds.bottom) list.scrollTop += item.bottom - bounds.bottom;
  });
}
const source = new VectorSource();
let selection = "";
let currentSpots: any[] = [];
let choose: (id: string) => void;
const colors: Record<string, string> = {
  CW: "#f1b95b",
  SSB: "#75a1cf",
  FT8: "#a7b5fa",
  FT4: "#a7b5fa",
};
const layer = new VectorLayer({
  source,
  style: (feature) => {
    const spot = feature.get("spot");
    const selected = String(spot.spotId) === selection;
    const color = colors[spot.mode] || "#bad4db";
    return new Style({
      image: new Circle({
        radius: selected ? 12 : 8,
        fill: new Fill({ color: spot.worked ? "#889095" : color }),
        stroke: new Stroke({
          color: selected ? "#fff" : "#182a3d",
          width: selected ? 3 : 2,
        }),
      }),
      text: new Text({
        text: `${spot.activator}\n${spot.age || ""}`,
        offsetY: -21,
        font: "600 12px system-ui",
        fill: new Fill({ color: "#152435" }),
        stroke: new Stroke({ color: "#ffffffef", width: 4 }),
      }),
      zIndex: selected ? 100 : 1,
    });
  },
});

export function initMap(callback: (id: string) => void) {
  choose = callback;
  initPaneLayout();
  map = new Map({
    target: "park-map",
    layers: [new TileLayer({ source: new OSM(), preload: 0 }), layer, stationPathLayer],
    view: new View({ center: fromLonLat([-96, 38]), zoom: 4 }),
    controls: undefined,
  });
  initSelectedStationCard(map);
  map.on("singleclick", (event) => {
    // At shared parks, repeated clicks cycle through all activators at the point.
    const hits = map
      .getFeaturesAtPixel(event.pixel, { hitTolerance: 8 })
      .filter((f) => f.get("spot"));
    if (!hits.length) return;
    const index = hits.findIndex(
      (f) => String(f.get("spot").spotId) === selection,
    );
    choose(String(hits[(index + 1) % hits.length].get("spot").spotId));
  });
  map.on("pointermove", (event) => {
    map.getTargetElement().style.cursor = map.hasFeatureAtPixel(event.pixel)
      ? "pointer"
      : "";
  });
  new ResizeObserver(() => map.updateSize()).observe(
    document.getElementById("park-map")!,
  );
}

export function updateMap(json: string, selected: string) {
  currentSpots = JSON.parse(json);
  selection = selected;
  source.clear();
  source.addFeatures(
    currentSpots
      .filter(
        (s) =>
          Number.isFinite(s.latitude) &&
          Number.isFinite(s.longitude) &&
          Math.abs(s.latitude) <= 90 &&
          Math.abs(s.longitude) <= 180,
      )
      .map(
        (s) =>
          new Feature({
            geometry: new Point(fromLonLat([s.longitude, s.latitude])),
            spot: s,
          }),
      ),
  );
}
export function fitMap() {
  if (source.getFeatures().length)
    map
      .getView()
      .fit(source.getExtent(), {
        padding: [65, 65, 65, 65],
        maxZoom: 10,
        duration: 350,
      });
}
export function showStationPath(homeGrid: string, json: string) {
  return updateStationPath(map, homeGrid, JSON.parse(json));
}
export function showSelectedStationCard(json: string) {
  updateSelectedStationCard(map, JSON.parse(json));
}

export async function fetchSpots() {
  const response = await fetch("https://api.pota.app/spot/activator", {
    signal: AbortSignal.timeout(15000),
  });
  if (!response.ok) throw new Error(`POTA returned HTTP ${response.status}`);
  const data = await response.json();
  if (!Array.isArray(data))
    throw new Error("POTA returned an unexpected response");
  // API timestamps omit Z but are UTC. Drop stale/invalid records, retain unknown park coordinates in the list.
  const now = Date.now();
  return JSON.stringify(
    data
      .filter((s) => {
        const timestamp = Date.parse(
          s.spotTime?.endsWith("Z") ? s.spotTime : s.spotTime + "Z",
        );
        return (
          !s.invalid &&
          Number.isFinite(timestamp) &&
          now - timestamp <= 30 * 60_000 &&
          timestamp <= now + 60_000 &&
          Number(s.frequency) > 0
        );
      })
      .sort((a, b) => b.spotTime.localeCompare(a.spotTime)),
  );
}
export function download(name: string, text: string) {
  const url = URL.createObjectURL(
    new Blob([text], { type: "text/plain;charset=utf-8" }),
  );
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

let serial: any = null;
export { serialSupported };
export { chooseDifferentRadioPort, radioPortWarning } from "./radio-port.js";
export async function connectSerial(baud: number) {
  if (serial) await closeSerial(serial);
  const next = createSerial();
  serial = next;
  await openSerial(next, baud);
}
export async function disconnectSerial() {
  if (serial) await closeSerial(serial);
  serial = null;
}
export function serialOpen() {
  return serial && isSerialOpen(serial);
}
export async function serialWrite(bytes: Uint8Array) {
  if (!serialOpen()) throw new Error("Radio disconnected");
  await writeSerial(serial, bytes);
}
export async function serialRead(ms: number) {
  if (!serialOpen()) throw new Error("Radio disconnected");
  return readSerial(serial, ms);
}

export {
  initDecoder,
  clearDecoder,
  mountDecoder,
  stopDecoder,
  startAudio,
  stopAudio,
} from "./cw-audio.js";
