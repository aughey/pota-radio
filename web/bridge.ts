import { initPaneLayout } from "./pane-layout.js";
export { initDecoder, mountDecoder, clearDecoder, startAudio, stopAudio, stopDecoder, mountAudioMonitor } from './cw-audio.js';
import { stationPathLayer, updateStationPath } from "./station-map";
import { initSelectedStationCard, updateSelectedStationCard } from "./selected-station-card";
import { createContactLayer } from "./contact-layer.js";
import { createSpotLayer } from "./spot-layer.js";
export { lookupCallsign } from "./callsign-lookup.js";
import Map from "ol/Map.js";
import View from "ol/View.js";
import TileLayer from "ol/layer/Tile.js";
import OSM from "ol/source/OSM.js";
import { fromLonLat } from "ol/proj.js";
import { createEmpty, extend, isEmpty } from "ol/extent.js";
import "ol/ol.css";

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
const { source, layer, update: updateSpots } = createSpotLayer();
const { layer: contactLayer, update: updateContactMap } = createContactLayer();
let activatorMap = false;
let selection = "";
let choose: (id: string) => void;

export function initMap(callback: (id: string) => void) {
  choose = callback;
  initPaneLayout();
  map = new Map({
    target: "park-map",
    layers: [new TileLayer({ source: new OSM(), preload: 0 }), layer, contactLayer, stationPathLayer],
    view: new View({ center: fromLonLat([-96, 38]), zoom: 4 }),
    controls: undefined,
  });
  initSelectedStationCard(map);
  map.on("singleclick", (event) => {
    // At shared parks, repeated clicks cycle through all activators at the point.
    const hits = map
      .getFeaturesAtPixel(event.pixel, { hitTolerance: 8, layerFilter: candidate => candidate === layer })
      .filter((f) => f.get("spot"));
    if (!hits.length) return;
    const index = hits.findIndex(
      (f) => String(f.get("spot").spotId) === selection,
    );
    choose(String(hits[(index + 1) % hits.length].get("spot").spotId));
  });
  map.on("pointermove", (event) => {
    if (event.dragging || map.getView().getAnimating() || map.getView().getInteracting()) return;
    map.getTargetElement().style.cursor = map.hasFeatureAtPixel(event.pixel, { layerFilter: candidate => candidate === layer })
      ? "pointer"
      : "";
  });
  new ResizeObserver(() => map.updateSize()).observe(
    document.getElementById("park-map")!,
  );
}

export function updateMap(json: string, selected: string) {
  selection = selected;
  updateSpots(JSON.parse(json), selected);
}
export function fitMap() {
  const extent = createEmpty();
  for (const fitSource of activatorMap ? [contactLayer.getSource()!] : [source, contactLayer.getSource()!]) {
    if (fitSource.getFeatures().length) extend(extent, fitSource.getExtent());
  }
  if (!isEmpty(extent))
    map
      .getView()
      .fit(extent, {
        padding: [65, 65, 65, 65],
        maxZoom: 10,
        duration: 350,
      });
}
export function showContactMap(json: string, enabled: boolean) {
  activatorMap = enabled;
  updateContactMap(JSON.parse(json));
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
