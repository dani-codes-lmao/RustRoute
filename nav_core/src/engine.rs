use std::sync::{Arc, Mutex};

use crate::gps_tracker::GpsTracker;
use crate::laungagechange::LanguageOption;
use crate::map_controller::MapController;
use crate::router::compute_trip;
use crate::settings::SettingsState;
use crate::tracker::{ActiveTrip, TickOutcome};
use crate::voice_speaker::VoiceSpeaker;
use crate::PlatformBridge;

pub struct NavigationEngine {
    bridge: Box<dyn PlatformBridge>,
    gps: Mutex<GpsTracker>,
    speaker: VoiceSpeaker,
    map: MapController,
    trip: Mutex<Option<ActiveTrip>>,
    settings: SettingsState,
}

impl NavigationEngine {
    pub fn new(bridge: Box<dyn PlatformBridge>) -> Self {
        Self {
            bridge,
            gps: Mutex::new(GpsTracker::new()),
            speaker: VoiceSpeaker::new(),
            map: MapController::new(),
            trip: Mutex::new(None),
            settings: SettingsState::new(),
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
        let (lat, lon, bearing) = {
            let mut g = self.gps.lock().unwrap();
            g.snap_to_real_gps();
            (g.lat, g.lon, g.bearing)
        };
        self.map.snap_driving_3d(&*self.bridge, lat, lon, bearing);
    }

    pub fn on_cancel_route(&self) {
        *self.trip.lock().unwrap() = None;
        self.speaker.reset();
        self.map.clear_route(&*self.bridge);
        self.map.set_banner(&*self.bridge, "Tap anywhere on the map to route there!".to_string());
    }

    pub fn on_settings_clicked(&self) -> bool {
        self.settings.toggle_open()
    }

    pub fn get_available_languages(&self) -> Vec<LanguageOption> {
        self.settings.get_languages()
    }

    fn recalculate_active_trip(&self) {
        let dest = {
            let t = self.trip.lock().unwrap();
            t.as_ref().map(|active| (active.dest_lat, active.dest_lon))
        };
        if let Some((dest_lat, dest_lon)) = dest {
            self.on_map_tapped(dest_lat, dest_lon);
        }
    }

    pub fn on_language_selected(&self, code: String) {
        self.settings.set_language(code);
        self.speaker.reset();
        self.recalculate_active_trip();
    }

    pub fn get_selected_language(&self) -> String {
        self.settings.get_language()
    }

    pub fn on_travel_mode_selected(&self, mode: String) {
        self.settings.set_travel_mode(mode);
        self.recalculate_active_trip();
    }

    pub fn get_travel_mode(&self) -> String {
        self.settings.get_travel_mode()
    }

    pub fn on_avoid_tolls_changed(&self, avoid: bool) {
        self.settings.set_avoid_tolls(avoid);
        self.recalculate_active_trip();
    }

    pub fn get_avoid_tolls(&self) -> bool {
        self.settings.get_avoid_tolls()
    }

    pub fn on_map_tapped(&self, dest_lat: f64, dest_lon: f64) {
        self.speaker.reset();
        self.map.set_banner(&*self.bridge, "Calculating route...".to_string());
        self.speaker.speak(&*self.bridge, "Calculating route.");

        let (raw_lat, raw_lon, bearing) = {
            let g = self.gps.lock().unwrap();
            (g.lat, g.lon, g.bearing)
        };

        let lang_code = self.settings.get_language();
        let travel_mode = self.settings.get_travel_mode();
        let avoid_tolls = self.settings.get_avoid_tolls();

        match compute_trip(raw_lat, raw_lon, dest_lat, dest_lon, &lang_code, &travel_mode, avoid_tolls) {
            Ok((new_trip, geojson)) => {
                let (initial_banner, initial_voice) = new_trip.initial_step_texts(raw_lat, raw_lon);

                *self.trip.lock().unwrap() = Some(new_trip);
                self.map.set_follow(true);
                self.map.draw_route(&*self.bridge, geojson);
                self.map.set_banner(&*self.bridge, initial_banner);
                self.map.snap_driving_3d(&*self.bridge, raw_lat, raw_lon, bearing);
                self.speaker.speak(&*self.bridge, &initial_voice);
            }
            Err(err_msg) => {
                self.map.set_banner(&*self.bridge, format!("Route failed: {}", err_msg));
                self.speaker.speak(&*self.bridge, "Route calculation failed.");
            }
        }
    }

    pub fn on_gps_hardware_tick(&self, lat: f64, lon: f64, bearing: f64, has_bearing: bool) {
        let (moved, active_lat, active_lon, active_bearing, tracking_real) = {
            let mut g = self.gps.lock().unwrap();
            let m = g.update(lat, lon, bearing, has_bearing);
            (m, g.lat, g.lon, g.bearing, g.use_real_gps)
        };

        if tracking_real {
            self.map.follow_tick(&*self.bridge, active_lat, active_lon, active_bearing);
        }

        if !moved {
            return;
        }

        let outcome = {
            let mut t = self.trip.lock().unwrap();
            t.as_mut().map(|active| active.evaluate_gps(active_lat, active_lon))
        };

        let Some(outcome) = outcome else {
            return;
        };

        match outcome {
            TickOutcome::NeedsReroute { dest_lat, dest_lon } => {
                let lang_code = self.settings.get_language();
                let travel_mode = self.settings.get_travel_mode();
                let avoid_tolls = self.settings.get_avoid_tolls();
                if let Ok((new_trip, new_geojson)) = compute_trip(active_lat, active_lon, dest_lat, dest_lon, &lang_code, &travel_mode, avoid_tolls) {
                    let (banner, _) = new_trip.initial_step_texts(active_lat, active_lon);
                    *self.trip.lock().unwrap() = Some(new_trip);
                    self.map.draw_route(&*self.bridge, new_geojson);
                    self.map.set_banner(&*self.bridge, banner);
                    self.speaker.speak(&*self.bridge, "Off route. Rerouting.");
                } else {
                    self.map.set_banner(&*self.bridge, "Off route • Searching...".to_string());
                }
            }
            TickOutcome::Arrived => {
                *self.trip.lock().unwrap() = None;
                self.map.clear_route(&*self.bridge);
                self.map.set_banner(&*self.bridge, "0m • Arrived at destination!".to_string());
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
