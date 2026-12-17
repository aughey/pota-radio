use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/bridge.js")]
extern "C" {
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
    #[wasm_bindgen(js_name = serialSupported)]
    pub fn serial_supported() -> bool;
    #[wasm_bindgen(js_name = serialOpen)]
    pub fn serial_open() -> bool;
    #[wasm_bindgen(catch, js_name = connectSerial)]
    pub async fn connect_serial(baud: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = chooseDifferentRadioPort)]
    pub fn choose_different_radio_port();
    #[wasm_bindgen(js_name = radioPortWarning)]
    pub fn radio_port_warning() -> String;
    #[wasm_bindgen(catch, js_name = disconnectSerial)]
    pub async fn disconnect_serial() -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_name = serialWrite)]
    pub async fn serial_write(bytes: &[u8]) -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_name = serialRead)]
    pub async fn serial_read(ms: u32) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = mountDecoder)]
    pub async fn mount_decoder() -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = initDecoder)]
    pub fn init_decoder(callback: &js_sys::Function);
    #[wasm_bindgen(js_name = clearDecoder)]
    pub fn clear_decoder();
    #[wasm_bindgen(js_name = scrollCwTranscript)]
    pub fn scroll_cw_transcript();
    #[wasm_bindgen(catch, js_name = startAudio)]
    pub async fn start_audio(device: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_name = stopAudio)]
    pub async fn stop_audio() -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = stopDecoder)]
    pub fn stop_decoder();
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

pub async fn transaction(
    address: u8,
    command: pota_radio::rig::Command,
) -> Result<pota_radio::rig::Reply, String> {
    use pota_radio::rig::Transaction;
    let mut transaction = Transaction::new(address, command).map_err(|e| e.to_string())?;
    serial_write(transaction.request()).await.map_err(error)?;
    let deadline = now() + 2200.0;
    loop {
        let remaining = deadline - now();
        if remaining <= 0.0 {
            return Err("CI-V reply timed out; reconnect before retrying".into());
        }
        let chunk = serial_read(remaining as u32).await.map_err(error)?;
        if let Some(reply) = transaction
            .feed(&js_sys::Uint8Array::new(&chunk).to_vec())
            .map_err(|e| e.to_string())?
        {
            return Ok(reply);
        }
    }
}

pub async fn read_radio(address: u8) -> Result<(u64, pota_radio::rig::Mode), String> {
    use pota_radio::rig::{Command, Reply};
    let Reply::Frequency(hz) = transaction(address, Command::ReadFrequency).await? else {
        return Err("Unexpected frequency reply".into());
    };
    let Reply::Mode(mode) = transaction(address, Command::ReadMode).await? else {
        return Err("Unexpected mode reply".into());
    };
    Ok((hz, mode))
}
