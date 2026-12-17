import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

let moduleId = 0;
async function setup({ failDeviceRefresh = false } = {}) {
  const contexts = [];
  const track = {
    stopped: false,
    onended: null,
    stop() {
      this.stopped = true;
    },
  };
  let enumerations = 0;
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      mediaDevices: {
        enumerateDevices: async () => {
          if (++enumerations > 1 && failDeviceRefresh)
            throw new Error("Device enumeration failed");
          return [];
        },
        getUserMedia: async () => ({ getTracks: () => [track] }),
      },
    },
  });
  globalThis.document = { baseURI: "http://localhost/", addEventListener() {} };
  globalThis.addEventListener = () => {};
  globalThis.Worker = class {
    postMessage(message) {
      if (message.type === "load")
        queueMicrotask(() => this.onmessage({ data: { type: "ready" } }));
    }
    terminate() {}
  };
  globalThis.AudioContext = class {
    constructor() {
      this.state = "suspended";
      this.closeCalls = 0;
      this.sampleRate = 48000;
      this.audioWorklet = { addModule: async () => {} };
      this.destination = {};
      contexts.push(this);
    }
    async resume() {
      this.state = "running";
    }
    createMediaStreamSource() {
      return { connect() {}, disconnect() {} };
    }
    async close() {
      this.closeCalls++;
      if (this.state === "closed")
        throw new Error("Cannot close a closed AudioContext");
      this.state = "closed";
    }
  };
  globalThis.AudioWorkletNode = class {
    constructor() {
      this.port = { close() {} };
    }
    connect() {}
    disconnect() {}
  };
  const source = await readFile(
    new URL("../web/cw-audio.js", import.meta.url),
    "utf8",
  );
  const api = await import(
    `data:text/javascript;base64,${Buffer.from(source).toString("base64")}#${moduleId++}`
  );
  await api.mountDecoder();
  return { api, contexts, track };
}

test("startup failure keeps the original error and closes its context only once", async () => {
  const { api, contexts, track } = await setup({ failDeviceRefresh: true });
  try {
    await assert.rejects(api.startAudio(""), /Device enumeration failed/);
    assert.equal(contexts[0].closeCalls, 1);
    assert.equal(track.stopped, true);
    await api.stopAudio();
    assert.equal(contexts[0].closeCalls, 1);
  } finally {
    api.stopDecoder();
  }
});

test("stop handles an already closed context and can start another session", async () => {
  const { api, contexts, track } = await setup();
  try {
    await api.startAudio("");
    contexts[0].state = "closed"; // The browser/device already released this context.
    await Promise.all([api.stopAudio(), api.stopAudio()]);
    assert.equal(contexts[0].closeCalls, 0);
    assert.equal(track.stopped, true);
    await api.startAudio("");
    await api.stopAudio();
    assert.equal(contexts[1].closeCalls, 1);
  } finally {
    api.stopDecoder();
  }
});
