use geo::{HaversineDistance, Point};

pub struct GpsTracker {
    pub lat: f64,
    pub lon: f64,
    pub bearing: f64,
    pub has_fix: bool,
}

impl GpsTracker {
    pub fn new() -> Self {
        Self {
            lat: 46.8815,
            lon: 17.4411,
            bearing: 0.0,
            has_fix: false,
        }
    }

    pub fn update(&mut self, lat: f64, lon: f64, bearing: f64, has_bearing: bool) -> bool {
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
