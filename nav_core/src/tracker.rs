use geo::{Closest, ClosestPoint, HaversineDistance, LineString, Point};

pub struct TurnStep {
    pub instruction: String,
    pub target: Point<f64>,
    pub warned_200m: bool,
    pub warned_50m: bool,
}

pub struct ActiveTrip {
    pub dest_lat: f64,
    pub dest_lon: f64,
    pub route_line: LineString<f64>,
    pub steps: Vec<TurnStep>,
    pub current_step: usize,
    pub off_route_ticks: u8,
}

pub enum TickOutcome {
    NeedsReroute { dest_lat: f64, dest_lon: f64 },
    Arrived,
    Continue {
        banner_text: String,
        voice_text: Option<String>,
    },
}

impl ActiveTrip {
    pub fn evaluate_gps(&mut self, lat: f64, lon: f64) -> TickOutcome {
        let user_pt = Point::new(lon, lat);

        // 1. Check distance from planned road geometry
        let dist_from_path = match self.route_line.closest_point(&user_pt) {
            Closest::Intersection(p) | Closest::SinglePoint(p) => user_pt.haversine_distance(&p),
            Closest::Indeterminate => 0.0,
        };

        if dist_from_path > 45.0 {
            self.off_route_ticks += 1;
            if self.off_route_ticks >= 2 {
                self.off_route_ticks = 0;
                return TickOutcome::NeedsReroute {
                    dest_lat: self.dest_lat,
                    dest_lon: self.dest_lon,
                };
            }
        } else {
            self.off_route_ticks = 0;
        }

        // 2. Check arrival
        if self.current_step >= self.steps.len() {
            return TickOutcome::Arrived;
        }

        // 3. Sequential turn check
        let idx = self.current_step;
        let dist_m = user_pt.haversine_distance(&self.steps[idx].target);
        let inst = self.steps[idx].instruction.clone();

        if dist_m < 22.0 {
            self.current_step += 1;
            if self.current_step >= self.steps.len() {
                return TickOutcome::Arrived;
            }
            let next_inst = self.steps[self.current_step].instruction.clone();
            let next_dist = user_pt.haversine_distance(&self.steps[self.current_step].target);
            return TickOutcome::Continue {
                banner_text: format!("{}m -> {}", next_dist.round(), next_inst),
                voice_text: Some(format!(
                    "Now, {}. Then in {} meters, {}",
                    inst,
                    next_dist.round(),
                    next_inst
                )),
            };
        }

        let mut voice = None;
        if dist_m <= 55.0 && !self.steps[idx].warned_50m {
            self.steps[idx].warned_50m = true;
            self.steps[idx].warned_200m = true;
            voice = Some(format!("In {} meters, {}", dist_m.round(), inst));
        } else if dist_m <= 200.0 && !self.steps[idx].warned_200m {
            self.steps[idx].warned_200m = true;
            voice = Some(format!("In 200 meters, {}", inst));
        }

        TickOutcome::Continue {
            banner_text: format!("{}m • {}", dist_m.round(), inst),
            voice_text: voice,
        }
    }
}
