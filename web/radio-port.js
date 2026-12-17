const key = "field-station.radio-port.v1";
let lastPort = null;
let forceChooser = false;
let warning = "";

function identity(port) {
  const info = port.getInfo?.() || {};
  if (info.usbVendorId === undefined && !info.bluetoothServiceClassId)
    return null;
  return JSON.stringify([
    info.usbVendorId ?? null,
    info.usbProductId ?? null,
    info.bluetoothServiceClassId ?? null,
  ]);
}

export async function selectRadioPort() {
  const choose = forceChooser;
  forceChooser = false;
  if (!choose && navigator.serial.getPorts) {
    const granted = await navigator.serial.getPorts();
    if (lastPort && granted.includes(lastPort)) return lastPort;
    let saved;
    try {
      saved = JSON.parse(localStorage.getItem(key) || "null");
    } catch {
      warning =
        "Browser storage unavailable; choose the radio port again next time.";
    }
    if (saved?.version === 1 && typeof saved.identity === "string") {
      const matches = granted.filter(
        (port) => identity(port) === saved.identity,
      );
      // Web Serial exposes no serial number/COM path. Never guess between two
      // otherwise identical interfaces; let the operator choose again.
      if (matches.length === 1) return matches[0];
    }
  }
  return navigator.serial.requestPort();
}

export function rememberRadioPort(port) {
  lastPort = port;
  const id = identity(port);
  if (!id) {
    warning =
      "This interface has no reusable browser identifier; choose it again after reload.";
    try {
      localStorage.removeItem(key);
    } catch {
      /* Warning already explains the limitation. */
    }
    return;
  }
  try {
    localStorage.setItem(key, JSON.stringify({ version: 1, identity: id }));
    warning = "";
  } catch {
    warning = "Radio connected, but the port preference could not be saved.";
  }
}

export function chooseDifferentRadioPort() {
  forceChooser = true;
}
export function radioPortWarning() {
  return warning;
}
