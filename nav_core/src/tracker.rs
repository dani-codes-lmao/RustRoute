use geo::{HaversineDistance, LineString, Point};
use crate::algorithm::{format_stepped_distance, should_speak_milestone, snap_to_route_progress};

pub struct TurnStep {
    pub banner_instruction: String,
    pub voice_instruction: String,
    pub target: Point<f64>,
    pub last_announced_bucket: u32,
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
    pub fn initial_step_texts(&self, start_lat: f64, start_lon: f64) -> (String, String) {
        let Some(first) = self.steps.first() else {
            let fallback = "Follow the orange line".to_string();
            return (fallback.clone(), fallback);
        };
        let dist = Point::new(start_lon, start_lat).haversine_distance(&first.target);
        let (label, _) = format_stepped_distance(dist);
        (
            format!("{} • {}", label, first.banner_instruction),
            format!("<speak>Route ready. In {}, {}</speak>", label, first.voice_instruction),
        )
    }

    pub fn evaluate_gps(&mut self, lat: f64, lon: f64) -> TickOutcome {
        let user_pt = Point::new(lon, lat);
        let (snapped_pt, dist_from_path) = snap_to_route_progress(user_pt, &self.route_line);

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

        if self.current_step >= self.steps.len() {
            return TickOutcome::Arrived;
        }

        let idx = self.current_step;
        let dist_m = snapped_pt.haversine_distance(&self.steps[idx].target);
        let banner_inst = self.steps[idx].banner_instruction.clone();
        let voice_inst = self.steps[idx].voice_instruction.clone();

        if dist_m < 15.0 {
            self.current_step += 1;
            if self.current_step >= self.steps.len() {
                return TickOutcome::Arrived;
            }
            let next_banner = self.steps[self.current_step].banner_instruction.clone();
            let next_voice = self.steps[self.current_step].voice_instruction.clone();
            let next_dist = snapped_pt.haversine_distance(&self.steps[self.current_step].target);
            let (next_label, _) = format_stepped_distance(next_dist);
            return TickOutcome::Continue {
                banner_text: format!("{} • {}", next_label, next_banner),
                voice_text: Some(format!(
                    "<speak>Now, {}. Then in {}, {}</speak>",
                    voice_inst, next_label, next_voice
                )),
            };
        }

        let (label, bucket) = format_stepped_distance(dist_m);
        let mut voice = None;

        if bucket < self.steps[idx].last_announced_bucket && should_speak_milestone(bucket) {
            self.steps[idx].last_announced_bucket = bucket;
            voice = Some(format!("<speak>In {}, {}</speak>", label, voice_inst));
        }

        TickOutcome::Continue {
            banner_text: format!("{} • {}", label, banner_inst),
            voice_text: voice,
        }
    }
}
