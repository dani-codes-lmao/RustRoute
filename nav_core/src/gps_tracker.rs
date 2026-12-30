use geo::{HaversineDistance, Point};

pub struct GpsTracker {
    pub lat: f64,
    pub lon: f64,
    pub bearing: f64,
    pub real_lat: Option<f64>,
    pub real_lon: Option<f64>,
    pub has_fix: bool,
    pub use_real_gps: bool,
}

impl GpsTracker {
    pub fn new() -> Self {
        Self {
            lat: 35.6812,
            lon: 139.7671,
            bearing: 0.0,
            real_lat: None,
            real_lon: None,
            has_fix: false,
            use_real_gps: false,
        }
    }

    pub fn snap_to_real_gps(&mut self) {
        self.use_real_gps = true;
        if let (Some(r_lat), Some(r_lon)) = (self.real_lat, self.real_lon) {
            self.lat = r_lat;
            self.lon = r_lon;
            self.has_fix = true;
        }
    }

    pub fn update(&mut self, lat: f64, lon: f64, bearing: f64, has_bearing: bool) -> bool {
        self.real_lat = Some(lat);
        self.real_lon = Some(lon);

        if !self.use_real_gps {
            return false;
        }

        if self.has_fix {
            let prev = Point::new(self.lon, self.lat);
            let curr = Point::new(lon, lat);
            if prev.haversine_distance(&curr) < 1.5 {
                if has_bearing {
                    self.bearing = bearing;
                }
                return false;
            }
        }

        self.lat = lat;
        self.lon = lon;
        if has_bearing {
            self.bearing = bearing;
        }
        self.has_fix = true;
        true
    }
}
