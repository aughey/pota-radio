use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/bridge.js")]
extern "C" {
    #[wasm_bindgen(js_name = showContactMap)]
    pub fn show_contact_map(json: &str, enabled: bool);
    #[wasm_bindgen(catch, js_name = lookupCallsign)]
    pub async fn lookup_callsign(call: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = revealSelectedStation)]
    pub fn reveal_selected_station();
    #[wasm_bindgen(js_name = initMap)]
    pub fn init_map(callback: &js_sys::Function);
    #[wasm_bindgen(js_name = updateMap)]
    pub fn update_map(json: &str, selected: &str);
    #[wasm_bindgen(js_name = fitMap)]
    pub fn fit_map();
    #[wasm_bindgen(js_name = showStationPath)]
    pub fn show_station_path(home_grid: &str, json: &str) -> String;
    #[wasm_bindgen(js_name = showSelectedStationCard)]
    pub fn show_selected_station_card(json: &str);
    #[wasm_bindgen(catch, js_name = fetchSpots)]
    pub async fn fetch_spots() -> Result<JsValue, JsValue>;
    pub fn download(name: &str, text: &str);
    #[wasm_bindgen(js_name = scrollCwTranscript)]
    pub fn scroll_cw_transcript();
}

pub fn error(value: JsValue) -> String {
    js_sys::Reflect::get(&value, &"message".into())
        .ok()
        .and_then(|v| v.as_string())
        .or_else(|| value.as_string())
        .unwrap_or_else(|| "Browser operation failed".into())
}

pub fn load(key: &str) -> Result<Option<String>, String> {
    web_sys::window()
        .unwrap()
        .local_storage()
        .map_err(error)?
        .ok_or("Browser storage unavailable")?
        .get_item(key)
        .map_err(error)
}
pub fn save(key: &str, text: &str) -> Result<(), String> {
    web_sys::window()
        .unwrap()
        .local_storage()
        .map_err(error)?
        .ok_or("Browser storage unavailable")?
        .set_item(key, text)
        .map_err(error)
}
pub fn utc() -> String {
    js_sys::Date::new_0().to_iso_string().as_string().unwrap()
}
pub fn now() -> f64 {
    js_sys::Date::now()
}

pub use morse_decoder::browser::{
    clear_decoder, init_decoder, mount_decoder, start_audio, stop_audio, stop_decoder,
};
pub use radio_comms::browser::{
    choose_different_radio_port, connect_serial, disconnect_serial, radio_port_warning, read_radio,
    serial_open, serial_supported, transaction,
};
