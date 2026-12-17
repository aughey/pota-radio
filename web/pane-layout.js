const KEY = "field-station.layout.v1";
const TITLES = { "cw-pane": "CW translator", "logging-pane": "Log contact", "spots-pane": "Live activators", "log-pane": "Contact log" };

export function clampPosition(x, y, width, height, viewportWidth, viewportHeight) {
  return {
    x: Math.max(8, Math.min(x, viewportWidth - width - 8)),
    y: Math.max(72, Math.min(y, viewportHeight - height - 32)),
  };
}

export function validLayout(value) {
  if (!value || typeof value !== "object" || Array.isArray(value)) return {};
  return Object.fromEntries(Object.entries(value).filter(([id, pane]) =>
    id in TITLES && pane && Number.isFinite(pane.x) && Number.isFinite(pane.y) && typeof pane.collapsed === "boolean",
  ));
}

export function initPaneLayout() {
  const panes = [...document.querySelectorAll(".floating-pane")];
  let saved = {};
  let top = 10;
  let storageFailed = false;
  const status = document.getElementById("layout-status");
  try { saved = validLayout(JSON.parse(localStorage.getItem(KEY) || "{}")); } catch { /* Use defaults for unavailable or invalid storage. */ }
  const defaults = () => ({
    "cw-pane": { x: 18, y: 78, collapsed: false },
    "logging-pane": { x: innerWidth - 350, y: 78, collapsed: false },
    "spots-pane": { x: 18, y: innerHeight - 84, collapsed: true },
    "log-pane": { x: innerWidth - 350, y: innerHeight - 84, collapsed: true },
  });
  let layout = { ...defaults(), ...saved };
  const persist = () => {
    try {
      localStorage.setItem(KEY, JSON.stringify(layout));
      if (storageFailed) status.textContent = "Layout saved automatically";
      storageFailed = false;
    } catch {
      storageFailed = true;
      status.textContent = "Layout works for this session; browser storage is unavailable.";
    }
  };
  const raise = (pane) => { pane.style.zIndex = String(++top); };
  const place = (pane) => {
    const state = layout[pane.id];
    pane.classList.toggle("collapsed", state.collapsed);
    const body = pane.querySelector(".pane-body");
    body.hidden = state.collapsed;
    const toggle = pane.querySelector(".pane-toggle");
    toggle.textContent = state.collapsed ? "+" : "−";
    toggle.setAttribute("aria-expanded", String(!state.collapsed));
    toggle.setAttribute("aria-label", `${state.collapsed ? "Expand" : "Collapse"} ${TITLES[pane.id]}`);
    const rect = pane.getBoundingClientRect();
    // Keep the preferred location. A temporary smaller window must not overwrite
    // the user's layout; render a safe position and restore it when space returns.
    const position = clampPosition(state.x, state.y, rect.width, rect.height, innerWidth, innerHeight);
    pane.style.left = `${position.x}px`;
    pane.style.top = `${position.y}px`;
    document.querySelector(`[data-pane-target="${pane.id}"]`)?.setAttribute("aria-expanded", String(!state.collapsed));
  };
  for (const pane of panes) {
    place(pane);
    pane.addEventListener("pointerdown", () => raise(pane));
    pane.addEventListener("focusin", () => raise(pane));
    pane.querySelector(".pane-toggle").addEventListener("click", () => {
      layout[pane.id].collapsed = !layout[pane.id].collapsed;
      place(pane);
      persist();
    });
    const handle = pane.querySelector(".pane-drag");
    let drag;
    handle.addEventListener("pointerdown", (event) => {
      if (event.button !== 0) return;
      const rect = pane.getBoundingClientRect();
      drag = { pointer: event.pointerId, xStart: event.clientX, yStart: event.clientY, x: rect.x, y: rect.y };
      handle.setPointerCapture(event.pointerId);
      pane.classList.add("dragging");
    });
    handle.addEventListener("pointermove", (event) => {
      if (!drag || drag.pointer !== event.pointerId) return;
      Object.assign(layout[pane.id], clampPosition(
        drag.x + event.clientX - drag.xStart,
        drag.y + event.clientY - drag.yStart,
        pane.offsetWidth, pane.offsetHeight, innerWidth, innerHeight,
      ));
      place(pane);
    });
    const finish = () => { if (drag) { drag = null; pane.classList.remove("dragging"); persist(); } };
    handle.addEventListener("pointerup", finish);
    handle.addEventListener("pointercancel", finish);
    handle.addEventListener("lostpointercapture", finish);
    handle.addEventListener("keydown", (event) => {
      const delta = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[event.key];
      if (!delta) return;
      event.preventDefault();
      const step = event.shiftKey ? 40 : 10;
      const rect = pane.getBoundingClientRect();
      Object.assign(layout[pane.id], clampPosition(
        rect.x + delta[0] * step, rect.y + delta[1] * step,
        rect.width, rect.height, innerWidth, innerHeight,
      ));
      place(pane);
      persist();
    });
    new ResizeObserver(() => place(pane)).observe(pane);
  }
  document.querySelectorAll("[data-pane-target]").forEach((button) => button.addEventListener("click", () => {
    const pane = document.getElementById(button.dataset.paneTarget);
    layout[pane.id].collapsed = false;
    place(pane);
    raise(pane);
    pane.querySelector(".pane-drag").focus();
    persist();
  }));
  document.getElementById("reset-layout").addEventListener("click", () => {
    layout = defaults();
    panes.forEach(place);
    persist();
  });
  window.addEventListener("resize", () => { panes.forEach(place); });
}
