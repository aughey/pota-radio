# Sources and licenses

Field Station is GPL-3.0-or-later. The complete license is in `LICENSE`.

## Extracted components

Radio protocol and serial transports now come from
[aughey/radio-comms](https://github.com/aughey/radio-comms).
CW computation, browser capture, worker, model and ONNX runtime now come from
[aughey/morse-decoder](https://github.com/aughey/morse-decoder).
`Cargo.toml` and `Cargo.lock` identify the exact source revisions.

The experimental `web/cw-audio.js` capture controller is adapted from
`morse-decoder` revision `0ec391f457eefdf74e62b65fd25cf1a517a4bb51`,
under GPL-3.0-or-later. It adds the app's playback branch to the shared input;
the worker, worklet, inference engine and models remain pinned crate assets.

Both crates retain GPL-3.0-or-later licensing and upstream provenance in their
THIRD_PARTY.md files. The decoder retains the MIT DeepCW model/core license,
ONNX Runtime license and third-party notices alongside the assets. The app's
build exports those notices with the verified model/runtime assets.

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
