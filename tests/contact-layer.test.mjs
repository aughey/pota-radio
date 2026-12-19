import test from "node:test";
import assert from "node:assert/strict";
import { fromLonLat } from "ol/proj.js";
import { createContactLayer } from "../web/contact-layer.js";

const now = Date.parse("2026-12-18T01:00:00Z");
const contact = (extra = {}) => ({ call: "W9ABC", utc: "2026-12-18T00:00:00Z", grid: "EM48", activator: false, ...extra });

test("today's UTC contacts render green stars without a live feed, in either role", () => {
  const { layer, source, update } = createContactLayer();
  update([contact(), contact({ call: "K1ABC", activator: true, grid: "FN31" })], now);
  assert.equal(layer.getVisible(), true);
  assert.equal(source.getFeatures().length, 2);
  for (const feature of source.getFeatures()) {
    const image = feature.getStyle().getImage();
    assert.equal(image.getPoints(), 5);
    assert.equal(image.getFill().getColor(), "#26856b");
  }
});

test("only today's UTC contacts render, rejecting yesterday, invalid and future times", () => {
  const { source, update } = createContactLayer();
  const log = [contact(), contact({ utc: "bad" }), contact({ utc: "2026-12-18T02:00:00Z" }), contact({ utc: "2026-12-17T23:59:59.999Z", grid: "FN31" })];
  update(log, now);
  assert.equal(source.getFeatures().length, 1);
  update([log[0]], Date.parse("2026-12-18T23:59:59.999Z"));
  assert.equal(source.getFeatures().length, 1);
  update([log[0]], Date.parse("2026-12-19T00:00:00Z"));
  assert.equal(source.getFeatures().length, 0);
});

test("an unchanged log clears at UTC midnight even for a contact one millisecond old", () => {
  const { source, update } = createContactLayer();
  const log = [contact({ utc: "2026-12-18T23:59:59.999Z" })];
  update(log, Date.parse("2026-12-18T23:59:59.999Z"));
  assert.equal(source.getFeatures().length, 1);
  update(log, Date.parse("2026-12-19T00:00:00Z"));
  assert.equal(source.getFeatures().length, 0);
});

test("saved park coordinates take precedence over home grid and shared locations group calls", () => {
  const { source, update } = createContactLayer();
  update([contact({ map_location: [-96, 38] }), contact({ call: "K1ABC", map_location: [-96, 38] }), contact({ grid: "invalid" })], now);
  assert.equal(source.getFeatures().length, 1);
  assert.deepEqual(source.getFeatures()[0].getGeometry().getCoordinates(), fromLonLat([-96, 38]));
  assert.equal(source.getFeatures()[0].getStyle().getText().getText(), "W9ABC / K1ABC");
});
