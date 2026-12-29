use geo::{Closest, ClosestPoint, HaversineDistance, LineString, Point};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

uniffi::include_scaffolding!("nav_core");

// Reusable HTTP client with keep-alive connection pooling
fn http_client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .timeout(Duration::from_secs(8))
            .pool_max_idle_per_host(2)
            .build()
            .expect("Failed to build HTTP client")
    })
}

pub struct RoutePoint {
    pub lat: f64,
    pub lon: f64,
}

pub struct NavUpdate {
    pub voice_instruction: Option<String>,
    pub banner_text: String,
    pub distance_remaining_meters: f64,
    pub is_off_route: bool,
    pub arrived: bool,
}

struct InternalStep {
    instruction: String,
    target: Point<f64>,
    announced_far: bool,
    announced_near: bool,
}

struct SessionState {
    current_step: usize,
    steps: Vec<InternalStep>,
    off_route_strikes: u8,
}

pub struct NavigationSession {
    geometry: Vec<RoutePoint>,
    route_line: LineString<f64>,
    state: Mutex<SessionState>,
}

impl NavigationSession {
    pub fn get_geometry(&self) -> Vec<RoutePoint> {
        self.geometry
            .iter()
            .map(|p| RoutePoint { lat: p.lat, lon: p.lon })
            .collect()
    }

    pub fn update_gps(&self, current_lat: f64, current_lon: f64) -> NavUpdate {
        let user_pt = Point::new(current_lon, current_lat);
        let mut state = self.state.lock().unwrap();

        // 1. Check if we already arrived
        if state.current_step >= state.steps.len() {
            return NavUpdate {
                voice_instruction: None,
                banner_text: "You have arrived!".to_string(),
                distance_remaining_meters: 0.0,
                is_off_route: false,
                arrived: true,
            };
        }

        // 2. Off-route check against the closest point on the route LineString
        let dist_from_road = match self.route_line.closest_point(&user_pt) {
            Closest::Intersection(p) | Closest::SinglePoint(p) => user_pt.haversine_distance(&p),
            Closest::Indeterminate => 0.0,
        };

        if dist_from_road > 45.0 {
            state.off_route_strikes += 1;
            if state.off_route_strikes >= 2 {
                state.off_route_strikes = 0;
                return NavUpdate {
                    voice_instruction: Some("Off route. Recalculating.".to_string()),
                    banner_text: "Off route! Recalculating...".to_string(),
                    distance_remaining_meters: 0.0,
                    is_off_route: true,
                    arrived: false,
                };
            }
        } else {
            state.off_route_strikes = 0;
        }

        // 3. O(1) Sequential Maneuver Check
        let idx = state.current_step;
        let dist_to_turn = user_pt.haversine_distance(&state.steps[idx].target);
        let instruction_text = state.steps[idx].instruction.clone();

        // Advance to next step once within 22 meters of the turn point
        if dist_to_turn < 22.0 {
            state.current_step += 1;
            if state.current_step >= state.steps.len() {
                return NavUpdate {
                    voice_instruction: Some("You have arrived at your destination.".to_string()),
                    banner_text: "Arrived at destination!".to_string(),
                    distance_remaining_meters: 0.0,
                    is_off_route: false,
                    arrived: true,
                };
            }
            let next_inst = state.steps[state.current_step].instruction.clone();
            let next_dist = user_pt.haversine_distance(&state.steps[state.current_step].target);
            return NavUpdate {
                voice_instruction: Some(format!("Now, {}. Then in {} meters, {}", instruction_text, next_dist.round(), next_inst)),
                banner_text: format!("{}m -> {}", next_dist.round(), next_inst),
                distance_remaining_meters: next_dist,
                is_off_route: false,
                arrived: false,
            };
        }

        // Two-stage robotic voice triggers: 200m warning + 50m final callout
        let mut voice = None;
        if dist_to_turn <= 55.0 && !state.steps[idx].announced_near {
            state.steps[idx].announced_near = true;
            state.steps[idx].announced_far = true;
            voice = Some(format!("In {} meters, {}", dist_to_turn.round(), instruction_text));
        } else if dist_to_turn <= 200.0 && !state.steps[idx].announced_far {
            state.steps[idx].announced_far = true;
            voice = Some(format!("In 200 meters, {}", instruction_text));
        }

        NavUpdate {
            voice_instruction: voice,
            banner_text: format!("{}m • {}", dist_to_turn.round(), instruction_text),
            distance_remaining_meters: dist_to_turn,
            is_off_route: false,
            arrived: false,
        }
    }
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

pub fn start_navigation(
    start_lat: f64,
    start_lon: f64,
    end_lat: f64,
    end_lon: f64,
) -> Option<std::sync::Arc<NavigationSession>> {
    // Remember: make sure "/route/v1/driving/" is right after router.project-osrm.org!
    let url = format!(
        "https://router.project-osrm.org/route/v1/driving/{},{};{},{}?overview=full&geometries=geojson&steps=true",
        start_lon, start_lat, end_lon, end_lat
    );

    let resp: OsrmResponse = http_client().get(url).send().ok()?.json().ok()?;
    let route = resp.routes.first()?;

    let mut geometry = Vec::with_capacity(route.geometry.coordinates.len());
    let mut line_coords = Vec::with_capacity(route.geometry.coordinates.len());

    for c in &route.geometry.coordinates {
        geometry.push(RoutePoint { lat: c[1], lon: c[0] });
        line_coords.push(geo::Coord { x: c[0], y: c[1] });
    }

    let mut steps = Vec::new();
    for leg in &route.legs {
        for step in &leg.steps {
            // Skip initial "depart" step so the first turn is immediately queued
            if step.maneuver.maneuver_type == "depart" {
                continue;
            }
            let mod_str = step.maneuver.modifier.clone().unwrap_or_default();
            let street = if step.name.is_empty() { "the road" } else { &step.name };
            let text = format!("{} {} onto {}", step.maneuver.maneuver_type, mod_str, street)
                .replace("  ", " ");

            steps.push(InternalStep {
                instruction: text,
                target: Point::new(step.maneuver.location[0], step.maneuver.location[1]),
                announced_far: false,
                announced_near: false,
            });
        }
    }

    Some(std::sync::Arc::new(NavigationSession {
        geometry,
        route_line: LineString::new(line_coords),
        state: Mutex::new(SessionState {
            current_step: 0,
            steps,
            off_route_strikes: 0,
        }),
    }))
}
