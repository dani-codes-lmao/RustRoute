use geo::{Closest, ClosestPoint, HaversineDistance, LineString, Point};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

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

pub struct EngineFrame {
    pub banner_text: String,
    pub voice_text: Option<String>,
    pub route_geojson: Option<String>,
    pub is_navigating: bool,
}

struct TurnStep {
    instruction: String,
    target: Point<f64>,
    warned_200m: bool,
    warned_50m: bool,
}

struct ActiveTrip {
    dest_lat: f64,
    dest_lon: f64,
    route_line: LineString<f64>,
    steps: Vec<TurnStep>,
    current_step: usize,
    off_route_ticks: u8,
}

struct EngineState {
    last_lat: f64,
    last_lon: f64,
    trip: Option<ActiveTrip>,
}

pub struct NavigationEngine {
    state: Mutex<EngineState>,
}

impl NavigationEngine {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(EngineState {
                last_lat: 46.8815, // Default: Tapolca
                last_lon: 17.4411,
                trip: None,
            }),
        }
    }

    pub fn cancel_navigation(&self) {
        self.state.lock().unwrap().trip = None;
    }

    pub fn set_destination(&self, dest_lat: f64, dest_lon: f64) -> EngineFrame {
        let (start_lat, start_lon) = {
            let s = self.state.lock().unwrap();
            (s.last_lat, s.last_lon)
        };

        match compute_trip(start_lat, start_lon, dest_lat, dest_lon) {
            Ok((trip, geojson)) => {
                let first_inst = trip
                    .steps
                    .first()
                    .map(|st| st.instruction.clone())
                    .unwrap_or_else(|| "Follow the orange line".to_string());

                self.state.lock().unwrap().trip = Some(trip);
                EngineFrame {
                    banner_text: format!("Go: {}", first_inst),
                    voice_text: Some(format!("Route ready. {}", first_inst)),
                    route_geojson: Some(geojson),
                    is_navigating: true,
                }
            }
            Err(err_msg) => EngineFrame {
                banner_text: format!("Route failed: {}", err_msg),
                voice_text: Some("Route calculation failed.".to_string()),
                route_geojson: None,
                is_navigating: false,
            },
        }
    }

    pub fn on_gps_tick(&self, lat: f64, lon: f64) -> EngineFrame {
        let mut s = self.state.lock().unwrap();
        s.last_lat = lat;
        s.last_lon = lon;

        let Some(trip) = s.trip.as_mut() else {
            return EngineFrame {
                banner_text: "Tap anywhere on the map to route there!".to_string(),
                voice_text: None,
                route_geojson: None,
                is_navigating: false,
            };
        };

        let user_pt = Point::new(lon, lat);

        // 1. Off-route check & automatic rerouting inside Rust
        let dist_from_path = match trip.route_line.closest_point(&user_pt) {
            Closest::Intersection(p) | Closest::SinglePoint(p) => user_pt.haversine_distance(&p),
            Closest::Indeterminate => 0.0,
        };

        if dist_from_path > 45.0 {
            trip.off_route_ticks += 1;
            if trip.off_route_ticks >= 2 {
                let d_lat = trip.dest_lat;
                let d_lon = trip.dest_lon;
                drop(s); // Release lock during network request

                if let Some((new_trip, new_geojson)) = compute_trip(lat, lon, d_lat, d_lon) {
                    self.state.lock().unwrap().trip = Some(new_trip);
                    return EngineFrame {
                        banner_text: "Rerouted • Follow orange line".to_string(),
                        voice_text: Some("Off route. Rerouting.".to_string()),
                        route_geojson: Some(new_geojson),
                        is_navigating: true,
                    };
                }
                return EngineFrame {
                    banner_text: "Off route • Searching...".to_string(),
                    voice_text: None,
                    route_geojson: None,
                    is_navigating: true,
                };
            }
        } else {
            trip.off_route_ticks = 0;
        }

        // 2. Arrival check
        if trip.current_step >= trip.steps.len() {
            s.trip = None;
            return EngineFrame {
                banner_text: "Arrived at destination!".to_string(),
                voice_text: Some("You have arrived at your destination.".to_string()),
                route_geojson: Some(r#"{"type":"FeatureCollection","features":[]}"#.to_string()),
                is_navigating: false,
            };
        }

        // 3. O(1) Sequential Turn Calculation
        let idx = trip.current_step;
        let dist_m = user_pt.haversine_distance(&trip.steps[idx].target);
        let inst = trip.steps[idx].instruction.clone();

        if dist_m < 22.0 {
            trip.current_step += 1;
            if trip.current_step >= trip.steps.len() {
                s.trip = None;
                return EngineFrame {
                    banner_text: "Arrived at destination!".to_string(),
                    voice_text: Some("You have arrived at your destination.".to_string()),
                    route_geojson: Some(r#"{"type":"FeatureCollection","features":[]}"#.to_string()),
                    is_navigating: false,
                };
            }
            let next_inst = trip.steps[trip.current_step].instruction.clone();
            let next_dist = user_pt.haversine_distance(&trip.steps[trip.current_step].target);
            return EngineFrame {
                banner_text: format!("{}m -> {}", next_dist.round(), next_inst),
                voice_text: Some(format!("Now, {}. Then in {} meters, {}", inst, next_dist.round(), next_inst)),
                route_geojson: None,
                is_navigating: true,
            };
        }

        let mut voice = None;
        if dist_m <= 55.0 && !trip.steps[idx].warned_50m {
            trip.steps[idx].warned_50m = true;
            trip.steps[idx].warned_200m = true;
            voice = Some(format!("In {} meters, {}", dist_m.round(), inst));
        } else if dist_m <= 200.0 && !trip.steps[idx].warned_200m {
            trip.steps[idx].warned_200m = true;
            voice = Some(format!("In 200 meters, {}", inst));
        }

        EngineFrame {
            banner_text: format!("{}m • {}", dist_m.round(), inst),
            voice_text: voice,
            route_geojson: None,
            is_navigating: true,
        }
    }
}

#[derive(Deserialize)]
struct OsrmResponse { routes: Vec<OsrmRoute> }
#[derive(Deserialize)]
struct OsrmRoute { geometry: OsrmGeometry, legs: Vec<OsrmLeg> }
#[derive(Deserialize)]
struct OsrmGeometry { coordinates: Vec<[f64; 2]> }
#[derive(Deserialize)]
struct OsrmLeg { steps: Vec<OsrmStep> }
#[derive(Deserialize)]
struct OsrmStep { maneuver: OsrmManeuver, name: String }
#[derive(Deserialize)]
struct OsrmManeuver {
    #[serde(rename = "type")]
    maneuver_type: String,
    modifier: Option<String>,
    location: [f64; 2],
}

fn compute_trip(start_lat: f64, start_lon: f64, end_lat: f64, end_lon: f64) -> Option<(ActiveTrip, String)> {
    // Remember: keep "/route/v1/driving/" right after router.project-osrm.org!
    let url = format!(
        "https://router.project-osrm.org/route/v1/driving/{},{};{},{}?overview=full&geometries=geojson&steps=true",
        start_lon, start_lat, end_lon, end_lat
    );

    let resp: OsrmResponse = http_client().get(url).send().ok()?.json().ok()?;
    let route = resp.routes.first()?;

    let mut coords_str = String::with_capacity(route.geometry.coordinates.len() * 24);
    let mut line_coords = Vec::with_capacity(route.geometry.coordinates.len());

    for (i, c) in route.geometry.coordinates.iter().enumerate() {
        if i > 0 { coords_str.push(','); }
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
            if step.maneuver.maneuver_type == "depart" { continue; }
            let mod_str = step.maneuver.modifier.clone().unwrap_or_default();
            let street = if step.name.is_empty() { "the road" } else { &step.name };
            let text = format!("{} {} onto {}", step.maneuver.maneuver_type, mod_str, street)
                .replace("  ", " ");

            steps.push(TurnStep {
                instruction: text,
                target: Point::new(step.maneuver.location[0], step.maneuver.location[1]),
                warned_200m: false,
                warned_50m: false,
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

    Some((trip, geojson))
}
