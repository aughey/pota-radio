# Sources and licenses

Field Station is GPL-3.0-or-later. The complete license is in `LICENSE`.

## Icom CI-V

`src/rig.rs` and `web/serial-runtime.js` were copied from the user's `wsjt-rusty`
checkout, revision `8d84031b22c8d3dd0edf8ecfbca265591ee308fe`. GPL-3.0-or-later.
The optional native transport module declaration was removed; the pure Rust
commands and parser are retained. The serial transport defaults to deasserting
RTS on connection, using the existing same-port receive/cleanup behavior. See the
source project's `docs/rig.md` for Icom manual references and WSJT-X provenance.
This app uses receive frequency/mode control only.

## DeepCW

`vendor/cw-engine/deepcw-core.js`, model, metadata, runtime and manifest were
obtained from `aughey/morse-copy`, revision
`906653f0a486266598f7740927da9d0f0b0af9f6`, directory `dist/`.

The core, model and metadata originate from e04/deepcw-engine revision
`79104fbe1ea0abd09eb27c6ebf9c6bab364d0d7f`, MIT.
`vendor/cw-engine/vendor/LICENSE-DEEPCW.txt` retains the license.
The core is unchanged. `morse-copy`'s worker and AudioWorklet integration were
used as an architectural reference; this app supplies its own bounded continuous
capture worker, audio lifecycle and Leptos controls.

ONNX Runtime Web 1.22.0 is vendored under `vendor/cw-engine/vendor/ort` with its
license and third-party notices. Model, metadata and runtime SHA-256 hashes are
verified against `models/deepcw-manifest.json` on every web build. The assets
retain their original bytes, including LF endings required for integrity checks.

References:
- https://github.com/aughey/morse-copy
- https://github.com/e04/deepcw-engine
- https://github.com/e04/web-deep-cw-decoder

## Mapping and data

OpenLayers is BSD-2-Clause (installed through npm).
OpenStreetMap data is © OpenStreetMap contributors, ODbL, with attribution
provided by OpenLayers' OSM source. Standard tiles use browser HTTP caching;
no prefetch or offline tile download is implemented.
Live activation spots are fetched from POTA's public `api.pota.app` feed.
Operator lookup uses HamDB (`https://hamdb.org/api`) and, for U.S. records,
Callook's FCC-derived data (`https://callook.info/api_reference.php`). The contact
pane attributes the provider and labels home-call information separately from
park coordinates. Neither provider requires an account/API key for these lookups.
This app is independent of POTA, QRZ, OpenStreetMap and Icom.
