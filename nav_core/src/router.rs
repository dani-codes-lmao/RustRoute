use geo::{LineString, Point};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::sync::OnceLock;
use std::time::Duration;

use crate::laungagechange::format_street_with_language;
use crate::tracker::{ActiveTrip, TurnStep};

fn http_client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .user_agent("RustRouteAndroid/1.0")
            .timeout(Duration::from_secs(10))
            .pool_max_idle_per_host(2)
            .build()
            .expect("HTTP client init failed")
    })
}

#[derive(Deserialize)]
struct OsrmResponse {
    routes: Vec<OsrmRoute>,
}

#[derive(Deserialize)]
struct OsrmRoute {
    geometry: OsrmGeometry,
    legs: Vec<OsrmLeg>,
}

#[derive(Deserialize)]
struct OsrmGeometry {
    coordinates: Vec<[f64; 2]>,
}

#[derive(Deserialize)]
struct OsrmLeg {
    steps: Vec<OsrmStep>,
}

#[derive(Deserialize)]
struct OsrmStep {
    maneuver: OsrmManeuver,
    name: String,
}

#[derive(Deserialize)]
struct OsrmManeuver {
    #[serde(rename = "type")]
    maneuver_type: String,
    modifier: Option<String>,
    location: [f64; 2],
}

pub fn compute_trip(
    start_lat: f64,
    start_lon: f64,
    end_lat: f64,
    end_lon: f64,
    lang_code: &str,
    travel_mode: &str,
) -> Result<(ActiveTrip, String), String> {
    let host = "router.project-osrm.org";
    let profile = match travel_mode {
        "bike" => "bike",
        "foot" => "foot",
        _ => "driving",
    };
    let path = format!("/route/v1/{}/", profile);
    let url = format!(
        "https://{}{}{},{};{},{}?overview=full&geometries=geojson&steps=true&radiuses=50;120",
        host, path, start_lon, start_lat, end_lon, end_lat
    );

    let response = http_client()
        .get(&url)
        .send()
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Server HTTP {}", response.status()));
    }

    let resp: OsrmResponse = response
        .json()
        .map_err(|e| format!("JSON parse error: {}", e))?;

    let route = resp
        .routes
        .first()
        .ok_or_else(|| "No road route found".to_string())?;

    let mut coords_str = String::with_capacity(route.geometry.coordinates.len() * 24);
    let mut line_coords = Vec::with_capacity(route.geometry.coordinates.len());

    for (i, c) in route.geometry.coordinates.iter().enumerate() {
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

    let mut steps = Vec::new();
    for leg in &route.legs {
        for step in &leg.steps {
            if step.maneuver.maneuver_type == "depart" {
                continue;
            }
            let mod_str = step.maneuver.modifier.clone().unwrap_or_default();
            let lat = step.maneuver.location[1];
            let lon = step.maneuver.location[0];

            let (banner_street, voice_street) = if step.name.is_empty() {
                ("the road".to_string(), "the road".to_string())
            } else {
                (
                    step.name.clone(),
                    format_street_with_language(&step.name, lang_code, lat, lon),
                )
            };

            let banner_instruction = format!("{} {} onto {}", step.maneuver.maneuver_type, mod_str, banner_street)
                .replace("  ", " ");
            let voice_instruction = format!("{} {} onto {}", step.maneuver.maneuver_type, mod_str, voice_street)
                .replace("  ", " ");

            steps.push(TurnStep {
                banner_instruction,
                voice_instruction,
                target: Point::new(lon, lat),
                last_announced_bucket: u32::MAX,
            });
        }
    }

    let trip = ActiveTrip {
        dest_lat: end_lat,
        dest_lon: end_lon,
        route_line: LineString::new(line_coords),
        steps,
        current_step: 0,
        off_route_ticks: 0,
    };

    Ok((trip, geojson))
}
