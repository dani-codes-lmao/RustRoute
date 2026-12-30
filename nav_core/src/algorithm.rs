use geo::{Closest, ClosestPoint, HaversineDistance, LineString, Point};

const METER_STEPS: [u32; 23] = [
    900, 800, 700, 600, 500, 400, 300, 200,
    180, 160, 140, 120, 100,
    90, 80, 70, 60, 50, 40, 30, 20, 10, 0,
];

pub fn format_stepped_distance(raw_meters: f64) -> (String, u32) {
    let m = raw_meters.max(0.0).round() as u32;

    if m >= 1000 {
        let km = m / 1000;
        return (format!("{}km", km), km * 1000);
    }

    for &step in &METER_STEPS {
        if m >= step {
            return (format!("{}m", step), step);
        }
    }

    ("0m".to_string(), 0)
}

pub fn should_speak_milestone(step_value: u32) -> bool {
    matches!(step_value, 2000 | 1000 | 500 | 200 | 100 | 50 | 20)
}

pub fn snap_to_route_progress(user_pt: Point<f64>, route_line: &LineString<f64>) -> (Point<f64>, f64) {
    match route_line.closest_point(&user_pt) {
        Closest::Intersection(p) | Closest::SinglePoint(p) => (p, user_pt.haversine_distance(&p)),
        Closest::Indeterminate => (user_pt, 0.0),
    }
}

pub fn project_forward(lat: f64, lon: f64, bearing_deg: f64, meters: f64) -> (f64, f64) {
    let rad = bearing_deg.to_radians();
    let d_lat = (meters * rad.cos()) / 111_320.0;
    let d_lon = (meters * rad.sin()) / (111_320.0 * lat.to_radians().cos().max(0.1));
    (lat + d_lat, lon + d_lon)
}
