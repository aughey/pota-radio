use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Spot {
    pub spot_id: u64,
    pub activator: String,
    pub frequency: String,
    pub mode: String,
    pub reference: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub park_name: Option<String>,
    pub spot_time: String,
    #[serde(default)]
    pub comments: Option<String>,
    #[serde(default)]
    pub location_desc: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub grid4: Option<String>,
    #[serde(default)]
    pub grid6: Option<String>,
}

pub const BANDS: &[(&str, u64, u64)] = &[
    ("160m", 1_800_000, 2_000_000),
    ("80m", 3_500_000, 4_000_000),
    ("60m", 5_000_000, 5_500_000),
    ("40m", 7_000_000, 7_300_000),
    ("30m", 10_100_000, 10_150_000),
    ("20m", 14_000_000, 14_350_000),
    ("17m", 18_068_000, 18_168_000),
    ("15m", 21_000_000, 21_450_000),
    ("12m", 24_890_000, 24_990_000),
    ("10m", 28_000_000, 29_700_000),
    ("6m", 50_000_000, 54_000_000),
    ("2m", 144_000_000, 148_000_000),
    ("70cm", 420_000_000, 450_000_000),
];

pub const REGIONS: &[(&str, &str)] = &[
    ("world", "Entire world"),
    ("nearby", "US, Canada, Mexico & Caribbean"),
];

pub fn elapsed_age(milliseconds: f64) -> String {
    if !milliseconds.is_finite() {
        return "Unknown".into();
    }
    let seconds = (milliseconds.max(0.0) / 1000.0) as u64;
    match seconds {
        0..=59 => format!("{seconds}s ago"),
        60..=3599 => format!("{}m ago", seconds / 60),
        3600..=86399 => format!("{}h {}m ago", seconds / 3600, seconds % 3600 / 60),
        _ => format!("{}d ago", seconds / 86400),
    }
}

// Park programs, including Caribbean programs that retain radio prefixes.
// Use the park reference rather than the operator's home callsign.
const NEARBY_PROGRAMS: &[&str] = &[
    "US", "CA", "MX", "PR", "VI", "AI", "AG", "AW", "BS", "BB", "BQ", "CU", "CW", "DM", "DO", "GD",
    "GP", "HT", "JM", "KY", "KN", "LC", "MF", "MQ", "MS", "BL", "SX", "VC", "TT", "TC", "VG", "ZF",
    "PJ2", "PJ7", "P4", "V2", "V4", "J3", "J6", "J7", "J8", "8P", "9Y", "C6", "VP2E", "VP2M",
    "VP2V", "VP5",
];

impl Spot {
    pub fn same_station(&self, other: &Self) -> bool {
        self.activator.eq_ignore_ascii_case(&other.activator)
            && self.reference == other.reference
            && self.hz() == other.hz()
            && self.mode.eq_ignore_ascii_case(&other.mode)
    }

    pub fn matches_region(&self, region: &str) -> bool {
        region == "world"
            || (region == "nearby"
                && self.reference.split_once('-').is_some_and(|(program, _)| {
                    NEARBY_PROGRAMS
                        .iter()
                        .any(|code| program.eq_ignore_ascii_case(code))
                }))
    }
    /// POTA frequencies are kHz; parse as decimal to preserve sub-kHz spots.
    pub fn hz(&self) -> Option<u64> {
        let khz: f64 = self.frequency.parse().ok()?;
        (khz.is_finite() && khz > 0.0 && khz < 1e7).then(|| (khz * 1000.0).round() as u64)
    }
    pub fn band(&self) -> &'static str {
        self.hz().map(band).unwrap_or("Other")
    }
    pub fn park(&self) -> &str {
        self.name
            .as_deref()
            .or(self.park_name.as_deref())
            .unwrap_or("Unnamed park")
    }
    pub fn matches(&self, band_filter: &str, mode_filter: &str, search: &str) -> bool {
        (band_filter == "All bands"
            || self.band() == band_filter
            || (band_filter == "EFHW" && ["40m", "20m", "15m", "10m"].contains(&self.band())))
            && (mode_filter == "All modes" || self.mode.eq_ignore_ascii_case(mode_filter))
            && format!(
                "{} {} {} {}",
                self.activator,
                self.reference,
                self.park(),
                self.location_desc.as_deref().unwrap_or("")
            )
            .to_lowercase()
            .contains(&search.to_lowercase())
    }
}

pub fn band(hz: u64) -> &'static str {
    BANDS
        .iter()
        .find(|(_, low, high)| (*low..=*high).contains(&hz))
        .map(|b| b.0)
        .unwrap_or("Other")
}

pub fn valid_callsign(call: &str) -> bool {
    (3..=20).contains(&call.len())
        && call.split('/').all(|part| !part.is_empty())
        && call.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'/')
        && call.bytes().any(|b| b.is_ascii_digit())
        && call.bytes().any(|b| b.is_ascii_alphabetic())
}

pub fn valid_grid(value: &str) -> bool {
    let grid = value.to_ascii_uppercase();
    let bytes = grid.as_bytes();
    [4, 6, 8].contains(&bytes.len())
        && bytes[..2].iter().all(|b| (b'A'..=b'R').contains(b))
        && bytes[2..4].iter().all(u8::is_ascii_digit)
        && (bytes.len() < 6 || bytes[4..6].iter().all(|b| (b'A'..=b'X').contains(b)))
        && (bytes.len() < 8 || bytes[6..8].iter().all(u8::is_ascii_digit))
}

pub fn valid_park(park: &str) -> bool {
    park.split_once('-').is_some_and(|(program, number)| {
        !program.is_empty()
            && program.bytes().all(|b| b.is_ascii_alphanumeric())
            && number.len() >= 4
            && number.bytes().all(|b| b.is_ascii_digit())
    })
}

pub fn logged_mode(actual: crate::rig::Mode, requested: &str) -> String {
    use crate::rig::Mode;
    match actual {
        Mode::Usb | Mode::Lsb => {
            if ["FT8", "FT4", "DATA", "DIGITAL", "PSK31"].contains(&requested) {
                requested.into()
            } else {
                "SSB".into()
            }
        }
        Mode::Cw | Mode::CwReverse => "CW".into(),
        Mode::Rtty | Mode::RttyReverse => "RTTY".into(),
        Mode::Am => "AM".into(),
    }
}

pub fn radio_mode(mode: &str, hz: u64) -> Result<crate::rig::Mode, String> {
    use crate::rig::Mode;
    match mode.to_ascii_uppercase().as_str() {
        "CW" => Ok(Mode::Cw),
        "SSB" => Ok(if hz < 10_000_000 {
            Mode::Lsb
        } else {
            Mode::Usb
        }),
        "USB" => Ok(Mode::Usb),
        "LSB" => Ok(Mode::Lsb),
        "AM" => Ok(Mode::Am),
        "RTTY" => Ok(Mode::Rtty),
        "FT8" | "FT4" | "DATA" | "DIGITAL" | "PSK31" => Ok(Mode::Usb),
        _ => Err(format!("Mode {mode} is not supported by the IC-718")),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub call: String,
    pub park: String,
    pub park_name: String,
    pub hz: u64,
    pub mode: String,
    pub utc: String,
    pub rst_sent: String,
    pub rst_received: String,
    pub station_call: String,
    pub notes: String,
    #[serde(default)]
    pub activator: bool,
    #[serde(default)]
    pub power_watts: Option<f64>,
    #[serde(default)]
    pub grid: String,
    #[serde(default)]
    pub my_grid: String,
    #[serde(default)]
    pub map_location: Option<[f64; 2]>,
    #[serde(default)]
    pub park_grid: String,
}

pub fn worked(contacts: &[Contact], spot: &Spot, day: &str) -> bool {
    contacts.iter().any(|c| {
        !c.activator
            && c.call.eq_ignore_ascii_case(&spot.activator)
            && c.park == spot.reference
            && band(c.hz) == spot.band()
            && c.mode.eq_ignore_ascii_case(&spot.mode)
            && c.utc.starts_with(day)
    })
}

pub fn sort_spots_by_frequency(spots: &mut [Spot]) {
    spots.sort_by_cached_key(|spot| {
        (
            spot.hz().unwrap_or(u64::MAX),
            spot.activator.to_uppercase(),
            spot.reference.clone(),
            spot.mode.to_uppercase(),
            spot.spot_id,
        )
    });
}

pub fn latest_station_report<'a>(spots: &'a [Spot], selected: &Spot) -> Option<&'a Spot> {
    spots
        .iter()
        .filter(|spot| spot.same_station(selected))
        .max_by(|a, b| {
            a.spot_time
                .cmp(&b.spot_time)
                .then(a.spot_id.cmp(&b.spot_id))
        })
}

pub fn next_unworked(
    stations: &[Spot],
    selected: Option<&Spot>,
    contacts: &[Contact],
    day: &str,
    forward: bool,
) -> Option<usize> {
    if stations.is_empty() {
        return None;
    }
    let current = selected.and_then(|selected| {
        stations
            .iter()
            .position(|spot| spot.spot_id == selected.spot_id)
            .or_else(|| {
                // A new spot report can replace the selected station's report ID.
                stations.iter().position(|spot| spot.same_station(selected))
            })
    });
    (1..=stations.len())
        .map(|step| match current {
            Some(index) if forward => (index + step) % stations.len(),
            Some(index) => (index + stations.len() - step) % stations.len(),
            None if forward => step - 1,
            None => stations.len() - step,
        })
        .find(|&index| current != Some(index) && !worked(contacts, &stations[index], day))
}

fn field(name: &str, value: &str) -> String {
    // UTF-8 field lengths are bytes; replace controls, retain non-ASCII park names.
    let value: String = value.chars().filter(|c| !c.is_control()).collect();
    format!("<{name}:{}>{value}", value.len())
}

pub fn adif(contacts: &[Contact]) -> String {
    let mut out =
        "Field Station POTA log\n<ADIF_VER:5>3.1.4<PROGRAMID:12>FieldStation<EOH>\n".to_string();
    for c in contacts {
        let date = c.utc.get(..10).unwrap_or("").replace('-', "");
        let time = c.utc.get(11..19).unwrap_or("").replace(':', "");
        let mode = if c.mode == "FT4" { "MFSK" } else { &c.mode };
        for (key, val) in [
            ("CALL", c.call.clone()),
            ("STATION_CALLSIGN", c.station_call.clone()),
            ("QSO_DATE", date),
            ("TIME_ON", time),
            ("FREQ", format!("{:.6}", c.hz as f64 / 1e6)),
            ("BAND", band(c.hz).into()),
            ("MODE", mode.into()),
            ("RST_SENT", c.rst_sent.clone()),
            ("RST_RCVD", c.rst_received.clone()),
            ("COMMENT", c.notes.clone()),
        ] {
            out.push_str(&field(key, &val));
        }
        for (key, value) in if c.activator {
            [("MY_SIG", "POTA"), ("MY_SIG_INFO", c.park.as_str())]
        } else {
            [("SIG", "POTA"), ("SIG_INFO", c.park.as_str())]
        } {
            out.push_str(&field(key, value));
        }
        out.push_str(&field(
            if c.activator {
                "MY_POTA_REF"
            } else {
                "POTA_REF"
            },
            &c.park,
        ));
        if let Some(watts) = c.power_watts {
            out.push_str(&field("TX_PWR", &watts.to_string()));
        }
        if !c.grid.is_empty() {
            out.push_str(&field("GRIDSQUARE", &c.grid));
        }
        if !c.my_grid.is_empty() {
            out.push_str(&field("MY_GRIDSQUARE", &c.my_grid));
        }
        if c.mode == "FT4" {
            out.push_str("<SUBMODE:3>FT4");
        }
        out.push_str("<EOR>\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn contact() -> Contact {
        Contact {
            id: "1".into(),
            call: "K1ABC".into(),
            park: "US-1234".into(),
            park_name: "Park".into(),
            hz: 14_062_500,
            mode: "CW".into(),
            utc: "2026-12-16T19:12:34.000Z".into(),
            rst_sent: "599".into(),
            rst_received: "579".into(),
            station_call: "N0CALL".into(),
            notes: "good copy".into(),
            activator: false,
            power_watts: None,
            grid: String::new(),
            map_location: None,
            park_grid: String::new(),
            my_grid: String::new(),
        }
    }
    #[test]
    fn legacy_logs_load_with_new_fields_absent() {
        let mut value = serde_json::to_value(contact()).unwrap();
        for field in ["activator", "power_watts", "grid", "my_grid"] {
            value.as_object_mut().unwrap().remove(field);
        }
        let loaded: Contact = serde_json::from_value(value).unwrap();
        assert!(!loaded.activator);
        assert_eq!(loaded.power_watts, None);
        assert!(loaded.grid.is_empty());
        assert!(adif(&[loaded]).contains("<SIG_INFO:7>US-1234"));
    }
    #[test]
    fn activator_export_records_own_park_power_and_both_grids() {
        let mut c = contact();
        c.activator = true;
        c.power_watts = Some(12.5);
        c.grid = "FN31PR".into();
        c.my_grid = "EM48SS".into();
        let exported = adif(&[c]);
        for field in [
            "<MY_SIG:4>POTA",
            "<MY_SIG_INFO:7>US-1234",
            "<MY_POTA_REF:7>US-1234",
            "<TX_PWR:4>12.5",
            "<GRIDSQUARE:6>FN31PR",
            "<MY_GRIDSQUARE:6>EM48SS",
        ] {
            assert!(exported.contains(field), "{exported}");
        }
        assert!(!exported.contains("<SIG_INFO:"));
        assert!(!exported.contains("<POTA_REF:"));
    }
    #[test]
    fn readback_mode_normalizes_reverse_modes_and_preserves_digital_sideband() {
        use crate::rig::Mode;
        assert_eq!(logged_mode(Mode::CwReverse, "SSB"), "CW");
        assert_eq!(logged_mode(Mode::RttyReverse, "CW"), "RTTY");
        assert_eq!(logged_mode(Mode::Usb, "FT4"), "FT4");
        assert_eq!(logged_mode(Mode::Lsb, "CW"), "SSB");
        assert_eq!(logged_mode(Mode::Cw, "FT8"), "CW");
    }
    #[test]
    fn activator_inputs_allow_portable_calls_and_international_parks() {
        assert!(valid_callsign("EA8/K1ABC/P"));
        assert!(valid_park("US-12345"));
        assert!(valid_park("G-0001"));
        assert!(!valid_callsign("<K1ABC>"));
        assert!(!valid_callsign("ABC"));
        assert!(!valid_park("US-"));
        assert!(!valid_park("US-ABCD"));
        for grid in ["EM48", "fn31pr", "AA00AA00"] {
            assert!(valid_grid(grid));
        }
        for grid in ["", "EM", "EM48ZQ", "SS00", "EM48SS4"] {
            assert!(!valid_grid(grid));
        }
    }
    #[test]
    fn pota_frequency_and_filters() {
        let s: Spot = serde_json::from_str(r#"{"spotId":1,"activator":"K1ABC","frequency":"14062.5","mode":"CW","reference":"US-1234","name":"River park","spotTime":"2026-12-16T19:00:00"}"#).unwrap();
        assert_eq!(s.hz(), Some(14_062_500));
        assert!(s.matches("20m", "CW", "river"));
        assert!(!s.matches("40m", "CW", ""));
        assert!(worked(&[contact()], &s, "2026-12-16"));
        assert!(!worked(&[contact()], &s, "2026-12-17"));
    }
    fn navigation_spots() -> Vec<Spot> {
        (0..7)
            .map(|index| {
                serde_json::from_value(serde_json::json!({
                    "spotId": index,
                    "activator": format!("K{index}ABC"),
                    "frequency": "14062.5",
                    "mode": "CW",
                    "reference": "US-1234",
                    "spotTime": "2026-12-16T19:00:00"
                }))
                .unwrap()
            })
            .collect()
    }
    fn logged(spot: &Spot) -> Contact {
        Contact {
            call: spot.activator.clone(),
            park: spot.reference.clone(),
            hz: spot.hz().unwrap(),
            mode: spot.mode.clone(),
            ..contact()
        }
    }
    #[test]
    fn frequency_order_is_numeric_and_stable_across_feed_reordering() {
        let mut stations = navigation_spots();
        stations[0].frequency = "9000".into();
        stations[1].frequency = "10000".into();
        stations[2].frequency = "invalid".into();
        sort_spots_by_frequency(&mut stations);
        let expected: Vec<_> = stations.iter().map(|spot| spot.spot_id).collect();
        assert_eq!(expected, vec![0, 1, 3, 4, 5, 6, 2]);
        stations.reverse();
        sort_spots_by_frequency(&mut stations);
        assert_eq!(
            stations.iter().map(|spot| spot.spot_id).collect::<Vec<_>>(),
            expected
        );
    }

    #[test]
    fn refreshed_report_preserves_the_selected_station_and_navigation() {
        let mut stations = navigation_spots();
        let selected = stations[3].clone();
        stations[3].spot_id = 999;
        stations[3].spot_time = "2026-12-16T19:05:00".into();
        stations[3].activator = stations[3].activator.to_lowercase();
        stations.reverse();
        sort_spots_by_frequency(&mut stations);
        let current = latest_station_report(&stations, &selected).unwrap();
        assert_eq!(current.spot_id, 999);
        assert!(current.same_station(&selected));
        let next = next_unworked(&stations, Some(current), &[], "2026-12-16", true).unwrap();
        assert_eq!(stations[next].activator, "K4ABC");
        assert!(latest_station_report(&[], &selected).is_none());
        let mut different_band = selected.clone();
        different_band.frequency = "7030".into();
        assert!(latest_station_report(&[different_band], &selected).is_none());
    }

    #[test]
    fn navigation_skips_worked_rows_before_wrapping_in_both_directions() {
        let stations = navigation_spots();
        let log = vec![logged(&stations[3])];
        let day = "2026-12-16";
        assert_eq!(
            next_unworked(&stations, Some(&stations[2]), &log, day, true),
            Some(4)
        );
        assert_eq!(
            next_unworked(&stations, Some(&stations[4]), &log, day, false),
            Some(2)
        );
        assert_eq!(
            next_unworked(&stations, Some(&stations[6]), &log, day, true),
            Some(0)
        );
        assert_eq!(
            next_unworked(&stations, Some(&stations[0]), &log, day, false),
            Some(6)
        );
        let mut index = 0;
        let mut visited = vec![index];
        for _ in 0..5 {
            index = next_unworked(&stations, Some(&stations[index]), &log, day, true).unwrap();
            visited.push(index);
        }
        assert_eq!(visited, vec![0, 1, 2, 4, 5, 6]);
    }
    #[test]
    fn navigation_keeps_a_newly_worked_station_as_an_anchor() {
        let stations = navigation_spots();
        let log = vec![logged(&stations[2]), logged(&stations[3])];
        assert_eq!(
            next_unworked(&stations, Some(&stations[2]), &log, "2026-12-16", true),
            Some(4)
        );
        let mut old_report = stations[2].clone();
        old_report.spot_id = 999;
        assert_eq!(
            next_unworked(&stations, Some(&old_report), &log, "2026-12-16", true),
            Some(4)
        );
    }
    #[test]
    fn navigation_uses_the_same_worked_definition_as_the_list() {
        let mut stations = navigation_spots();
        let log = vec![logged(&stations[1])];
        stations[2].activator = stations[1].activator.clone();
        stations[2].reference = "US-5678".into();
        stations[3].activator = stations[1].activator.clone();
        stations[3].frequency = "7050".into();
        stations[4].activator = stations[1].activator.clone();
        stations[4].mode = "SSB".into();
        let day = "2026-12-16";
        assert_eq!(
            next_unworked(&stations, Some(&stations[0]), &log, day, true),
            Some(2)
        );
        assert_eq!(
            next_unworked(&stations, Some(&stations[2]), &log, day, true),
            Some(3)
        );
        assert_eq!(
            next_unworked(&stations, Some(&stations[3]), &log, day, true),
            Some(4)
        );
        assert_eq!(
            next_unworked(&stations, Some(&stations[0]), &log, "2026-12-17", true),
            Some(1)
        );
    }
    #[test]
    fn navigation_handles_empty_and_fully_worked_lists() {
        let stations = navigation_spots();
        let log = stations.iter().map(logged).collect::<Vec<_>>();
        let day = "2026-12-16";
        assert_eq!(next_unworked(&[], None, &[], day, true), None);
        assert_eq!(
            next_unworked(&stations, Some(&stations[2]), &log, day, true),
            None
        );
        assert_eq!(
            next_unworked(&stations[..1], Some(&stations[0]), &[], day, true),
            None
        );
        assert_eq!(next_unworked(&stations, None, &[], day, true), Some(0));
        assert_eq!(next_unworked(&stations, None, &[], day, false), Some(6));
    }
    #[test]
    fn region_filters_use_park_location_even_for_visiting_operators() {
        let mut spot: Spot = serde_json::from_str(r#"{"spotId":1,"activator":"JA1ABC","frequency":"14062.5","mode":"CW","reference":"US-1234","spotTime":"2026-12-16T19:00:00"}"#).unwrap();
        for program in [
            "US", "CA", "MX", "PR", "VI", "CU", "JM", "BQ", "GP", "PJ2", "ZF", "V4", "TC",
        ] {
            spot.reference = format!("{program}-0001");
            assert!(spot.matches_region("nearby"), "{program}");
            assert!(spot.matches_region("world"));
        }
        spot.activator = "K1ABC".into();
        for program in ["GB", "DE", "JP", "AU", "BR", "GU", "FR"] {
            spot.reference = format!("{program}-0001");
            assert!(!spot.matches_region("nearby"), "{program}");
            assert!(spot.matches_region("world"));
        }
        spot.reference.clear();
        assert!(!spot.matches_region("nearby"));
        assert!(spot.matches_region("world"));
    }
    #[test]
    fn ages_handle_boundaries_midnight_and_invalid_times() {
        assert_eq!(elapsed_age(0.0), "0s ago");
        assert_eq!(elapsed_age(-1000.0), "0s ago");
        assert_eq!(elapsed_age(59000.0), "59s ago");
        assert_eq!(elapsed_age(60000.0), "1m ago");
        assert_eq!(elapsed_age(3599000.0), "59m ago");
        assert_eq!(elapsed_age(3660000.0), "1h 1m ago");
        assert_eq!(elapsed_age(86400000.0), "1d ago");
        assert_eq!(elapsed_age(f64::NAN), "Unknown");
    }
    #[test]
    fn adif_has_utc_reference_frequency_and_submode() {
        let mut c = contact();
        c.mode = "FT4".into();
        let text = adif(&[c]);
        for expected in [
            "<QSO_DATE:8>20261216",
            "<TIME_ON:6>191234",
            "<FREQ:9>14.062500",
            "<SIG_INFO:7>US-1234",
            "<MODE:4>MFSK",
            "<SUBMODE:3>FT4",
        ] {
            assert!(text.contains(expected), "{expected}: {text}");
        }
    }
    #[test]
    fn unsupported_modes_do_not_silently_tune() {
        assert!(radio_mode("FM", 28_500_000).is_err());
        assert_eq!(radio_mode("SSB", 7_200_000), Ok(crate::rig::Mode::Lsb));
        assert_eq!(radio_mode("FT8", 7_074_000), Ok(crate::rig::Mode::Usb));
    }
}
