import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

// Exercise the app-owned capture controller, including the new graph branch.
let moduleId = 0;
async function setup({ failRefresh = false, pendingInput = false } = {}) {
  const contexts = [], workers = [], nodes = [], events = [], listeners = {};
  const track = { stopped: false, stop() { this.stopped = true; } };
  let enumeration = 0, resolveInput;
  const stream = { getTracks: () => [track] };
  Object.defineProperty(globalThis, 'navigator', { configurable: true, value: { mediaDevices: {
    enumerateDevices: async () => {
      if (++enumeration > 1 && failRefresh) throw new Error('Refresh failed');
      return [];
    },
    getUserMedia: () => pendingInput ? new Promise(resolve => { resolveInput = resolve; }) : Promise.resolve(stream),
  } } });
  globalThis.document = { baseURI: 'http://localhost/field-station/', getElementById: () => null };
  globalThis.addEventListener = (type, fn) => { listeners[type] = fn; };
  globalThis.Worker = class {
    messages = [];
    constructor(url) { this.url = url; workers.push(this); }
    postMessage(message) {
      this.messages.push(message);
      if (message.type === 'load') queueMicrotask(() => this.onmessage({ data: { type: 'ready' } }));
    }
    terminate() { this.terminated = true; }
  };
  function node() {
    const param = () => ({ value: 1, setTargetAtTime(value) { this.value = value; } });
    return { connections: [], gain: param(), frequency: param(), Q: param(),
      connect(target) { this.connections.push(target); },
      disconnect(target) { this.connections = target ? this.connections.filter(c => c !== target) : []; },
    };
  }
  globalThis.AudioContext = class {
    state = 'suspended'; sampleRate = 48000; currentTime = 0; closeCalls = 0;
    audioWorklet = { addModule: async () => {} }; destination = node();
    constructor(options) { this.options = options; contexts.push(this); }
    async resume() { this.state = 'running'; }
    async close() { this.closeCalls++; this.state = 'closed'; }
    createMediaStreamSource() { this.source = node(); return this.source; }
    createGain() { return node(); }
    createBiquadFilter() { return node(); }
  };
  globalThis.AudioWorkletNode = class {
    port = { close() {} };
    constructor() { nodes.push(this); }
    connect() {} disconnect() {}
  };
  const monitorUrl = new URL('../web/audio-monitor.js', import.meta.url).href;
  const source = (await readFile(new URL('../web/cw-audio.js', import.meta.url), 'utf8'))
    .replaceAll("'./audio-monitor.js'", JSON.stringify(monitorUrl));
  const api = await import(`data:text/javascript;base64,${Buffer.from(source).toString('base64')}#${moduleId++}`);
  api.initDecoder(event => events.push(JSON.parse(event)));
  await api.mountDecoder();
  return { api, contexts, workers, nodes, events, track, listeners, resolveInput: () => resolveInput(stream) };
}

test('one input fans out to raw CW and monitor; stop releases everything and restart is possible', async () => {
  const s = await setup();
  try {
    await s.api.startAudio('');
    assert.equal(s.contexts.length, 1);
    assert.equal(s.contexts[0].options.latencyHint, 'interactive');
    assert.equal(s.contexts[0].source.connections.length, 3);
    assert.equal(s.contexts[0].source.connections[0], s.nodes[0]);
    const samples = new Float32Array([0.5, -0.25]);
    s.nodes[0].port.onmessage({ data: { samples, sequence: 0 } });
    assert.equal(s.workers[0].messages.at(-1).samples, samples);
    assert.match(s.workers[0].url.href, /field-station\/web\/cw\/cw-worker.js$/);
    await s.api.stopAudio();
    assert.equal(s.contexts[0].source.connections.length, 0);
    assert.equal(s.contexts[0].closeCalls, 1);
    assert.equal(s.track.stopped, true);
    await s.api.startAudio('');
    s.listeners.pagehide();
    await Promise.resolve();
    assert.equal(s.contexts[1].closeCalls, 1);
    assert.equal(s.workers[0].terminated, true);
  } finally { s.api.stopDecoder(); }
});

test('failure after graph creation preserves original error and cleans up once', async () => {
  const s = await setup({ failRefresh: true });
  try {
    await assert.rejects(s.api.startAudio(''), /Refresh failed/);
    assert.equal(s.contexts[0].closeCalls, 1);
    assert.equal(s.contexts[0].source.connections.length, 0);
    assert.equal(s.track.stopped, true);
    await s.api.stopAudio();
    assert.equal(s.contexts[0].closeCalls, 1);
  } finally { s.api.stopDecoder(); }
});

test('stop during input permission cannot resurrect capture or playback', async () => {
  const s = await setup({ pendingInput: true });
  try {
    const starting = s.api.startAudio('');
    for (let i = 0; i < 8; i++) await Promise.resolve();
    await s.api.stopAudio(); s.resolveInput(); await starting;
    assert.equal(s.track.stopped, true);
    assert.equal(s.contexts[0].state, 'closed');
    assert.equal(s.nodes.length, 0);
    assert.equal(s.events.some(event => event.type === 'listening'), false);
  } finally { s.api.stopDecoder(); }
});

test('input disconnection stops the monitor and reports the failure', async () => {
  const s = await setup();
  try {
    await s.api.startAudio(''); s.track.onended();
    await Promise.resolve();
    assert.equal(s.contexts[0].source.connections.length, 0);
    assert.equal(s.contexts[0].state, 'closed');
    assert.equal(s.events.at(-1).message, 'Audio input disconnected');
  } finally { s.api.stopDecoder(); }
});
