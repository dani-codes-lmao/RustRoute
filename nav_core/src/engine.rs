use std::sync::{Arc, Mutex};

use crate::gps_tracker::GpsTracker;
use crate::map_controller::MapController;
use crate::router::compute_trip;
use crate::tracker::{ActiveTrip, TickOutcome};
use crate::voice_speaker::VoiceSpeaker;
use crate::PlatformBridge;

pub struct NavigationEngine {
    bridge: Box<dyn PlatformBridge>,
    gps: Mutex<GpsTracker>,
    speaker: VoiceSpeaker,
    map: MapController,
    trip: Mutex<Option<ActiveTrip>>,
}

impl NavigationEngine {
    pub fn new(bridge: Box<dyn PlatformBridge>) -> Self {
        Self {
            bridge,
            gps: Mutex::new(GpsTracker::new()),
            speaker: VoiceSpeaker::new(),
            map: MapController::new(),
            trip: Mutex::new(None),
        }
    }

    pub fn on_map_ready(&self) {
        let g = self.gps.lock().unwrap();
        self.map.snap_overview(&*self.bridge, g.lat, g.lon, g.bearing);
    }

    pub fn on_camera_dragged(&self) {
        self.map.set_follow(false);
    }

    pub fn on_recenter_clicked(&self) {
        self.map.set_follow(true);
        let g = self.gps.lock().unwrap();
        self.map.snap_driving_3d(&*self.bridge, g.lat, g.lon, g.bearing);
    }

    pub fn on_map_tapped(&self, dest_lat: f64, dest_lon: f64) {
        self.speaker.reset();
        self.map.set_banner(&*self.bridge, "Calculating route...".to_string());
        self.speaker.speak(&*self.bridge, "Calculating route.");

        let (start_lat, start_lon, bearing) = {
            let g = self.gps.lock().unwrap();
            (g.lat, g.lon, g.bearing)
        };

        match compute_trip(start_lat, start_lon, dest_lat, dest_lon) {
            Ok((new_trip, geojson)) => {
                let first_inst = new_trip
                    .steps
                    .first()
                    .map(|st| st.instruction.clone())
                    .unwrap_or_else(|| "Follow the orange line".to_string());

                *self.trip.lock().unwrap() = Some(new_trip);
                self.map.set_follow(true);
                self.map.draw_route(&*self.bridge, geojson);
                self.map.set_banner(&*self.bridge, format!("Go: {}", first_inst));
                self.map.snap_driving_3d(&*self.bridge, start_lat, start_lon, bearing);
                self.speaker.speak(&*self.bridge, &format!("Route ready. {}", first_inst));
            }
            Err(err_msg) => {
                self.map.set_banner(&*self.bridge, format!("Route failed: {}", err_msg));
                self.speaker.speak(&*self.bridge, "Route calculation failed.");
            }
        }
    }

    pub fn on_gps_hardware_tick(&self, lat: f64, lon: f64, bearing: f64, has_bearing: bool) {
        let (moved, active_bearing) = {
            let mut g = self.gps.lock().unwrap();
            let m = g.update(lat, lon, bearing, has_bearing);
            (m, g.bearing)
        };

        self.map.follow_tick(&*self.bridge, lat, lon, active_bearing);

        if !moved {
            return;
        }

        let outcome = {
            let mut t = self.trip.lock().unwrap();
            t.as_mut().map(|active| active.evaluate_gps(lat, lon))
        };

        let Some(outcome) = outcome else {
            return;
        };

        match outcome {
            TickOutcome::NeedsReroute { dest_lat, dest_lon } => {
                if let Ok((new_trip, new_geojson)) = compute_trip(lat, lon, dest_lat, dest_lon) {
                    *self.trip.lock().unwrap() = Some(new_trip);
                    self.map.draw_route(&*self.bridge, new_geojson);
                    self.map.set_banner(&*self.bridge, "Rerouted • Follow orange line".to_string());
                    self.speaker.speak(&*self.bridge, "Off route. Rerouting.");
                } else {
                    self.map.set_banner(&*self.bridge, "Off route • Searching...".to_string());
                }
            }
            TickOutcome::Arrived => {
                *self.trip.lock().unwrap() = None;
                self.map.clear_route(&*self.bridge);
                self.map.set_banner(&*self.bridge, "Arrived at destination!".to_string());
                self.speaker.speak(&*self.bridge, "You have arrived at your destination.");
            }
            TickOutcome::Continue { banner_text, voice_text } => {
                self.map.set_banner(&*self.bridge, banner_text);
                if let Some(voice) = voice_text {
                    self.speaker.speak(&*self.bridge, &voice);
                }
            }
        }
    }
}

pub fn create_engine(bridge: Box<dyn PlatformBridge>) -> Arc<NavigationEngine> {
    Arc::new(NavigationEngine::new(bridge))
}
