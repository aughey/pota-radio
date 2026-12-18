import test from "node:test";
import assert from "node:assert/strict";
import { createSpotLayer } from "../web/spot-layer.js";

const spot = (spotId, extra = {}) => ({ spotId, activator: "W9ABC", latitude: 38, longitude: -96, mode: "CW", age: "2m ago", ...extra });

test("clock and metadata refreshes reuse markers without invalidating the layer", () => {
  const { source, update } = createSpotLayer();
  update([spot(1)], "");
  const feature = source.getFeatureById("1");
  const revision = source.getRevision();
  const style = feature.getStyle();
  update([spot(1, { comments: "Updated report" })], "");
  assert.equal(source.getFeatureById("1"), feature);
  assert.equal(feature.getStyle(), style);
  assert.equal(source.getRevision(), revision);
  assert.equal(feature.get("spot").comments, "Updated report");
});

test("selection and ages update only affected styles and preserve shared park markers", () => {
  const { source, update } = createSpotLayer();
  update([spot(1), spot(2)], "1");
  const first = source.getFeatureById("1"), second = source.getFeatureById("2");
  assert.equal(source.getFeatures().length, 2);
  assert.equal(first.getStyle().getImage().getRadius(), 12);
  update([spot(1), spot(2, { age: "3m ago", worked: true })], "2");
  assert.equal(first.getStyle().getImage().getRadius(), 8);
  assert.equal(second.getStyle().getImage().getRadius(), 12);
  assert.equal(second.getStyle().getText().getText(), "W9ABC\n3m ago");
  assert.equal(second.getStyle().getImage().getFill().getColor(), "#889095");
});

test("feed changes move, add and remove markers and reject invalid coordinates", () => {
  const { source, update } = createSpotLayer();
  update([spot(1), spot(2)], "");
  const first = source.getFeatureById("1");
  const coordinate = first.getGeometry().getCoordinates().slice();
  update([spot(1, { longitude: -90 }), spot(3), spot(4, { latitude: null }), spot(5, { longitude: 181 })], "");
  assert.equal(source.getFeatureById("1"), first);
  assert.notDeepEqual(first.getGeometry().getCoordinates(), coordinate);
  assert.deepEqual(source.getFeatures().map(f => f.getId()).sort(), ["1", "3"]);
  update([], "");
  assert.equal(source.getFeatures().length, 0);
});
