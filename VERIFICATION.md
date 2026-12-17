# Verification · 2026-12-16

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
