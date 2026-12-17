import test from "node:test";
import assert from "node:assert/strict";
import { initPaneLayout } from "../web/pane-layout.js";

function workspace(saved = {}, width = 1920, height = 1080) {
  const resizeCallbacks = [];
  let stored = JSON.stringify(saved);
  let writes = 0;
  const listeners = new Map();
  const element = () => ({
    style: {},
    attributes: {},
    setAttribute(key, value) { this.attributes[key] = value; },
    addEventListener(type, callback) { listeners.set(this, { ...listeners.get(this), [type]: callback }); },
    setPointerCapture() {},
    focus() {},
  });
  const panes = ["cw-pane", "logging-pane", "spots-pane", "log-pane"].map((id) => {
    const classes = new Set();
    const body = element();
    const handle = element();
    const toggle = element();
    const pane = Object.assign(element(), {
      id,
      classList: {
        toggle(name, enabled) { enabled ? classes.add(name) : classes.delete(name); },
        add(name) { classes.add(name); },
        remove(name) { classes.delete(name); },
      },
      querySelector(selector) { return { ".pane-body": body, ".pane-toggle": toggle, ".pane-drag": handle }[selector]; },
      getBoundingClientRect() {
        return { x: parseFloat(this.style.left || 0), y: parseFloat(this.style.top || 0),
          width: Math.min(332, innerWidth - 16),
          height: classes.has("collapsed") ? 43 : Math.min(500, innerHeight - 110) };
      },
    });
    Object.defineProperties(pane, {
      offsetWidth: { get() { return this.getBoundingClientRect().width; } },
      offsetHeight: { get() { return this.getBoundingClientRect().height; } },
    });
    return pane;
  });
  const reset = element();
  globalThis.innerWidth = width;
  globalThis.innerHeight = height;
  globalThis.localStorage = {
    getItem() { return stored; },
    setItem(key, value) { stored = value; writes++; },
  };
  globalThis.document = {
    querySelectorAll(selector) { return selector === ".floating-pane" ? panes : []; },
    querySelector() { return null; },
    getElementById(id) { return id === "reset-layout" ? reset : element(); },
  };
  globalThis.window = { addEventListener(type, callback) { listeners.set(type, callback); } };
  globalThis.ResizeObserver = class {
    constructor(callback) { resizeCallbacks.push(callback); }
    observe() {}
  };
  initPaneLayout();
  return {
    panes,
    get stored() { return stored; },
    get writes() { return writes; },
    event(target, type, event) { listeners.get(target)[type](event); },
    resize(width, height) {
      globalThis.innerWidth = width;
      globalThis.innerHeight = height;
      listeners.get("resize")();
      resizeCallbacks.forEach((callback) => callback());
    },
  };
}

function assertReachable(panes) {
  for (const pane of panes) {
    const rect = pane.getBoundingClientRect();
    assert.ok(rect.x >= 8 && rect.x + rect.width <= innerWidth - 8, `${pane.id} within horizontal bounds`);
    assert.ok(rect.y >= 72 && rect.y + rect.height <= innerHeight, `${pane.id} below toolbar and within vertical bounds`);
  }
}

test("shrinking keeps every pane reachable and growing restores the preferred layout", () => {
  const app = workspace({ "cw-pane": { x: 1400, y: 500, collapsed: false } });
  const initial = app.panes.map((pane) => pane.getBoundingClientRect());
  app.resize(390, 300);
  assertReachable(app.panes);
  assert.equal(app.writes, 0, "automatic repositioning must not overwrite saved preferences");
  app.resize(1920, 1080);
  assert.deepEqual(app.panes.map((pane) => pane.getBoundingClientRect()), initial);
});

test("reloading a large-screen layout on a small screen keeps all panes reachable", () => {
  const app = workspace({ "cw-pane": { x: 9000, y: 9000, collapsed: false } }, 390, 300);
  assertReachable(app.panes);
});

test("dragging or keyboard movement after shrink starts from the visible position", () => {
  const app = workspace({ "cw-pane": { x: 1400, y: 500, collapsed: false } });
  app.resize(390, 300);
  const pane = app.panes[0];
  const handle = pane.querySelector(".pane-drag");
  const before = pane.getBoundingClientRect();
  app.event(handle, "pointerdown", { button: 0, pointerId: 1, clientX: 100, clientY: 90 });
  app.event(handle, "pointermove", { pointerId: 1, clientX: 90, clientY: 90 });
  app.event(handle, "pointerup", {});
  assert.equal(pane.getBoundingClientRect().x, before.x - 10);
  app.event(handle, "keydown", { key: "ArrowLeft", preventDefault() {} });
  assert.equal(pane.getBoundingClientRect().x, before.x - 20);
  assert.equal(JSON.parse(app.stored)[pane.id].x, before.x - 20);
  assertReachable(app.panes);
});
