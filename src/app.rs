use crate::browser as b;
use leptos::prelude::*;
use pota_radio::domain::{self, Contact, Spot};
use pota_radio::rig::{Command, Mode};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, closure::Closure};
use wasm_bindgen_futures::spawn_local;

const LOG_KEY: &str = "field-station.contacts.v1";
const SETTINGS_KEY: &str = "field-station.settings.v1";

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    call: String,
    baud: u32,
    address: String,
    auto_tune: bool,
    band: String,
    mode: String,
    region: String,
    audio_input: String,
    home_grid: String,
    activator: bool,
    activation_park: String,
    activation_grid: String,
    power: String,
}
#[derive(Clone, Debug, Deserialize)]
struct AudioDevice {
    id: String,
    label: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct OperatorInfo {
    status: String,
    callsign: String,
    name: String,
    qth: String,
    license_class: String,
    license_status: String,
    home_grid: String,
    source: String,
    source_url: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            call: String::new(),
            baud: 19200,
            address: "5E".into(),
            auto_tune: true,
            band: "All bands".into(),
            mode: "All modes".into(),
            region: "world".into(),
            audio_input: String::new(),
            home_grid: String::new(),
            activator: false,
            activation_park: String::new(),
            activation_grid: String::new(),
            power: String::new(),
        }
    }
}
fn address(text: &str) -> Result<u8, String> {
    u8::from_str_radix(text.trim().trim_start_matches("0x"), 16)
        .ok()
        .filter(|v| (1..=0x7f).contains(v))
        .ok_or_else(|| "CI-V address must be 01–7F hex".into())
}
fn mhz(hz: u64) -> String {
    format!("{:.4}", hz as f64 / 1e6)
}
fn spot_age(spot: &Spot, now: f64) -> String {
    let utc = if spot.spot_time.ends_with('Z') {
        spot.spot_time.clone()
    } else {
        format!("{}Z", spot.spot_time)
    };
    domain::elapsed_age(now - js_sys::Date::parse(&utc))
}

#[derive(Clone, Copy)]
struct Radio {
    connected: RwSignal<bool>,
    busy: RwSignal<bool>,
    message: RwSignal<String>,
    dial: RwSignal<Option<(u64, Mode)>>,
    settings: RwSignal<Settings>,
}
impl Radio {
    fn connect(self) {
        if self.busy.get_untracked() {
            return;
        }
        spawn_local(async move {
            let _ = self.connect_ready().await;
        });
    }
    async fn connect_ready(self) -> Result<(), String> {
        if self.connected.get_untracked() && b::serial_open() {
            return Ok(());
        }
        if self.busy.get_untracked() {
            return Err("Radio is busy".into());
        }
        let settings = self.settings.get_untracked();
        let Ok(addr) = address(&settings.address) else {
            self.message.set("CI-V address must be 01–7F hex".into());
            return Err("CI-V address must be 01–7F hex".into());
        };
        self.busy.set(true);
        self.message
            .set("Opening the saved radio port, or choose an interface…".into());
        let result = async {
            b::connect_serial(settings.baud).await.map_err(b::error)?;
            b::read_radio(addr).await
        }
        .await;
        let outcome = result.as_ref().map(|_| ()).map_err(Clone::clone);
        self.finish(result, "Connected · radio read back").await;
        let warning = b::radio_port_warning();
        if outcome.is_ok() && !warning.is_empty() {
            self.message.update(|text| {
                text.push_str(" · ");
                text.push_str(&warning);
            });
        }
        outcome
    }
    fn tune(self, spot: Spot) {
        if self.busy.get_untracked() {
            self.message
                .set("Radio is busy; select the station again when ready".into());
            return;
        }
        if !self.connected.get_untracked() {
            self.message
                .set("Connect your radio to tune this station".into());
            return;
        }
        let result = (|| {
            let time = js_sys::Date::parse(&format!(
                "{}{}",
                spot.spot_time,
                if spot.spot_time.ends_with('Z') {
                    ""
                } else {
                    "Z"
                }
            ));
            if !time.is_finite() || b::now() - time > 1_800_000.0 {
                return Err(
                    "This spot has expired. Select a current activator before tuning".into(),
                );
            }
            let hz = spot.hz().ok_or("Invalid spot frequency")?;
            let mode = domain::radio_mode(&spot.mode, hz)?;
            let addr = address(&self.settings.get_untracked().address)?;
            // Validate frequency against the actual IC-718 before issuing any command.
            pota_radio::rig::Transaction::new(addr, Command::SetFrequency(hz))
                .map_err(|e| e.to_string())?;
            Ok::<_, String>((hz, mode, addr))
        })();
        let (hz, mode, addr) = match result {
            Ok(v) => v,
            Err(e) => {
                self.message.set(e);
                return;
            }
        };
        self.busy.set(true);
        self.message.set(format!("Tuning {}…", spot.activator));
        spawn_local(async move {
            let result = async {
                b::transaction(addr, Command::SetMode(mode)).await?;
                b::transaction(addr, Command::SetFrequency(hz)).await?;
                let actual = b::read_radio(addr).await?;
                if actual != (hz, mode) {
                    return Err(format!(
                        "Readback differs: {} MHz {}. Check the radio",
                        mhz(actual.0),
                        actual.1
                    ));
                }
                Ok(actual)
            }
            .await;
            self.finish(result, &format!("Tuned to {} · verified", spot.activator))
                .await;
        });
    }
    async fn finish(self, result: Result<(u64, Mode), String>, success: &str) {
        match result {
            Ok(value) => {
                self.dial.set(Some(value));
                self.connected.set(true);
                self.message.set(success.into());
            }
            Err(error) => {
                let _ = b::disconnect_serial().await;
                self.connected.set(false);
                self.dial.set(None);
                self.message.set(format!("Radio: {error}"));
            }
        }
        self.busy.set(false);
    }
}

#[component]
fn FloatingPane(
    id: &'static str,
    title: &'static str,
    children: Children,
    #[prop(optional)] summary: Option<Signal<String>>,
) -> impl IntoView {
    view! {
        <section class="floating-pane" id=id aria-label=title>
            <header class="pane-header">
                <button class="pane-drag" aria-label=format!("Move {title}") title="Drag to move · arrow keys to reposition"><span class="drag-grip">"⠿"</span>{title}<span>{move || summary.map(|value| value.get())}</span></button>
                <button class="pane-toggle" aria-controls=format!("{id}-body") aria-expanded="true" aria-label=format!("Collapse {title}")>"−"</button>
            </header>
            <div class="pane-body" id=format!("{id}-body")>{children()}</div>
        </section>
    }
}

#[component]
pub fn App() -> impl IntoView {
    let notice = RwSignal::new(String::new());
    let restored = match b::load(SETTINGS_KEY) {
        Ok(Some(text)) => serde_json::from_str::<Settings>(&text).unwrap_or_default(),
        Ok(None) => Settings::default(),
        Err(e) => {
            notice.set(e);
            Settings::default()
        }
    };
    let mut restored = restored;
    if address(&restored.address).is_err() {
        restored.address = "5E".into();
    }
    if !pota_radio::rig::BAUD_RATES.contains(&restored.baud) {
        restored.baud = 19200;
    }
    if restored.band != "All bands"
        && restored.band != "EFHW"
        && !domain::BANDS
            .iter()
            .any(|(name, _, _)| *name == restored.band)
    {
        restored.band = "All bands".into();
    }
    if !["All modes", "CW", "SSB", "FT8", "FT4", "RTTY", "AM", "FM"]
        .contains(&restored.mode.as_str())
    {
        restored.mode = "All modes".into();
    }
    if !domain::REGIONS
        .iter()
        .any(|(value, _)| *value == restored.region)
    {
        restored.region = "world".into();
    }
    let settings = RwSignal::new(restored);
    let (initial_log, log_ok) = match b::load(LOG_KEY) {
        Ok(Some(text)) => match serde_json::from_str::<Vec<Contact>>(&text) {
            Ok(log) => (log, true),
            Err(_) => {
                notice.set("Saved log could not be read. Existing data has been preserved; logging is disabled until repaired.".into());
                (Vec::new(), false)
            }
        },
        Ok(None) => (Vec::new(), true),
        Err(e) => {
            notice.set(e);
            (Vec::new(), false)
        }
    };
    let log_readable = RwSignal::new(log_ok);
    let contacts = RwSignal::new(initial_log);
    let spots = RwSignal::new(Vec::<Spot>::new());
    let selected = RwSignal::new(None::<Spot>);
    let station_path = RwSignal::new(String::new());
    let operator = RwSignal::new(None::<OperatorInfo>);
    let lookup_status = RwSignal::new(String::new());
    let lookup_generation = RwSignal::new(0u64);
    let band = RwSignal::new(settings.get_untracked().band);
    let mode = RwSignal::new(settings.get_untracked().mode);
    let region = RwSignal::new(settings.get_untracked().region);
    let search = RwSignal::new(String::new());
    let hide_worked = RwSignal::new(false);
    let fetching = RwSignal::new(false);
    let feed_error = RwSignal::new(String::new());
    let last_refresh = RwSignal::new(None::<f64>);
    let clock = RwSignal::new(b::now());
    let ready = RwSignal::new(false);
    let decoder_loaded = RwSignal::new(false);
    let decoder_loading = RwSignal::new(false);
    let audio_devices = RwSignal::new(Vec::<AudioDevice>::new());
    let audio_device = RwSignal::new(settings.get_untracked().audio_input);
    let station_starting = RwSignal::new(false);
    let audio_active = RwSignal::new(false);
    let audio_busy = RwSignal::new(false);
    let decoder_status = RwSignal::new("Open the decoder to load the local model".to_string());
    let decoded = RwSignal::new(String::new());
    let pending = RwSignal::new(String::new());
    let sent = RwSignal::new("599".to_string());
    let received = RwSignal::new("599".to_string());
    let activating = Memo::new(move |_| settings.get().activator);
    let caller_grid = RwSignal::new(String::new());
    let caller = RwSignal::new(String::new());
    // Preserve save confirmation while the activator form is ready for its next caller.
    let last_logged_caller = RwSignal::new(String::new());
    let previously_contacted = Memo::new(move |_| {
        clock.get();
        let day = b::utc()[..10].to_string();
        let call = if activating.get() {
            let entered = caller.get();
            if entered.is_empty() {
                last_logged_caller.get()
            } else {
                entered
            }
        } else {
            selected
                .get()
                .map(|spot| spot.activator)
                .unwrap_or_default()
        };
        (!call.is_empty()
            && contacts.with(|log| {
                log.iter().any(|contact| {
                    contact.call.eq_ignore_ascii_case(&call) && contact.utc.starts_with(&day)
                })
            }))
        .then_some(call)
    });
    let manual_frequency = RwSignal::new(String::new());
    let manual_mode = RwSignal::new("CW".to_string());
    let saving = RwSignal::new(false);
    let sent_input = NodeRef::<leptos::html::Input>::new();
    let caller_input = NodeRef::<leptos::html::Input>::new();
    let notes = RwSignal::new(String::new());
    let radio = Radio {
        connected: RwSignal::new(false),
        busy: RwSignal::new(false),
        message: RwSignal::new("Connect a CI-V interface to enable click-to-tune".into()),
        dial: RwSignal::new(None),
        settings,
    };

    Effect::new(move |_| {
        if let Err(e) = b::save(
            SETTINGS_KEY,
            &serde_json::to_string(&settings.get()).unwrap(),
        ) {
            notice.set(format!("Settings were not saved: {e}"));
        }
    });

    Effect::new(move |_| {
        if ready.get() {
            clock.get();
            b::show_contact_map(
                &serde_json::to_string(&contacts.get()).unwrap(),
                activating.get(),
            );
        }
    });
    let today = move || {
        clock.get();
        b::utc()[..10].to_string()
    };
    let daily_contacts = Memo::new(move |_| {
        let day = today();
        contacts.with(|log| {
            log.iter()
                .filter(|contact| contact.utc.starts_with(&day))
                .count()
        })
    });
    let daily_contact_summary =
        Signal::derive(move || format!("{} today (UTC)", daily_contacts.get()));
    Effect::new(move |_| {
        let call = if activating.get() {
            let call = caller.get().trim().to_uppercase();
            domain::valid_callsign(&call).then_some(call)
        } else {
            selected.get().map(|spot| spot.activator)
        };
        let generation = lookup_generation.get_untracked().wrapping_add(1);
        lookup_generation.set(generation);
        operator.set(None);
        caller_grid.set(String::new());
        let Some(call) = call else {
            lookup_status.set(String::new());
            return;
        };
        lookup_status.set("Looking up operator…".into());
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(350).await;
            if lookup_generation.get_untracked() != generation {
                return;
            }
            let result = b::lookup_callsign(&call)
                .await
                .map_err(b::error)
                .and_then(|value| {
                    serde_json::from_str::<OperatorInfo>(&value.as_string().unwrap_or_default())
                        .map_err(|e| e.to_string())
                });
            if lookup_generation.get_untracked() != generation {
                return;
            }
            match result {
                Ok(info) if info.status == "found" => {
                    if activating.get_untracked() && caller_grid.get_untracked().is_empty() {
                        caller_grid.set(info.home_grid.to_uppercase());
                    }
                    operator.set(Some(info));
                    lookup_status.set(String::new());
                }
                Ok(_) => {
                    lookup_status.set("No free callbook record found for this callsign".into())
                }
                Err(error) => lookup_status.set(error),
            }
        });
    });
    let filtered_stations = Memo::new(move |_| {
        let band = band.get();
        let mode = mode.get();
        let region = region.get();
        let search = search.get();
        let now = clock.get();
        spots
            .get()
            .into_iter()
            .filter(|s| {
                let time = js_sys::Date::parse(&format!(
                    "{}{}",
                    s.spot_time,
                    if s.spot_time.ends_with('Z') { "" } else { "Z" }
                ));
                now - time <= 1_800_000.0
                    && s.matches(&band, &mode, &search)
                    && s.matches_region(&region)
            })
            .collect::<Vec<_>>()
    });
    let visible = Memo::new(move |_| {
        let hide = hide_worked.get();
        let log = contacts.get();
        let day = today();
        filtered_stations
            .get()
            .into_iter()
            .filter(|spot| !hide || !domain::worked(&log, spot, &day))
            .collect::<Vec<_>>()
    });

    let select = move |spot: Spot| {
        if radio.busy.get_untracked()
            || saving.get_untracked()
            || settings.get_untracked().activator
        {
            return;
        }
        if selected.get_untracked().is_none_or(|current| {
            current.activator != spot.activator
                || current.reference != spot.reference
                || current.hz() != spot.hz()
                || current.mode != spot.mode
        }) {
            b::clear_decoder();
            decoded.set(String::new());
            pending.set(String::new());
        }
        let rst = if spot.mode == "CW" || spot.mode == "RTTY" {
            "599"
        } else if ["FT8", "FT4"].contains(&spot.mode.as_str()) {
            "-10"
        } else {
            "59"
        };
        sent.set(rst.into());
        received.set(rst.into());
        notes.set(String::new());
        selected.set(Some(spot.clone()));
        if settings.get_untracked().auto_tune && radio.connected.get_untracked() {
            radio.tune(spot);
        }
    };
    let station_keys = window_event_listener(leptos::ev::keydown, move |event| {
        if settings.get_untracked().activator || saving.get_untracked() {
            return;
        }
        let next = match event.key().as_str() {
            "PageDown" => true,
            "PageUp" => false,
            _ => return,
        };
        if event.ctrl_key() || event.alt_key() || event.meta_key() || event.shift_key() {
            return;
        }
        event.prevent_default();
        if event.repeat() || radio.busy.get_untracked() {
            return;
        }
        // Keep worked rows as position anchors even when Hide worked is on.
        let stations = filtered_stations.get_untracked();
        let current = selected.get_untracked();
        let day = &b::utc()[..10];
        let log = contacts.get_untracked();
        if let Some(index) = domain::next_unworked(&stations, current.as_ref(), &log, day, next) {
            select(stations[index].clone());
            b::reveal_selected_station();
        }
    });
    on_cleanup(move || station_keys.remove());
    let refresh = move || {
        if fetching.get_untracked() {
            return;
        }
        fetching.set(true);
        spawn_local(async move {
            let result = b::fetch_spots().await.map_err(b::error).and_then(|v| {
                serde_json::from_str::<Vec<Spot>>(&v.as_string().unwrap_or_default())
                    .map_err(|e| e.to_string())
            });
            match result {
                Ok(mut data) => {
                    domain::sort_spots_by_frequency(&mut data);
                    // Refresh the report without selecting again: preserve the form and dial.
                    if let Some(current) = selected.get_untracked()
                        && let Some(latest) = domain::latest_station_report(&data, &current)
                        && *latest != current
                    {
                        selected.set(Some(latest.clone()));
                    }
                    spots.set(data);
                    last_refresh.set(Some(b::now()));
                    feed_error.set(String::new());
                }
                Err(e) => {
                    feed_error.set(format!(
                        "Live spots unavailable: {e}. Retrying every 60 seconds."
                    ));
                }
            }
            fetching.set(false);
        });
    };

    Effect::new(move |_| {
        if !ready.get() {
            return;
        }
        let day = today();
        let log = contacts.get();
        let markers = visible
            .get()
            .iter()
            .map(|s| {
                let mut value = serde_json::to_value(s).unwrap();
                value["worked"] = domain::worked(&log, s, &day).into();
                value["age"] = spot_age(s, clock.get()).into();
                value
            })
            .collect::<Vec<_>>();
        b::update_map(
            &serde_json::to_string(&if settings.get().activator {
                Vec::new()
            } else {
                markers
            })
            .unwrap(),
            &selected
                .get()
                .map(|s| s.spot_id.to_string())
                .unwrap_or_default(),
        );
    });
    Effect::new(move |_| {
        if ready.get_untracked() {
            return;
        }
        let callback = Closure::<dyn Fn(String)>::new(move |id: String| {
            if let Some(spot) = visible
                .get_untracked()
                .into_iter()
                .find(|s| s.spot_id.to_string() == id)
            {
                select(spot);
            }
        });
        b::init_map(callback.as_ref().unchecked_ref());
        callback.forget();
        let decoder_callback = Closure::<dyn Fn(String)>::new(move |text: String| {
            let Ok(event) = serde_json::from_str::<serde_json::Value>(&text) else {
                return;
            };
            match event["type"].as_str().unwrap_or_default() {
                "devices" => {
                    if let Ok(devices) = serde_json::from_value(event["devices"].clone()) {
                        audio_devices.set(devices);
                    }
                }
                "text" => {
                    decoded.set(event["text"].as_str().unwrap_or_default().into());
                    pending.set(event["pending"].as_str().unwrap_or_default().into());
                }
                "listening" => {
                    audio_active.set(true);
                    decoder_status.set(event["message"].as_str().unwrap_or_default().into());
                }
                "error" | "stopped" => {
                    audio_active.set(false);
                    audio_busy.set(false);
                    decoder_status.set(event["message"].as_str().unwrap_or_default().into());
                }
                _ => decoder_status.set(event["message"].as_str().unwrap_or_default().into()),
            }
        });
        b::init_decoder(decoder_callback.as_ref().unchecked_ref());
        decoder_callback.forget();
        ready.set(true);
        refresh();
        spawn_local(async move {
            let mut ticks = 0;
            loop {
                gloo_timers::future::TimeoutFuture::new(1000).await;
                clock.set(b::now());
                ticks += 1;
                if radio.connected.get_untracked() && !b::serial_open() {
                    radio.connected.set(false);
                    radio.dial.set(None);
                    radio
                        .message
                        .set("Radio disconnected; reconnect to tune".into());
                }
                if ticks % 60 == 0 {
                    refresh();
                }
            }
        });
    });

    Effect::new(move |_| {
        if ready.get() {
            station_path.set(b::show_station_path(
                &if settings.get().activator {
                    settings.get().activation_grid
                } else {
                    settings.get().home_grid
                },
                &if settings.get().activator && caller.get().is_empty() {
                    "null".to_string()
                } else if settings.get().activator {
                    serde_json::json!({"activator": caller.get(), "grid6": caller_grid.get()})
                        .to_string()
                } else {
                    serde_json::to_string(&selected.get()).unwrap()
                },
            ));
        }
    });

    Effect::new(move |_| {
        if !ready.get() {
            return;
        }
        let card = selected
            .get()
            .filter(|_| !settings.get().activator)
            .map(|selected| {
                let latest = spots
                    .get()
                    .into_iter()
                    .filter(|spot| {
                        spot.activator == selected.activator
                            && spot.reference == selected.reference
                            && spot.hz() == selected.hz()
                            && spot.mode == selected.mode
                    })
                    .max_by(|a, b| a.spot_time.cmp(&b.spot_time));
                let spot = latest.as_ref().unwrap_or(&selected);
                let mut value = serde_json::to_value(spot).unwrap();
                value["age"] = spot_age(spot, clock.get()).into();
                value["operatorName"] = operator
                    .get()
                    .map(|info| info.name)
                    .unwrap_or_default()
                    .into();
                value["lookupStatus"] = lookup_status.get().into();
                value
            });
        b::show_selected_station_card(&serde_json::to_string(&card).unwrap());
    });

    Effect::new(move |_| {
        if decoder_loaded.get() {
            b::mount_audio_monitor();
        }
    });

    Effect::new(move |_| {
        decoded.track();
        pending.track();
        if decoder_loaded.get() {
            b::scroll_cw_transcript();
        }
    });

    let log_contact = move |_| {
        if !log_readable.get_untracked() || saving.get_untracked() || radio.busy.get_untracked() {
            return;
        }
        let prefs = settings.get_untracked();
        let activating = prefs.activator;
        let incoming = caller.get_untracked().trim().to_uppercase();
        let spot = selected.get_untracked();
        let (contact_call, park, park_name) = if activating {
            if !domain::valid_callsign(&incoming) {
                notice.set("Enter a valid caller callsign".into());
                return;
            }
            let park = prefs.activation_park.trim().to_uppercase();
            if !domain::valid_park(&park) {
                notice.set("Enter your activation park reference (for example US-1234)".into());
                return;
            }
            (incoming, park.clone(), park)
        } else if let Some(ref spot) = spot {
            (
                spot.activator.clone(),
                spot.reference.clone(),
                spot.park().to_string(),
            )
        } else {
            return;
        };
        if prefs.call.trim().is_empty() {
            notice.set("Enter your callsign in Radio & station before logging".into());
            return;
        }
        let power = if prefs.power.trim().is_empty() {
            None
        } else {
            match prefs.power.trim().parse::<f64>() {
                Ok(w) if w.is_finite() && w > 0.0 => Some(w),
                _ => {
                    notice.set("Enter a positive transmit power in watts".into());
                    return;
                }
            }
        };
        let sent_value = sent.get_untracked().trim().to_string();
        let received_value = received.get_untracked().trim().to_string();
        if sent_value.is_empty() || received_value.is_empty() {
            notice.set("Enter both signal reports".into());
            return;
        }
        let timestamp = b::utc();
        let additional = notes.get_untracked();
        let grid = if activating {
            caller_grid.get_untracked()
        } else {
            operator
                .get_untracked()
                .map(|info| info.home_grid)
                .unwrap_or_default()
        };
        if activating
            && ((!grid.is_empty() && !domain::valid_grid(&grid))
                || (!prefs.activation_grid.is_empty()
                    && !domain::valid_grid(&prefs.activation_grid)))
        {
            notice.set(
                "Use a valid 4, 6 or 8 character caller / activation grid, or leave it blank"
                    .into(),
            );
            return;
        }
        let selected_mode = manual_mode.get_untracked();
        let manual_hz = manual_frequency
            .get_untracked()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.0 && *v <= 1000.0)
            .map(|v| (v * 1e6).round() as u64);
        let fallback = if activating {
            manual_hz.map(|hz| (hz, selected_mode.clone()))
        } else {
            spot.as_ref()
                .and_then(|s| s.hz().map(|hz| (hz, s.mode.clone())))
        };
        if !radio.connected.get_untracked() && fallback.is_none() {
            notice.set("Enter a valid frequency in MHz".into());
            return;
        }
        saving.set(true);
        spawn_local(async move {
            let mut saved = false;
            let actual = if radio.connected.get_untracked() {
                radio.busy.set(true);
                let result = match address(&prefs.address) {
                    Ok(addr) => b::read_radio(addr).await,
                    Err(e) => Err(e),
                };
                radio
                    .finish(result.clone(), "Radio read for contact log")
                    .await;
                match result {
                    Ok((hz, mode)) => {
                        let requested = if activating {
                            selected_mode.as_str()
                        } else {
                            spot.as_ref().map(|s| s.mode.as_str()).unwrap_or("")
                        };
                        let mode = domain::logged_mode(mode, requested);
                        Some((hz, mode))
                    }
                    Err(e) => {
                        notice.set(format!("Contact was NOT saved: radio read failed: {e}"));
                        None
                    }
                }
            } else {
                fallback
            };
            if let Some((hz, mode)) = actual {
                let contact = Contact {
                    id: js_sys::Math::random().to_string(),
                    call: contact_call.clone(),
                    park: park.clone(),
                    park_name,
                    hz,
                    mode,
                    utc: timestamp,
                    rst_sent: sent_value,
                    rst_received: received_value,
                    station_call: prefs.call.trim().to_uppercase(),
                    notes: format!("POTA {park} {}", additional.trim())
                        .trim()
                        .to_string(),
                    activator: activating,
                    power_watts: power,
                    grid,
                    map_location: spot.as_ref().filter(|_| !activating).and_then(|s| {
                        s.longitude
                            .zip(s.latitude)
                            .filter(|(lon, lat)| {
                                lon.is_finite()
                                    && lat.is_finite()
                                    && lon.abs() <= 180.0
                                    && lat.abs() <= 90.0
                            })
                            .map(|(lon, lat)| [lon, lat])
                    }),
                    park_grid: spot
                        .as_ref()
                        .filter(|_| !activating)
                        .and_then(|s| s.grid6.as_ref().or(s.grid4.as_ref()))
                        .cloned()
                        .unwrap_or_default(),
                    my_grid: if activating {
                        prefs.activation_grid
                    } else {
                        prefs.home_grid
                    },
                };
                let mut next = contacts.get_untracked();
                if next.iter().any(|c| {
                    c.activator == contact.activator
                        && c.call.eq_ignore_ascii_case(&contact.call)
                        && c.park == contact.park
                        && domain::band(c.hz) == domain::band(contact.hz)
                        && c.mode == contact.mode
                        && c.utc.get(..10) == contact.utc.get(..10)
                }) {
                    notice.set(
                        "Already logged this station, park, band and mode on this UTC day".into(),
                    );
                } else {
                    next.insert(0, contact);
                    match b::save(LOG_KEY, &serde_json::to_string(&next).unwrap()) {
                        Ok(()) => {
                            contacts.set(next);
                            notice.set(format!("Saved {contact_call} / {park} to your local log"));
                            saved = true;
                            if activating {
                                last_logged_caller.set(contact_call.clone());
                                caller.set(String::new());
                                notes.set(String::new());
                            }
                        }
                        Err(e) => notice.set(format!(
                            "Contact was NOT saved: {e}. Export a backup and check browser storage."
                        )),
                    }
                }
            }
            saving.set(false);
            if saved && activating {
                gloo_timers::future::TimeoutFuture::new(0).await;
                if let Some(input) = caller_input.get() {
                    let _ = input.focus();
                }
            }
        });
    };

    let start_station = move |_| {
        if station_starting.get_untracked()
            || radio.busy.get_untracked()
            || audio_busy.get_untracked()
            || decoder_loading.get_untracked()
        {
            return;
        }
        station_starting.set(true);
        let had_radio = radio.connected.get_untracked();
        let had_audio = audio_active.get_untracked();
        spawn_local(async move {
            let result = async {
                // Request serial permission before model loading can consume the
                // button's transient activation. Restore settings never opens devices.
                radio.connect_ready().await?;
                if !decoder_loaded.get_untracked() {
                    decoder_loading.set(true);
                    decoder_status.set("Loading CW model…".into());
                    let loaded = b::mount_decoder().await.map_err(b::error);
                    decoder_loading.set(false);
                    loaded?;
                    decoder_loaded.set(true);
                }
                if !audio_active.get_untracked() {
                    audio_busy.set(true);
                    decoded.set(String::new());
                    pending.set(String::new());
                    b::start_audio(&audio_device.get_untracked())
                        .await
                        .map_err(b::error)?;
                    if !audio_active.get_untracked() {
                        return Err(
                            "Audio startup was cancelled; press Start radio + CW to retry".into(),
                        );
                    }
                }
                Ok::<(), String>(())
            }
            .await;
            if let Err(error) = result {
                if !had_audio {
                    let _ = b::stop_audio().await;
                }
                if !decoder_loaded.get_untracked() {
                    b::stop_decoder();
                }
                if !had_radio && radio.connected.get_untracked() {
                    let _ = b::disconnect_serial().await;
                    radio.connected.set(false);
                    radio.dial.set(None);
                    radio
                        .message
                        .set("Radio disconnected because combined startup did not complete".into());
                }
                decoder_status.set(format!("Station startup: {error}"));
                notice.set(format!("Station startup: {error}"));
            }
            audio_busy.set(false);
            decoder_loading.set(false);
            station_starting.set(false);
        });
    };

    view! {
        <div class="app-shell">
            <header class="topbar">
                <a class="brand" href="./" aria-label="Field Station home"><span class="brand-mark">"⌁"</span><span>"FIELD STATION"<small>{move || if settings.get().activator { "PARKS ON THE AIR · ACTIVATOR’S DESK" } else { "PARKS ON THE AIR · HUNTER’S DESK" }}</small></span></a>
                <nav aria-label="Workspace panes">
                    <button data-pane-target="cw-pane">"CW translator"</button>
                    <button data-pane-target="logging-pane">"Log contact"</button>
                    <button data-pane-target="spots-pane">"Activators"</button>
                    <button data-pane-target="log-pane">"Logbook "<span class="nav-count">{move || contacts.get().len()}</span></button>
                </nav>
                <button class="primary start-station" disabled=move || station_starting.get() || radio.busy.get() || audio_busy.get() || decoder_loading.get() || !b::serial_supported() || (radio.connected.get() && audio_active.get()) on:click=start_station>{move || if station_starting.get() { "Starting radio + CW…" } else if radio.connected.get() && audio_active.get() { "Radio + CW ready" } else { "Start radio + CW" }}</button>
                <button class="reset-layout" id="reset-layout" title="Restore the default pane positions">"↺ Reset layout"</button>
                <div class="header-status"><span class:connected=move || radio.connected.get() class="status-dot"></span><span>{move || if radio.connected.get() { "RADIO CONNECTED" } else { "RADIO OFFLINE" }}</span><time>{move || { clock.get(); format!("{} UTC", &b::utc()[11..19]) }}</time></div>
            </header>

            <main>
                <Show when=move || !notice.get().is_empty()><div class="notice" role="status"><span>{move || notice.get()}</span><button aria-label="Dismiss notification" on:click=move |_| notice.set(String::new())>"×"</button></div></Show>

                <div class="workspace">
                    <div class="map-wrap"><div id="park-map" aria-label=move || if settings.get().activator { "Map of caller home grids and logged contacts" } else { "Map of active POTA parks and contacts from the last 24 hours" }></div><div class="map-caption"><span class="live-dot"></span>{move || if settings.get().activator { "ACTIVATOR / CALLER HOME GRIDS & LOGGED CONTACTS" } else { "LIVE PARKS · YOUR NEXT CONTACT IS OUT THERE" }}</div><button class="fit-button" on:click=move |_| b::fit_map()>{move || if settings.get().activator { "Fit contacts" } else { "⌖ Fit parks" }}</button><div class="map-legend"><Show when=move || settings.get().activator><span>"● Green: contacts in last 24h / Gold: caller"</span></Show><Show when=move || !settings.get().activator><span>"Green stars: contacts in last 24h"</span><span class="cw">"● CW"</span><span class="ssb">"● SSB"</span><span class="data">"● DATA"</span></Show></div></div>
                    <div class="workspace-hint" id="layout-status" role="status">"Drag pane headers to arrange your desk · layout saved automatically"</div>
                    <FloatingPane id="cw-pane" title="CW translator">
                    <section class="decoder-panel"><div class="decoder-heading"><div><p class="eyebrow">"READ BETWEEN THE DITS"</p><h2>"CW listening desk"<span>"POWERED BY DEEPCW"</span></h2></div><button class="secondary" disabled=move || decoder_loading.get() || station_starting.get() on:click=move |_| {
                        if decoder_loaded.get_untracked() { b::stop_decoder(); decoder_loaded.set(false); }
                        else { decoder_loading.set(true); spawn_local(async move { match b::mount_decoder().await { Ok(()) => decoder_loaded.set(true), Err(e) => { b::stop_decoder(); notice.set(format!("Decoder could not start: {}", b::error(e))); } } decoder_loading.set(false); }); }
                    }>{move || if decoder_loading.get() { "Loading…" } else if decoder_loaded.get() { "Close decoder & stop audio" } else { "Open CW decoder" }}</button></div><Show when=move || !decoder_loaded.get()><p class="decoder-intro">"Your radio’s audio, decoded right here. Open the decoder, select an audio input, then press Start. Audio processing stays in your browser."</p></Show>
                    <Show when=move || decoder_loaded.get()><div class="cw-controls"><label>"Audio input"<select aria-label="CW audio input" disabled=move || audio_active.get() || audio_busy.get() || station_starting.get() prop:value=move || { audio_devices.get(); audio_device.get() } on:change=move |e| { let value = event_target_value(&e); audio_device.set(value.clone()); settings.update(|s| s.audio_input = value); }><option value="">"System default input"</option><Show when=move || !audio_device.get().is_empty() && !audio_devices.get().iter().any(|d| d.id == audio_device.get())><option value=move || audio_device.get()>"Saved input · connect device or choose another"</option></Show><For each=move || audio_devices.get() key=|d| d.id.clone() children=move |device| { let id = device.id.clone(); view! { <option value=device.id selected=move || audio_device.get() == id>{device.label}</option> } }/></select></label>
                        <button class="primary" disabled=move || audio_busy.get() || station_starting.get() on:click=move |_| {
                            audio_busy.set(true);
                            spawn_local(async move {
                                let result = if audio_active.get_untracked() { b::stop_audio().await } else { decoded.set(String::new()); pending.set(String::new()); b::start_audio(&audio_device.get_untracked()).await };
                                if let Err(e) = result { decoder_status.set(format!("Audio: {}", b::error(e))); audio_active.set(false); }
                                audio_busy.set(false);
                            });
                        }>{move || if audio_busy.get() { "Working…" } else if audio_active.get() { "Stop listening" } else { "Start listening" }}</button>
                        <button class="secondary" disabled=move || decoded.get().is_empty() on:click=move |_| { let copy = format!("{}{}", decoded.get_untracked(), pending.get_untracked()); notes.update(|text| { if !text.is_empty() { text.push('\n'); } text.push_str(&copy); }); notice.set("Decoded text added to contact notes".into()); }>"Add to contact notes"</button>
                    </div><div id="audio-monitor"></div><div class="cw-transcript" role="log" aria-label="Decoded Morse text"><span>{move || decoded.get()}</span><span class="pending-copy">{move || pending.get()}</span><Show when=move || decoded.get().is_empty() && pending.get().is_empty()><span class="transcript-placeholder">"Decoded text will appear here…"</span></Show></div><p class="cw-status" role="status"><span class="status-dot" class:connected=move || audio_active.get()></span>{move || decoder_status.get()}</p><p class="cw-help">"Tune your sidetone to 400–1200 Hz. First load is about 26 MB. Listening continues in other tabs and windows. Stop releases the audio input. Closing releases the model. Pending text is provisional."</p></Show></section>

                    </FloatingPane>
                    <FloatingPane id="spots-pane" title="Live activators"><section class="hunt-panel">
                        <div class="tuning-controls"><label class="checkbox"><input type="checkbox" prop:checked=move || settings.get().auto_tune on:change=move |e| settings.update(|s| s.auto_tune = event_target_checked(&e))/ >"Auto-tune on station click"</label><span>{move || if settings.get().auto_tune { "Map and list clicks tune the connected radio." } else { "Select a station, then press Tune radio." }}</span><span title="Page Up selects the previous filtered station; Page Down selects the next">"PgUp / PgDn · Previous / next station"</span></div>
                        <div class="filters">
                            <label class="search-field"><span>"⌕"</span><input aria-label="Search activators or parks" placeholder="Callsign, park or reference…" prop:value=move || search.get() on:input=move |e| search.set(event_target_value(&e))/></label>
                            <label><span class="sr-only">"Band"</span><select aria-label="Band" prop:value=move || band.get() on:change=move |e| { let value = event_target_value(&e); band.set(value.clone()); settings.update(|s| s.band = value); }><option>"All bands"</option><option value="EFHW">"EFHW · 40 / 20 / 15 / 10m"</option>{domain::BANDS.iter().map(|(band, _, _)| view! { <option value=*band>{*band}</option> }).collect_view()}</select></label>
                            <label><span class="sr-only">"Mode"</span><select aria-label="Mode" prop:value=move || mode.get() on:change=move |e| { let value = event_target_value(&e); mode.set(value.clone()); settings.update(|s| s.mode = value); }>{["All modes", "CW", "SSB", "FT8", "FT4", "RTTY", "AM", "FM"].into_iter().map(|mode| view! { <option>{mode}</option> }).collect_view()}</select></label>
                            <label><span class="sr-only">"Region"</span><select aria-label="Region" prop:value=move || region.get() on:change=move |e| { let value = event_target_value(&e); region.set(value.clone()); settings.update(|s| s.region = value); }>{domain::REGIONS.iter().map(|(value, label)| view! { <option value=*value>{*label}</option> }).collect_view()}</select></label>
                            <button class="icon-button" title="Refresh live spots" disabled=move || fetching.get() on:click=move |_| refresh()>{move || if fetching.get() { "↻ …" } else { "↻ Refresh" }}</button>
                        </div>
                        <Show when=move || !feed_error.get().is_empty()><p class="feed-error" role="alert">{move || feed_error.get()}</p></Show>
                        <div class="spots-heading"><h2>"On the air "<span>{move || visible.get().len()}</span></h2><label class="checkbox"><input type="checkbox" prop:checked=move || hide_worked.get() on:change=move |e| hide_worked.set(event_target_checked(&e))/ >"Hide worked"</label><span class="feed-age">{move || last_refresh.get().map(|at| format!("Updated {}s ago", ((clock.get() - at) / 1000.0) as u64)).unwrap_or_else(|| "Waiting for live spots…".into())}</span></div>
                        <div class="spot-columns"><span>"ACTIVATOR / PARK"</span><span>"FREQUENCY"</span><span>"MODE"</span><span>"SPOTTED"</span></div>
                        <div class="spot-list">
                            <Show when=move || visible.get().is_empty()><div class="empty-state"><strong>{move || if fetching.get() { "Listening for live spots…" } else { "No activators match this view" }}</strong><p>"Try another region, band or mode, or refresh the POTA feed."</p></div></Show>
                            <For each=move || visible.get() key=|s| s.spot_id children=move |spot| {
                                let item = spot.clone(); let id = spot.spot_id; let check = spot.clone();
                                let age_spot = spot.clone();
                                let freq = spot.hz().map(mhz).unwrap_or_else(|| "Invalid".into());
                                let park = format!("{} · {}", spot.reference, spot.park());
                                let class = format!("mode-badge {}", spot.mode.to_lowercase());
                                view! { <button class="spot-row" class:selected=move || selected.get().is_some_and(|s| s.spot_id == id) disabled=move || radio.busy.get() || settings.get().activator || saving.get() on:click=move |_| select(item.clone())>
                                    <span class="spot-identity"><strong>{spot.activator.clone()}<Show when=move || domain::worked(&contacts.get(), &check, &today())><em>"✓ WORKED"</em></Show></strong><small title=park.clone()>{park.clone()}</small></span>
                                    <span class="frequency">{freq}<small>{spot.band()}</small></span><span><span class=class>{spot.mode.clone()}</span></span><span class="spot-time" title="Time since the latest POTA spot report">{move || spot_age(&age_spot, clock.get())}</span>
                                </button> }
                            }/>
                        </div>
                        <div class="panel-footer"><span>"Live spots from "<a href="https://pota.app" target="_blank" rel="noreferrer">"pota.app ↗"</a>" · refreshes every minute"</span><a href="https://www.openstreetmap.org/fixthemap" target="_blank" rel="noreferrer">"Report a map issue ↗"</a></div>
                    </section>

                    </FloatingPane>
                    <FloatingPane id="logging-pane" title="Log contact"><aside class="station-sidebar" class:previously-contacted=move || previously_contacted.get().is_some()>
                        <Show when=move || previously_contacted.get().is_some()>
                            <p class="contact-history" role="status">{move || previously_contacted.get().map(|call| format!("✓ Logged today (UTC) · {call}"))}</p>
                        </Show>
                        <section class="selected-panel">
                            <label>"Operating role"<select aria-label="Operating role" disabled=move || saving.get() prop:value=move || if settings.get().activator { "activator" } else { "hunter" } on:change=move |e| { settings.update(|s| s.activator = event_target_value(&e) == "activator"); last_logged_caller.set(String::new()); notes.set(String::new()); }><option value="hunter">"Hunter"</option><option value="activator">"Activator"</option></select></label>
                            <Show when=move || settings.get().activator>
                                <label>"Your activation park"<input placeholder="US-1234" maxlength="20" prop:value=move || settings.get().activation_park on:input=move |e| settings.update(|s| s.activation_park = event_target_value(&e).trim().to_uppercase())/></label>
                                <label>"Activation grid"<input placeholder="EM48ss" maxlength="8" prop:value=move || settings.get().activation_grid on:input=move |e| settings.update(|s| s.activation_grid = event_target_value(&e).trim().to_uppercase())/></label>
                                <label>"Caller callsign"<input node_ref=caller_input aria-label="Caller callsign" autocomplete="off" spellcheck="false" maxlength="20" disabled=move || saving.get() prop:value=move || caller.get() on:input=move |e| { operator.set(None); caller_grid.set(String::new()); last_logged_caller.set(String::new()); caller.set(event_target_value(&e).trim().to_uppercase()); } on:keydown=move |e| { if e.key() == "Enter" { e.prevent_default(); if let Some(input) = sent_input.get() { let _ = input.focus(); input.select(); } } }/></label>
                                <div class="operator-lookup"><p role="status">{move || lookup_status.get()}</p>{move || operator.get().map(|info| view! { <div><strong>{info.name}</strong><p>{info.qth}</p><p>{format!("Home grid: {}", info.home_grid)}</p><small>"Home-call record / "<a href=info.source_url target="_blank" rel="noreferrer">{info.source}</a></small></div> })}</div>
                                <label>"Caller grid (optional)"<input aria-label="Caller grid (optional)" placeholder="Lookup grid or enter received grid" maxlength="8" prop:value=move || caller_grid.get() on:input=move |e| caller_grid.set(event_target_value(&e).trim().to_uppercase())/></label>
                                <a href=move || format!("https://www.qrz.com/db/{}", caller.get()) target="_blank" rel="noreferrer">"QRZ profile"</a>
                                <div class="reports"><label>"Frequency (MHz)"<input aria-label="Frequency (MHz)" disabled=move || radio.connected.get() || saving.get() prop:value=move || manual_frequency.get() on:input=move |e| manual_frequency.set(event_target_value(&e))/></label><label>"QSO mode"<select aria-label="QSO mode" prop:value=move || manual_mode.get() on:change=move |e| { let value = event_target_value(&e); let rst = if value == "CW" || value == "RTTY" { "599" } else if value == "FT8" || value == "FT4" { "-10" } else { "59" }; sent.set(rst.into()); received.set(rst.into()); manual_mode.set(value); }>{["CW", "SSB", "FT8", "FT4", "RTTY", "AM", "FM", "DATA", "PSK31"].into_iter().map(|m| view! { <option>{m}</option> }).collect_view()}</select></label></div>
                                <p class="radio-readback">{move || radio.dial.get().map(|(hz, mode)| format!("Last radio read: {} MHz / {mode}", mhz(hz))).unwrap_or_default()}</p>
                                <p class="fine-print">"Enter callsign, then press Enter for RST. Tab moves to received RST. Connected radio frequency and mode are read again when saving; select digital QSO mode here. Caller locations are home grid centres."</p>
                            </Show>
                            <Show when=move || !settings.get().activator><div class="section-label"><span>"01 / ON YOUR DIAL"</span><span class="tiny-dot"></span></div>
                            {move || match selected.get() {
                                None => view! { <div class="selection-empty"><span class="selection-icon">"⌖"</span><h2>"Follow a signal."</h2><p>"Select an activator on the map or in the list to start your next contact."</p></div> }.into_any(),
                                Some(s) => {
                                    let link = format!("https://www.qrz.com/db/{}", s.activator);
                                    let ref_link = format!("https://pota.app/#/park/{}", s.reference);
                                    let comments = s.comments.clone().unwrap_or_default();
                                    let park = s.park().to_string(); let freq = s.hz().map(mhz).unwrap_or_default();
                                    let age_spot = s.clone();
                                    view! { <div class="selected-station"><div class="selected-call"><h2>{s.activator.clone()}</h2><a href=link target="_blank" rel="noreferrer">"QRZ ↗"</a></div><div class="operator-lookup"><p class="fine-print" role="status">{move || lookup_status.get()}</p>{move || operator.get().map(|info| view! { <div><strong class="operator-name">{info.name}</strong><p>{info.qth}</p><p>{[info.license_status, info.license_class].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>().join(" · ")}</p><p>{if info.home_grid.is_empty() { String::new() } else { format!("Home grid: {}", info.home_grid) }}</p><small>"Home-call record: "{info.callsign}" · "<a href=info.source_url target="_blank" rel="noreferrer">{info.source}" ↗"</a></small></div> })}</div><div class="selected-park"><span>{park}</span><a class="park-reference" href=ref_link target="_blank" rel="noreferrer">{s.reference.clone()}" ↗"</a></div><div class="selected-frequency">{freq}<span>"MHz · "{s.mode.clone()}</span></div><p class="station-age" title="Time since the latest POTA spot report, not a confirmed contact">"Last spotted "{move || {
                                        let latest = spots.get().into_iter().filter(|spot| spot.activator == age_spot.activator && spot.reference == age_spot.reference && spot.hz() == age_spot.hz() && spot.mode == age_spot.mode).max_by(|a, b| a.spot_time.cmp(&b.spot_time));
                                        spot_age(latest.as_ref().unwrap_or(&age_spot), clock.get())
                                    }}</p><p class="spot-comment">{comments}</p><Show when=move || !settings.get().auto_tune><button class="primary full" disabled=move || !radio.connected.get() || radio.busy.get() on:click=move |_| { if let Some(spot) = selected.get_untracked() { radio.tune(spot); } }>{move || if radio.busy.get() { "Tuning…" } else { "⌁ Tune radio" }}</button></Show><Show when=move || settings.get().auto_tune><p class="fine-print" role="status">{move || radio.message.get()}</p></Show></div> }.into_any()
                                }
                            }}
                            </Show>
                        </section>

                        <section class="contact-panel"><p class="path-summary" role="status">{move || station_path.get()}</p>
                            <div class="reports"><label>"RST sent"<input node_ref=sent_input maxlength="8" prop:value=move || sent.get() on:input=move |e| sent.set(event_target_value(&e))/></label><label>"RST received"<input maxlength="8" prop:value=move || received.get() on:input=move |e| received.set(event_target_value(&e))/></label></div>
                            <label class="notes-label">"Notes"<span class="note-prefix">{move || if settings.get().activator { format!("POTA {}", settings.get().activation_park) } else { selected.get().map(|spot| format!("POTA {}", spot.reference)).unwrap_or_else(|| "POTA · select a station".into()) }}</span><input aria-label="Notes" placeholder="Additional notes…" prop:value=move || notes.get() on:input=move |e| notes.set(event_target_value(&e))/></label>
                            <label>"Transmit power (W)"<input aria-label="Transmit power (W)" type="number" min="0.1" step="any" placeholder="e.g. 100" prop:value=move || settings.get().power on:input=move |e| settings.update(|s| s.power = event_target_value(&e))/></label>
                            <button class="primary full" disabled=move || (!settings.get().activator && selected.get().is_none()) || !log_readable.get() || radio.busy.get() || saving.get() on:click=log_contact>{move || if saving.get() { "Reading radio / saving..." } else { "Log contact" }}</button><p class="fine-print">"Uses submission time (UTC). Connected radio frequency and mode are read before saving; offline uses the form or selected spot. Power is entered in watts."</p>
                        </section>

                        <section class="radio-panel"><details><summary>"Radio & station"<span>"IC-718 / CI-V"</span></summary><label>"Your callsign"<input placeholder="e.g. W9ABC" maxlength="20" prop:value=move || settings.get().call on:input=move |e| settings.update(|s| s.call = event_target_value(&e).to_uppercase())/></label><label>"Home grid square"<input aria-label="Home grid square" placeholder="e.g. EM48 or EM48ss" maxlength="8" spellcheck="false" prop:value=move || settings.get().home_grid on:input=move |e| settings.update(|s| s.home_grid = event_target_value(&e).trim().to_uppercase())/></label><p class="fine-print">"4, 6 or 8 Maidenhead characters. Paths use grid centres."</p><div class="radio-settings"><label>"Baud rate"<select disabled=move || radio.connected.get() || radio.busy.get() prop:value=move || settings.get().baud.to_string() on:change=move |e| { if let Ok(value) = event_target_value(&e).parse() { settings.update(|s| s.baud = value); } }>{pota_radio::rig::BAUD_RATES.iter().map(|baud| view! { <option value=baud.to_string()>{baud.to_string()}</option> }).collect_view()}</select></label><label>"CI-V hex"<input maxlength="4" disabled=move || radio.connected.get() || radio.busy.get() prop:value=move || settings.get().address on:input=move |e| settings.update(|s| s.address = event_target_value(&e).to_uppercase())/></label></div>
                            <button class="secondary full" disabled=move || radio.busy.get() || station_starting.get() || !b::serial_supported() on:click=move |_| {
                                if radio.connected.get_untracked() {
                                    radio.busy.set(true);
                                    spawn_local(async move { let result = b::disconnect_serial().await; radio.connected.set(false); radio.dial.set(None); radio.busy.set(false); radio.message.set(result.err().map(b::error).unwrap_or_else(|| "Radio disconnected".into())); });
                                } else { radio.connect(); }
                            }>{move || if radio.busy.get() { "Working…" } else if radio.connected.get() { "Disconnect radio" } else { "Connect radio" }}</button>
                            <button class="secondary full choose-port" disabled=move || radio.connected.get() || radio.busy.get() || station_starting.get() || !b::serial_supported() on:click=move |_| { b::choose_different_radio_port(); radio.connect(); }>"Choose another radio port"</button>
                            <Show when=move || !b::serial_supported()><p class="feed-error">"Serial control requires desktop Chrome or Edge on localhost or HTTPS."</p></Show>
                            <p class="radio-readback">{move || radio.dial.get().map(|(hz, mode)| format!("RADIO  {} MHz · {mode}", mhz(hz))).unwrap_or_else(|| "RADIO  —".into())}</p><p class="fine-print" role="status">{move || radio.message.get()}</p><p class="fine-print">"Match the radio’s address and baud. CI-V 731 mode off. Serial controls tuning; select your radio’s audio interface in the CW desk above."</p>
                        </details></section>
                    </aside></FloatingPane>


                </div>

                <FloatingPane id="log-pane" title="Contact log" summary=daily_contact_summary><section class="log-panel"><div class="log-heading"><h2>"Contact log"<span>{move || daily_contact_summary.get()}</span></h2><div><button class="secondary" disabled=move || contacts.get().is_empty() on:click=move |_| b::download("field-station-backup.json", &serde_json::to_string_pretty(&contacts.get_untracked()).unwrap())>"Backup JSON"</button><button class="primary" disabled=move || contacts.get().is_empty() on:click=move |_| b::download("field-station.adi", &domain::adif(&contacts.get_untracked()))>"↓ Export ADIF"</button></div></div><p class="fine-print log-help">"ADIF includes UTC, frequency, band, mode, reports, power, grids and your role’s POTA park reference. Import it into QRZ or your preferred logger. QRZ upload and POTA submission are not automatic."</p><div class="log-scroll"><table><thead><tr><th>"UTC"</th><th>"CALLSIGN"</th><th>"PARK"</th><th>"MHz"</th><th>"MODE"</th><th>"POWER"</th><th>"GRID"</th><th>"ROLE"</th><th>"SENT / RCVD"</th><th>"NOTES"</th></tr></thead><tbody><For each=move || contacts.get() key=|c| c.id.clone() children=|c| view! { <tr><td>{c.utc.replace('T', " ").get(..19).unwrap_or("").to_string()}</td><td><strong>{c.call}</strong></td><td><span title=c.park_name>{c.park}</span></td><td class="frequency">{mhz(c.hz)}</td><td>{c.mode}</td><td>{c.power_watts.map(|w| format!("{w} W")).unwrap_or_default()}</td><td>{c.grid}</td><td>{if c.activator { "Activator" } else { "Hunter" }}</td><td>{format!("{} / {}", c.rst_sent, c.rst_received)}</td><td>{c.notes}</td></tr> }/></tbody></table></div><Show when=move || contacts.get().is_empty()><div class="empty-state"><strong>"Your first park is waiting."</strong><p>"Select an activator on the map and log your completed exchange."</p><button class="secondary" data-pane-target="spots-pane">"Find a station →"</button></div></Show></section></FloatingPane>
            </main>
        </div>
    }
}
