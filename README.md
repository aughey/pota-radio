# Field Station · POTA Radio

**[Open Field Station](https://aughey.github.io/pota-radio/)** ·
[GitHub repository](https://github.com/aughey/pota-radio) ·
[Pages deployment](https://github.com/aughey/pota-radio/actions/workflows/pages.yml)

A browser-based POTA hunting and activation desk written in Rust and Leptos CSR. OpenLayers
shows OpenStreetMap tiles and live POTA activators. Connect an IC-718, select
a spot to tune, decode CW from a local sound device, and save contacts.

## Run

Requires Rust, the `wasm32-unknown-unknown` target, Trunk, and Node.js 22+.

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
npm ci
npm run dev
```

Open http://localhost:8080 in desktop Chrome or Edge. The server binds to the
local machine. Serial and microphone require localhost or HTTPS. Firefox/Safari
can use the map and log, but Web Serial support is required for radio tuning.
Keep the same browser and origin to access the same saved log.

```powershell
npm run build
```

Publish the complete `dist/` directory on an HTTPS static host. No backend, API
keys or paid mapping service are required. For a repository subpath, use
`npm run build -- --public-url /pota-radio/`. `npm run build:web` must run after changing JS, workers
or model assets; Trunk alone watches Rust/CSS and does not rebuild those assets.

## GitHub Pages

`.github/workflows/pages.yml` follows the `morse-copy` deployment pattern. Pushes
to `main` build and deploy `dist/` through GitHub Pages Actions. Pull requests
build only, and the workflow can also be started manually from Actions. It uses
Node 22, stable Rust with the WASM target, Trunk 0.22.2, locked npm/Rust
dependencies, and the bundled model integrity checks. No test commands run in
this workflow. Keep the wasm-bindgen CLI version in the workflow in sync with
the wasm-bindgen version in `Cargo.lock`.

In the GitHub repository, set **Settings → Pages → Build and deployment → Source**
to **GitHub Actions**, then push to `main`. The workflow derives the base path
from Pages metadata, including repository sites, user sites and custom domains.
The map, CW worker, microphone worklet and WASM assets support repository paths.
Deployments use GitHub's built-in token and require no saved deployment secrets.

## Reusable crates

The computational components live in public repositories:

- [radio-comms](https://github.com/aughey/radio-comms): IC-718 CI-V protocol,
  optional native serial transport (`native`) and Web Serial bindings (`web`).
- [morse-decoder](https://github.com/aughey/morse-decoder): Rust resampling,
  DeepCW preprocessing and CTC decoding, plus the continuous browser decoder
  and model/runtime assets (`web`). Native consumers supply an ONNX inference
  runtime; the browser feature supplies ONNX Runtime Web.

Neither crate depends on Leptos. `Cargo.toml` pins Git dependencies to exact
commits. Native radio code has no JavaScript dependencies; browser features are
only enabled for wasm32. POTA, callbook, contact logging, maps and UI stay here.

This application enables the `web` feature on both crates: `radio-comms`
provides radio connection and tuning, while `morse-decoder` provides microphone
capture and CW decoding. Cargo downloads them directly from GitHub; they do not
need to be published on crates.io. See [Cargo.toml](Cargo.toml) for the pinned
revisions and the [radio-comms README](https://github.com/aughey/radio-comms#readme)
and [morse-decoder README](https://github.com/aughey/morse-decoder#readme) for
their APIs, optional features and reuse in other applications.

`npm run build:web` locates the decoder through `cargo metadata --locked`,
verifies its model/runtime hashes and exports its static assets. It requires
Cargo and network access on the first build; no sibling checkout or npm Git
package is needed. `npm test` runs this app's JS tests and both dependencies'
JS tests from those same Cargo checkouts. Run each crate's Rust tests in its
own repository when developing it. See the crate READMEs for use in other apps.

## Workspace

The map fills the viewport. Drag pane headers to arrange the CW translator,
contact form, live activator grid and contact log; the minus/plus buttons collapse
and expand each pane. Positions and collapsed states are saved in this browser
and restored on reload. The two tables start collapsed. Toolbar buttons reveal
and raise a pane; Reset layout restores the starting arrangement. Focus a pane
header and use arrow keys to move it (Shift moves farther). On smaller screens,
panes are constrained to the viewport and their contents scroll independently.
Resizing or reopening on a smaller screen keeps panes reachable without replacing
their saved positions; those positions return when the window grows again.
Collapsing the CW pane keeps listening active; use Stop listening or Close decoder
to release audio.

## Hunting

- Live activators refresh every 60 seconds. Spots older than 30 minutes expire.
  Feed errors are visible; recent previous results remain available until expiry.
- Search callsigns, park references, park names and locations. Filter band/mode.
  **EFHW · 40 / 20 / 15 / 10m** shows those four antenna bands together. This
  preset also applies to map markers and Page Up/Down station navigation.
  Band and mode selections are saved with your station preferences and restored
  on reload. Older saved station settings are retained when these fields are added.
  Map and list use the same filtered results. Repeated clicks at a shared park
  cycle through overlapping activators. Use Fit parks for the filtered extent.
- Enter your callsign under Radio & station. Connect the radio explicitly;
  restored preferences never connect or change the radio.
- **Start radio + CW** in the toolbar connects the radio, loads DeepCW if needed,
  and starts listening on your saved audio input. It reuses an existing radio or
  audio session. If combined startup fails, devices it opened are stopped again;
  pre-existing connections are retained. It never starts devices just by reloading.
- The CW audio input selection is remembered with station settings. A missing
  saved device remains visible as unavailable; choose a replacement rather than
  silently listening on another microphone. System default follows the OS default.
- The last successfully opened radio port is remembered. On the next explicit
  connection, Web Serial's previously granted ports are matched against the
  saved USB/Bluetooth identity. If permission was revoked, the port is missing,
  or identical interfaces cannot be distinguished, the chooser opens again.
  **Choose another radio port** overrides reuse. Browser APIs do not expose the
  COM path or a unique serial number, so exact restoration is not always possible.
- Choose the CI-V port. Defaults match the existing wsjt-rusty IC-718 setup:
  19200 baud, address 5E, 8N1, no flow control. Match the radio settings and turn
  CI-V 731 mode off. The port must not be in use by another program.
- The connected interface uses active-high RTS for PTT. The app immediately
  lowers RTS (`requestToSend: false`) when the port opens, before reading or
  writing CI-V, and requests receive again when closing. If lowering RTS fails,
  connection fails and the port closes. DTR is left unchanged. Drivers can still
  briefly pulse RTS during port opening, before the browser can set its state.
- The CW listening desk sits above the map. The **Auto-tune on station click**
  checkbox above the map switches between automatic and manual tuning and is
  remembered across reloads. When enabled, a click on either a map activator or
  list entry tunes the connected radio. When disabled, selecting a station fills
  its details and the **Tune radio** button applies its frequency and mode.
- **Page Down** selects the next station in the filtered list; **Page Up**
  selects the previous one. Selection follows the same auto-tune setting as
  clicking. With no selected station, Page Down starts at the first match and
  Page Up at the last. Navigation wraps at either end, ignores held-key repeats
  and pauses while the radio is busy. They also work while text fields or
  selectors have focus. Modified key combinations keep their normal behavior.
  Keyboard navigation skips any callsign logged on the current UTC day,
  regardless of band, mode or park. If no eligible stations remain, selection
  stays unchanged. This does not prevent manually clicking a contacted station.
  Mode and frequency commands are serialized, ACKed, and read back. Connection
  reads the dial without changing it. Failed commands close the session before
  another command can reuse it. Only the last explicit readback (connection, tuning or contact save) is displayed;
  changes made using the radio's dial are not background-polled.
- IC-718 frequency limit is 30 kHz–29.999999 MHz. Other-band spots can still be
  viewed and logged, but tuning is rejected before issuing any command. SSB
  selects LSB below 10 MHz and USB above. FT8/FT4 select USB; no digital-mode
  audio frequency offset is added to POTA's reported dial frequency. Unsupported
  modes display an error. No transmit, PTT or RF power control is exposed.

## Activating

Choose **Activator** in the contact pane's **Operating role** selector. Enter your
activation park reference and activation grid (the park's Maidenhead grid, not
your home grid), and set your callsign under Radio & station. The role, park,
activation grid and transmit power are remembered across reloads.

Enter an incoming caller's callsign. The existing free HamDB / Callook lookup
runs automatically and fills the optional caller grid. Press **Enter** to move
to RST sent, then **Tab** to RST received. You can correct the caller grid or
enter a grid received on air. Lookup failure or a missing grid does not prevent
logging. After a successful save, callsign and notes clear and focus returns to
the caller field; park, reports, frequency, mode and power remain for the next QSO.

With a connected radio, **Log contact** reads the current dial frequency and mode
before saving, including changes made with the radio's dial. A failed radio read
leaves the contact unsaved and retains the form for retry. Without a radio,
enter the actual frequency in MHz and QSO mode yourself. For digital operation,
select FT8/FT4/etc. in QSO mode: the radio reports the underlying sideband rather
than the digital protocol. Enter transmit power in watts in either operating
role; blank power is unknown and is omitted from ADIF. Power is not read from
or set on the radio.

Activator mode replaces live park markers with logged activator contacts in green
and the current caller in gold. **Fit contacts** fits all located activator
contacts in the local log. Locations use grid centres; callbook grids describe
home license locations, which may differ from where a portable caller is
operating. Contacts without a grid remain in the log but have no map marker.
Set your activation grid to see the path and distance to the caller. Live spot
selection and Page Up/Down navigation are inactive while activating.

Activator contacts include your park as `MY_SIG=POTA`, `MY_SIG_INFO` and
`MY_POTA_REF` in ADIF. Hunter contacts keep the contacted park's `SIG`,
`SIG_INFO` and `POTA_REF`. Both roles export power as `TX_PWR`, caller grid as
`GRIDSQUARE`, and your grid as `MY_GRIDSQUARE` when available. JSON backups
include role, power and grids; existing logs without these fields still load.
Field meanings follow the [ADIF specification](https://adif.org/318/ADIF_318.htm).

## CW

Open CW decoder loads the locally hosted DeepCW model and ONNX runtime (about
26 MB before transfer compression). Choose your radio's USB sound input, press
Start listening and allow microphone access. After permission, device names
are available; stop listening before changing input. The model expects a
400–1200 Hz CW sidetone. There is no spectrum display.

The model integration follows the user's `aughey/morse-copy` project. Inference
runs in a dedicated worker using the original spectrogram, CTC and posterior
stitching implementation. Continuous capture uses an AudioWorklet, a phase-
preserving streaming resampler, absolute frame positions and bounded audio
history. Slow inference or missing audio chunks stops with a visible error.
The displayed transcript is limited to the newest 32,000 characters. Pending
characters are provisional; inference adds several seconds of latency.

Listening continues when you switch tabs or windows. Stopping listening or
leaving the page releases microphone tracks and the AudioContext.
Closing the decoder also terminates its worker. Stopping may omit pending final
characters. Audio is processed locally and is not uploaded. Add decoded copy to
contact notes with the provided button, then review it before logging.

### Experimental filtered playback

The CW desk includes an experimental audio monitor. Open the decoder and start
listening, select a **Playback output**,
then press **Play received audio**. Each new capture session starts muted.
Use headphones or a receive-only sound device; selecting a radio's transmit
audio device can send received audio back into its transmit audio path.

Enable **Isolate station** and set the station's audible tone (initially 700 Hz)
and approximate bandwidth (initially 200 Hz). Two cascaded Web Audio bandpass
sections suppress nearby stations. Enable the optional notch and tune its tone
and width to reject an interferer. Either filter can operate alone. **Bypass
filters** compares with the original audio, keeping the same playback level.
Controls update live with short parameter ramps. Very narrow filters can ring
and blur fast CW; stations sharing the same audio tone cannot be separated.

The single captured input branches to the existing unfiltered CW worklet and
to a native Web Audio filter/output graph. Playback does not wait for decoder
inference or its 2048-sample messaging chunks. The context requests interactive
latency; actual delay includes OS/input/output buffering and must be evaluated
with your hardware. The displayed latency is only the browser's output estimate.
Choose a specific output in browsers supporting `AudioContext.setSinkId`
(current desktop Chrome/Edge); other browsers can use the system default.
Output selection errors leave playback muted. Mute playback keeps decoding;
Stop listening, Close decoder and leaving the page release capture and playback.
Input or decoder failure also stops playback. Settings are session-only.

Verification (2026-12-18): `cargo test` passed 13 app tests, `npm test` passed
22 tests including capture/cleanup/cancellation checks, and the production build
passed. The browser audio check passed 15 checks using real offline Web Audio
rendering and simulated output-device selection/failures. At 44.1/48 kHz, the
default passband attenuated a 1000 Hz interferer by 11.4 dB relative to the
selected 700 Hz tone; the notch exceeded 40 dB rejection at its center.
These checks do not establish physical latency, output permissions/routing or
on-air audio quality. After building, run `node scripts/qa-server.mjs` and open
`http://127.0.0.1:8082/__qa/audio` to repeat them without microphone access or
audible playback. Set `QA_PORT` if that local port is already occupied.

## Contact log

Selecting an activator, or entering a caller in Activator mode, automatically looks up the operator using the free HamDB
API, with a Callook/FCC fallback for U.S. calls. No account or API key is required.
The contact pane displays name, license QTH, class/status and home grid, with
source attribution. These describe the home-call record, not the activated park.
Portable prefixes/suffixes are removed for home-call lookup; not all countries
or special-event calls are covered. The existing QRZ profile link remains available.
Lookups are debounced during rapid navigation, bounded by a timeout, and cached
in memory for up to a day (300 entries). Delayed results cannot replace the
currently selected station's information. Lookup failures do not block tuning or
logging, and callbook details are not automatically appended to QSO notes.

Every newly saved contact's notes start with `POTA <park reference>`, such as
`POTA US-1234`. The form shows this fixed prefix above the additional-notes field.
Typed notes and decoded text follow it; it is included in the local log, JSON
backup and ADIF COMMENT even when no additional notes are entered.

Confirm the exchange, reports and park, and press Log contact. Time is UTC at
submission. A connected radio supplies fresh frequency and mode; offline hunting
uses the selected spot, and offline activating uses the entered frequency/mode. Storage success is checked before reporting a saved contact.
Worked status is per UTC day, callsign, park, band and mode. Duplicate contacts
with that same combination are blocked. The log is local to this browser/site;
clearing site data removes it. Export ADIF or JSON backups regularly.

ADIF contains station callsign, UTC date/time, MHz, band, mode, RST reports,
POTA SIG/SIG_INFO/POTA_REF and notes, with FT4 encoded as MFSK/FT4. QRZ lookup
links are included. Import ADIF into QRZ or your preferred logger yourself;
automatic QRZ uploads and POTA submissions are not implemented. JSON is a backup
format; import/restore and editing existing QSOs are not implemented yet.

## Verify

```powershell
cargo test
cargo check --target wasm32-unknown-unknown
npm test
npm run build
```

The component repositories cover CI-V wire vectors and replies; app unit tests
cover POTA decimal frequencies,
filtering, worked-day matching, ADIF output, serial cleanup and streaming
resampler continuity. Device-free checks do not establish physical radio or
on-air decoding performance. See `THIRD_PARTY.md` for source revisions, licenses
and model integrity checks.

See `VERIFICATION.md` for observed browser results and the repeatable continuous
CW model check.
