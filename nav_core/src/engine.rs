use std::sync::Mutex;

use crate::router::compute_trip;
use crate::tracker::{ActiveTrip, TickOutcome};

pub struct EngineFrame {
    pub banner_text: String,
    pub voice_text: Option<String>,
    pub route_geojson: Option<String>,
    pub is_navigating: bool,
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
        let outcome = {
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

            trip.evaluate_gps(lat, lon)
        };

        match outcome {
            TickOutcome::NeedsReroute { dest_lat, dest_lon } => {
                if let Ok((new_trip, new_geojson)) = compute_trip(lat, lon, dest_lat, dest_lon) {
                    self.state.lock().unwrap().trip = Some(new_trip);
                    EngineFrame {
                        banner_text: "Rerouted • Follow orange line".to_string(),
                        voice_text: Some("Off route. Rerouting.".to_string()),
                        route_geojson: Some(new_geojson),
                        is_navigating: true,
                    }
                } else {
                    EngineFrame {
                        banner_text: "Off route • Searching...".to_string(),
                        voice_text: None,
                        route_geojson: None,
                        is_navigating: true,
                    }
                }
            }
            TickOutcome::Arrived => {
                self.state.lock().unwrap().trip = None;
                EngineFrame {
                    banner_text: "Arrived at destination!".to_string(),
                    voice_text: Some("You have arrived at your destination.".to_string()),
                    route_geojson: Some(r#"{"type":"FeatureCollection","features":[]}"#.to_string()),
                    is_navigating: false,
                }
            }
            TickOutcome::Continue { banner_text, voice_text } => EngineFrame {
                banner_text,
                voice_text,
                route_geojson: None,
                is_navigating: true,
            },
        }
    }
}
