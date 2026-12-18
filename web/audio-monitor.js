// The monitor branches directly from capture, before decoder chunking/resampling.
// All filtering stays on the browser's audio rendering thread.
let active;
let outputDevices = [];
let outputId = '';
const settings = { bandpass: true, center: 700, bandwidth: 200, notch: false, notchHz: 1000, notchWidth: 50, bypass: false, volume: 0.15 };
const bounds = { center: [200, 3000], bandwidth: [50, 3000], notchHz: [100, 4000], notchWidth: [10, 500], volume: [0, 0.5] };

export function monitorSettings(values) {
  const result = { ...settings, ...values };
  for (const [name, [min, max]] of Object.entries(bounds)) {
    const value = Number(result[name]);
    if (!Number.isFinite(value)) throw new Error(`Invalid ${name}`);
    result[name] = Math.max(min, Math.min(max, value));
  }
  return result;
}

function smooth(param, value, context) {
  param.setTargetAtTime(value, context.currentTime, 0.015);
}

export function createFilterGraph(context, source) {
  const filters = [context.createBiquadFilter(), context.createBiquadFilter()];
  filters.forEach(filter => { filter.type = 'bandpass'; });
  const notch = context.createBiquadFilter();
  notch.type = 'notch';
  const pass = context.createGain(), dry = context.createGain();
  const notchWet = context.createGain(), notchDry = context.createGain();
  const mix = context.createGain(), volume = context.createGain();
  volume.gain.value = 0; // Every new session requires explicit playback.
  source.connect(filters[0]); filters[0].connect(filters[1]); filters[1].connect(pass);
  source.connect(dry); pass.connect(mix); dry.connect(mix);
  mix.connect(notch); notch.connect(notchWet); mix.connect(notchDry);
  notchWet.connect(volume); notchDry.connect(volume); volume.connect(context.destination);
  let playing = false;
  function update(values) {
    const s = monitorSettings(values);
    for (const filter of filters) {
      smooth(filter.frequency, s.center, context);
      // Two equal sections: compensate Q so the combined -3 dB width is
      // approximately the requested Hz width (best for narrow CW passbands).
      smooth(filter.Q, Math.max(0.1, 0.643594 * s.center / s.bandwidth), context);
    }
    smooth(notch.frequency, s.notchHz, context);
    smooth(notch.Q, s.notchHz / s.notchWidth, context);
    const band = s.bandpass && !s.bypass, reject = s.notch && !s.bypass;
    smooth(pass.gain, band ? 1 : 0, context); smooth(dry.gain, band ? 0 : 1, context);
    smooth(notchWet.gain, reject ? 1 : 0, context); smooth(notchDry.gain, reject ? 0 : 1, context);
    smooth(volume.gain, playing ? s.volume : 0, context);
  }
  update(settings);
  return {
    update,
    play(value) { playing = value; update(settings); },
    dispose() {
      volume.gain.value = 0;
      source.disconnect(filters[0]); source.disconnect(dry);
      [...filters, notch, pass, dry, notchWet, notchDry, mix, volume].forEach(node => node.disconnect());
    },
  };
}

function panel() { return document.getElementById('audio-monitor'); }
function status(message) { const el = panel()?.querySelector('[role="status"]'); if (el) el.textContent = message; }
function renderState() {
  const root = panel();
  if (!root?.querySelector('[data-play]')) return;
  root.querySelector('[data-play]').disabled = !active || active.busy;
  root.querySelector('[data-play]').textContent = active?.playing ? 'Mute playback' : 'Play received audio';
  root.querySelector('[data-output]').disabled = !!active?.playing || !!active?.busy;
}

export function createMonitor(context, source) {
  const graph = createFilterGraph(context, source);
  const instance = { context, graph, playing: false, busy: false };
  active = instance;
  renderState();
  status('Input ready · playback muted');
  return {
    dispose() {
      if (active === instance) active = undefined;
      graph.dispose();
      renderState();
    },
  };
}

export function resetMonitor() {
  renderState();
  status('Start listening above, then enable playback.');
}

export function updateMonitorDevices(devices) {
  outputDevices = devices.filter(d => d.kind === 'audiooutput' && d.deviceId && d.deviceId !== 'default');
  const select = panel()?.querySelector('[data-output]');
  if (!select) return;
  select.replaceChildren(new Option('System default output', ''));
  outputDevices.forEach((d, i) => select.add(new Option(d.label || `Audio output ${i + 1}`, d.deviceId)));
  if (outputId && !outputDevices.some(d => d.deviceId === outputId)) {
    select.add(new Option('Selected output unavailable', outputId));
    if (active?.playing) {
      active.graph.play(false); active.playing = false;
      status('Output disconnected · playback muted. Choose an output and play again.');
    }
  }
  select.value = outputId;
  renderState();
}

export function mountAudioMonitor() {
  requestAnimationFrame(() => {
    const root = panel();
    if (!root || root.childElementCount) return;
    root.className = 'audio-monitor';
    root.innerHTML = `
      <details open><summary>Experimental · filtered audio playback</summary>
      <p>Use headphones or a receive-only output. A radio transmit audio device can feed audio back into the radio. The CW decoder keeps receiving the original audio.</p>
      <label>Playback output<select data-output aria-label="Playback output"></select></label>
      <div class="monitor-actions"><button type="button" data-play disabled>Play received audio</button>
      <label><input type="checkbox" data-setting="bypass">Bypass filters</label></div>
      <div class="monitor-filters">
      <label><input type="checkbox" data-setting="bandpass">Isolate station (passband)</label>
      <label>Station tone (Hz)<input type="range" min="200" max="3000" step="10" data-setting="center"><output data-value="center"></output></label>
      <label>Approx. bandwidth (Hz)<input type="range" min="50" max="3000" step="10" data-setting="bandwidth"><output data-value="bandwidth"></output></label>
      <label><input type="checkbox" data-setting="notch">Reject interfering tone (notch)</label>
      <label>Notch tone (Hz)<input type="range" min="100" max="4000" step="10" data-setting="notchHz"><output data-value="notchHz"></output></label>
      <label>Notch width (Hz)<input type="range" min="10" max="500" step="10" data-setting="notchWidth"><output data-value="notchWidth"></output></label>
      <label>Playback level<input type="range" min="0" max="0.5" step="0.01" data-setting="volume"><output data-value="volume"></output></label>
      </div><p role="status">Start listening above, then enable playback.</p>
      <p>Try a 700 Hz station tone and 100–250 Hz bandwidth for CW. Narrow filters can ring and soften fast Morse. Bypass compares with the original audio at the same playback level.</p></details>`;
    for (const input of root.querySelectorAll('[data-setting]')) {
      const key = input.dataset.setting;
      const label = root.querySelector(`[data-value="${key}"]`);
      if (input.type === 'checkbox') input.checked = settings[key];
      else input.value = settings[key];
      const show = () => { if (label) label.textContent = key === 'volume' ? `${Math.round(settings[key] * 100)}%` : String(settings[key]); };
      show();
      input.addEventListener('input', () => {
        Object.assign(settings, monitorSettings({ [key]: input.type === 'checkbox' ? input.checked : Number(input.value) }));
        active?.graph.update(settings); show();
      });
    }
    const output = root.querySelector('[data-output]');
    output.addEventListener('change', () => { outputId = output.value; });
    root.querySelector('[data-play]').addEventListener('click', async () => {
      const current = active;
      if (!current || current.busy) return;
      if (current.playing) {
        current.graph.play(false); current.playing = false;
        status('Playback muted · decoder continues'); renderState(); return;
      }
      current.busy = true; renderState();
      try {
        if (typeof current.context.setSinkId === 'function') await current.context.setSinkId(outputId);
        else if (outputId) throw new Error('This browser supports only the system default output. Choose that output or use current Chrome/Edge.');
        await current.context.resume();
        if (active !== current) return;
        current.playing = true; current.graph.play(true);
        const latency = current.context.baseLatency + (current.context.outputLatency || 0);
        status(`Playing received audio · ${current.context.sampleRate} Hz · browser-reported output latency ~${Math.round(latency * 1000)} ms (excludes input/device buffering)`);
      } catch (error) {
        if (active === current) status(`Playback stayed muted: ${error.message || error}`);
      } finally { current.busy = false; renderState(); }
    });
    updateMonitorDevices(outputDevices);
    if (active) status('Input ready · playback muted');
    renderState();
  });
}

globalThis.navigator?.mediaDevices?.addEventListener?.('devicechange', async () => {
  try { updateMonitorDevices(await navigator.mediaDevices.enumerateDevices()); }
  catch { /* Existing capture owns input errors; playback failures are shown on Play. */ }
});
