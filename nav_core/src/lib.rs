use geo::{HaversineDistance, Point};
use serde::Deserialize;

uniffi::include_scaffolding!("nav_core");

pub struct RoutePoint {
    pub lat: f64,
    pub lon: f64,
}

pub struct RouteStep {
    pub instruction: String,
    pub target_lat: f64,
    pub target_lon: f64,
}

pub struct RouteResult {
    pub geometry: Vec<RoutePoint>,
    pub steps: Vec<RouteStep>,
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

pub fn calculate_route(start_lat: f64, start_lon: f64, end_lat: f64, end_lon: f64) -> Option<RouteResult> {
    let url = format!(
        "https://router.project-osrm.org/route/v1/driving/{},{};{},{}?overview=full&geometries=geojson&steps=true",
        start_lon, start_lat, end_lon, end_lat
    );

    let resp: OsrmResponse = reqwest::blocking::get(url).ok()?.json().ok()?;
    let route = resp.routes.first()?;

    let geometry = route.geometry.coordinates.iter()
        .map(|c| RoutePoint { lat: c[1], lon: c[0] })
        .collect();

    let mut steps = Vec::new();
    for leg in &route.legs {
        for step in &leg.steps {
            let mod_str = step.maneuver.modifier.clone().unwrap_or_default();
            let street = if step.name.is_empty() { "the road" } else { &step.name };
            let text = format!("{} {} onto {}", step.maneuver.maneuver_type, mod_str, street);
            
            steps.push(RouteStep {
                instruction: text,
                target_lat: step.maneuver.location[1],
                target_lon: step.maneuver.location[0],
            });
        }
    }

    Some(RouteResult { geometry, steps })
}

pub fn check_gps_progress(current_lat: f64, current_lon: f64, route: RouteResult) -> Option<String> {
    let user_loc = Point::new(current_lon, current_lat);

    for step in route.steps {
        let step_loc = Point::new(step.target_lon, step.target_lat);
        let distance_meters = user_loc.haversine_distance(&step_loc);

        // Trigger robotic voice when within 100 meters of a turn
        if distance_meters < 100.0 {
            return Some(format!("In {} meters, {}", distance_meters.round(), step.instruction));
        }
    }
    None
}
