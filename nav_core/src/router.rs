use geo::{LineString, Point};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::sync::OnceLock;
use std::time::Duration;

use crate::laungagechange::{resolve_lang, translate_maneuver};
use crate::tracker::{ActiveTrip, TurnStep};

fn http_client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .user_agent("RustRouteAndroid/1.0")
            .timeout(Duration::from_secs(12))
            .pool_max_idle_per_host(2)
            .build()
            .expect("HTTP client init failed")
    })
}

#[derive(Deserialize)]
struct ValhallaResponse {
    trip: ValhallaTrip,
}

#[derive(Deserialize)]
struct ValhallaTrip {
    legs: Vec<ValhallaLeg>,
}

#[derive(Deserialize)]
struct ValhallaLeg {
    shape: String,
    maneuvers: Vec<ValhallaManeuver>,
}

#[derive(Deserialize)]
struct ValhallaManeuver {
    #[serde(rename = "type")]
    maneuver_type: u8,
    begin_shape_index: usize,
    #[serde(default)]
    street_names: Vec<String>,
}

fn decode_polyline6(encoded: &str) -> Vec<[f64; 2]> {
    let mut coords = Vec::new();
    let bytes = encoded.as_bytes();
    let mut index = 0;
    let mut lat: i64 = 0;
    let mut lon: i64 = 0;

    while index < bytes.len() {
        let mut result: i64 = 0;
        let mut shift = 0;
        loop {
            if index >= bytes.len() {
                return coords;
            }
            let b = (bytes[index] as i64) - 63;
            index += 1;
            result |= (b & 0x1f) << shift;
            shift += 5;
            if b < 0x20 {
                break;
            }
        }
        lat += if (result & 1) != 0 { !(result >> 1) } else { result >> 1 };

        let mut result: i64 = 0;
        let mut shift = 0;
        loop {
            if index >= bytes.len() {
                return coords;
            }
            let b = (bytes[index] as i64) - 63;
            index += 1;
            result |= (b & 0x1f) << shift;
            shift += 5;
            if b < 0x20 {
                break;
            }
        }
        lon += if (result & 1) != 0 { !(result >> 1) } else { result >> 1 };

        coords.push([(lon as f64) / 1e6, (lat as f64) / 1e6]);
    }
    coords
}

fn map_valhalla_maneuver(v_type: u8) -> (&'static str, &'static str) {
    match v_type {
        4 | 5 | 6 => ("arrive", ""),
        7 | 8 | 18 | 19 | 20 => ("turn", "slight right"),
        9 | 10 | 21 => ("turn", "right"),
        11 => ("turn", "sharp right"),
        12 | 13 => ("turn", "uturn"),
        14 => ("turn", "sharp left"),
        15 | 16 | 22 => ("turn", "left"),
        17 | 23 | 24 => ("turn", "slight left"),
        26 | 27 => ("roundabout", ""),
        _ => ("continue", "straight"),
    }
}

pub fn compute_trip(
    start_lat: f64,
    start_lon: f64,
    end_lat: f64,
    end_lon: f64,
    lang_code: &str,
    travel_mode: &str,
    avoid_tolls: bool,
) -> Result<(ActiveTrip, String), String> {
    let body = match travel_mode {
        "bike" => format!(
            r#"{{"locations":[{{"lat":{},"lon":{}}},{{"lat":{},"lon":{}}}],"costing":"pedestrian","costing_options":{{"pedestrian":{{"walking_speed":16.0,"max_hiking_difficulty":2}}}}}}"#,
            start_lat, start_lon, end_lat, end_lon
        ),
        "foot" => format!(
            r#"{{"locations":[{{"lat":{},"lon":{}}},{{"lat":{},"lon":{}}}],"costing":"pedestrian"}}"#,
            start_lat, start_lon, end_lat, end_lon
        ),
        _ => {
            let (use_tolls, use_highways) = if avoid_tolls {
                ("0.0", "0.1")
            } else {
                ("1.0", "0.8")
            };
            format!(
                r#"{{"locations":[{{"lat":{},"lon":{}}},{{"lat":{},"lon":{}}}],"costing":"auto","costing_options":{{"auto":{{"use_highways":{},"use_tolls":{},"maneuver_penalty":5}}}}}}"#,
                start_lat, start_lon, end_lat, end_lon, use_highways, use_tolls
            )
        }
    };

    let url = format!("https://{}{}", "valhalla1.openstreetmap.de", "/route");
    let response = http_client()
        .post(&url)
        .header("Content-Type", "application/json")
        .body(body)
        .send()
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let err_body = response.text().unwrap_or_default();
        return Err(format!("HTTP {}: {}", status, err_body));
    }

    let resp: ValhallaResponse = response
        .json()
        .map_err(|e| format!("JSON parse error: {}", e))?;

    let leg = resp
        .trip
        .legs
        .first()
        .ok_or_else(|| "No route leg found".to_string())?;

    let decoded = decode_polyline6(&leg.shape);
    if decoded.is_empty() {
        return Err("Empty route shape".to_string());
    }

    let mut coords_str = String::with_capacity(decoded.len() * 24);
    let mut line_coords = Vec::with_capacity(decoded.len());

    for (i, c) in decoded.iter().enumerate() {
        if i > 0 {
            coords_str.push(',');
        }
        coords_str.push_str(&format!("[{},{}]", c[0], c[1]));
        line_coords.push(geo::Coord { x: c[0], y: c[1] });
    }

    let geojson = format!(
        r#"{{"type":"Feature","geometry":{{"type":"LineString","coordinates":[{}]}}}}"#,
        coords_str
    );

    let resolved_lang = resolve_lang(lang_code, start_lat, start_lon).to_string();

    let mut steps = Vec::new();
    for m in &leg.maneuvers {
        if m.maneuver_type <= 3 {
            continue;
        }
        let Some(pt) = decoded.get(m.begin_shape_index) else {
            continue;
        };
        let (m_type, modifier) = map_valhalla_maneuver(m.maneuver_type);
        let street = m.street_names.first().map(|s| s.as_str()).unwrap_or("");

        let instruction = translate_maneuver(m_type, modifier, street, &resolved_lang);

        steps.push(TurnStep {
            instruction,
            target: Point::new(pt[0], pt[1]),
            last_announced_bucket: u32::MAX,
        });
    }

    let trip = ActiveTrip {
        dest_lat: end_lat,
        dest_lon: end_lon,
        route_line: LineString::new(line_coords),
        steps,
        current_step: 0,
        off_route_ticks: 0,
        resolved_lang,
    };

    Ok((trip, geojson))
}
