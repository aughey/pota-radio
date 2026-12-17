# Component extraction verification · 2026-12-17

- Public repositories `aughey/radio-comms` and `aughey/morse-decoder` were
  created and tagged `v0.1.0`. Their independent working trees are clean.
- This application's Cargo dependencies pin radio-comms at
  `fda56a954a8e4562a39d69e2b6ba8992bba2301b` and morse-decoder at
  `0ec391f457eefdf74e62b65fd25cf1a517a4bb51`.
- `cargo test --locked`: 9 app tests passed. Both extracted crates also passed
  their Rust tests with all features on stable Rust (4 radio and 3 decoder).
- Both crates passed wasm32 checks with the optional `web` feature enabled;
  the app passed `cargo check --target wasm32-unknown-unknown` from Git checkouts.
- `npm test`: 15 tests passed, including the dependencies' audio and serial
  lifecycle suites resolved through Cargo metadata from their pinned Git sources.
- `npm run build`: production WASM built and model/runtime hashes verified using
  the asset exporter from the published decoder crate, with no sibling paths.
- The isolated browser at `http://127.0.0.1:8082` loaded the compiled application,
  mounted the decoder to Model ready, and closed it with no console errors.
- The existing real-model browser check processed 75 seconds of generated Morse
  through the extracted worker: PASS, 98 transcript characters, repeated K1ABC
  recognition and 2 audio cycles. No microphone or physical radio was opened.
- Both repositories' tag CI passed on Ubuntu and Windows, including native Rust
  tests, wasm32 web bindings and JavaScript tests. Decoder asset export passed.
- Rust spectrogram output matches a fixture from the original DeepCW JS core.
  Native decoding exposes preprocessing/CTC and an inference callback; native
  consumers supply an ONNX runtime. Continuous posterior stitching remains in
  the browser decoder. Native serial transport compiles but needs device testing.

# Verification Â· 2026-12-16

- `cargo test`: 7 passing tests (domain behavior and original CI-V parser vectors).
- `cargo check --target wasm32-unknown-unknown`: passed.
- `npm test`: 6 passing tests (streaming resampler continuity, CW audio lifecycle
  and serial lifecycle).
- Audio regression checks preserve the original startup failure, close each
  context once, tolerate already closed contexts, and allow stop/restart.
- RTS is deasserted before serial streams are acquired and again on disconnect.
  A simulated RTS failure prevents CI-V access and closes the port. Physical
  RTS timing has not been verified with the radio.
- `npm run build`: verified model/runtime SHA-256 assets and built optimized WASM.
- npm audit: no known vulnerabilities in installed dependencies at build time.

Chrome browser verification at `http://localhost:8080`:

- Live POTA feed loaded 63 actual spots; OpenLayers drew the OSM map and activators.
- Band = 20m and mode = CW narrowed the list and map to 12 matching spots.
- Selecting an activator filled callsign, park, MHz, mode, reports and UTC time.
- Logging without an operator callsign showed validation instead of saving.
- DeepCW loaded successfully with no browser errors; closing released its worker.
- The requested decoder has no spectrum display.

An isolated QA origin, `http://127.0.0.1:8082`, kept test contacts separate from
the main application's log. A test contact saved, appeared in Logbook after
reload, exported ADIF, displayed WORKED and disappeared under Hide worked.

`tests/browser-cw.html` exercised the actual model and ONNX worker with generated
20 WPM / 700 Hz Morse PCM at 16 kHz. The 75-second continuous test passed with
95 decoded characters and repeated correct `K1ABC` callsigns. This checked
continuous capture beyond 60 seconds, streaming conversion and absolute-position
posterior stitching. No microphone or radio was opened for this check.

To repeat the CW check after building, run `node scripts/qa-server.mjs`, open
`http://127.0.0.1:8082/__qa/cw` in Chrome, and press Run continuous decoding check.
Keep the test tab visible so browser background timer throttling does not slow
its generated audio stream.

Chrome sound-device startup, Stop and Start again were subsequently verified
using the default Line (ZOOM L-8 Audio) input. Both starts reached Listening and
stopped cleanly without browser errors. The audio destination property call was
corrected, duplicate context cleanup was removed, and the JS bridge now has a
content-derived filename so reloads fetch updated audio code.

Band/mode persistence was verified by selecting 20m/CW, reloading, and observing
both filters restored. Existing callsign and baud settings were retained. The
original All bands/All modes view was restored after this check.

Physical IC-718 tuning, noisy over-the-air sensitivity
and automatic QRZ/POTA uploads have not been verified. Uploads are not implemented;
ADIF transfer is manual.


## Activator mode (2026-12-17)

`cargo test` passed 13 tests, including legacy log deserialization, activator
ADIF park/power/grid fields, reverse radio mode normalization and manual input
validation. `cargo check --target wasm32-unknown-unknown`, `npm test` (15 tests),
and `npm run build` passed.

On the isolated QA origin in Chrome, switching to Activator exposed manual
caller, activation park/grid and frequency/mode controls. W1AW resolved through
HamDB to its name, QTH and FN31PR home grid; the map displayed a path and distance
from the activation grid. Enter moved focus to RST sent, and Tab moved to RST
received. Saving at 14.0625 MHz with 25 W added an Activator row with power and
caller grid. A second contact at 7.0625 MHz saved on the new band. Saving the
same caller/band/mode/park again was blocked and retained the callsign. Successful
saving cleared the caller and returned focus to it. Reload retained both new
contacts, operating role, activation park/grid and power, alongside an older
hunter contact. The green logged-contact marker remained after the caller
cleared. Switching back to Hunter and selecting a live spot populated the
original selection card, reports and park notes. No browser errors remained.
No physical radio was connected for this verification; save-time CI-V readback
and read-failure behavior still require a hardware check.
