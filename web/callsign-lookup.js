const cache = new Map();
let active;
const classes = {
  E: "Amateur Extra",
  G: "General",
  T: "Technician",
  A: "Advanced",
  N: "Novice",
  P: "Technician Plus",
};

function baseCall(raw) {
  return (
    raw
      .trim()
      .toUpperCase()
      .split("/")
      .filter((part) => /^[A-Z0-9]*[0-9][A-Z]+$/.test(part))
      .sort((a, b) => b.length - a.length)[0] || ""
  );
}

export async function lookupCallsign(raw) {
  const call = baseCall(raw);
  if (!call) return JSON.stringify({ status: "not_found", callsign: raw });
  active?.abort();
  const cached = cache.get(call);
  if (cached && cached.until > Date.now()) return JSON.stringify(cached.value);
  const controller = new AbortController();
  active = controller;
  const timer = setTimeout(() => controller.abort(), 12000);
  let answer = { status: "not_found", callsign: call };
  let failed = false;
  const isUS = /^[AKNW][A-Z]?[0-9][A-Z]{1,3}$/.test(call);
  try {
    try {
      const response = await fetch(
        `https://api.hamdb.org/${encodeURIComponent(call)}/json/field-station`,
        { signal: controller.signal },
      );
      if (!response.ok) throw new Error(`HamDB HTTP ${response.status}`);
      const payload = await response.json();
      const record = payload.hamdb?.callsign;
      const status = payload.hamdb?.messages?.status;
      if (status === "OK" && record?.call?.toUpperCase() === call) {
        answer = {
          status: "found",
          callsign: record.call,
          name: [record.fname, record.mi, record.name, record.suffix]
            .filter(Boolean)
            .join(" ")
            .trim(),
          qth: [record.addr2, record.state, record.country]
            .filter(Boolean)
            .join(", "),
          license_class:
            record.country === "United States"
              ? classes[record.class] || record.class || ""
              : record.class || "",
          license_status:
            record.status === "A" ? "Active" : record.status || "",
          home_grid: record.grid || "",
          source: "HamDB",
          source_url: "https://hamdb.org/",
        };
      } else if (status !== "NOT_FOUND") failed = true;
    } catch {
      failed = true;
    }

    if (answer.status !== "found" && isUS && !controller.signal.aborted) {
      try {
        const response = await fetch(
          `https://callook.info/${encodeURIComponent(call)}/json`,
          { signal: controller.signal },
        );
        if (!response.ok) throw new Error(`Callook HTTP ${response.status}`);
        const record = await response.json();
        if (
          record.status === "VALID" &&
          record.current?.callsign?.toUpperCase() === call
        ) {
          answer = {
            status: "found",
            callsign: call,
            name: record.name || "",
            qth: record.address?.line2 || "United States",
            license_class: record.current.operClass || "",
            license_status: "Active",
            home_grid: record.location?.gridsquare || "",
            source: "Callook / FCC",
            source_url: "https://callook.info/",
          };
        } else if (record.status !== "INVALID") failed = true;
        else failed = false;
      } catch {
        failed = true;
      }
    }
    if (answer.status !== "found" && (failed || controller.signal.aborted))
      throw new Error(
        "Free callbook lookup is unavailable. You can still use the QRZ link.",
      );
    if (cache.size >= 300) cache.delete(cache.keys().next().value);
    cache.set(call, {
      until: Date.now() + (answer.status === "found" ? 86400000 : 300000),
      value: answer,
    });
    return JSON.stringify(answer);
  } finally {
    clearTimeout(timer);
    if (active === controller) active = null;
  }
}
