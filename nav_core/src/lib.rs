mod algorithm;
mod engine;
mod gps_tracker;
mod lang_detect;
mod lang_phrases;
mod map_controller;
mod router;
mod tracker;
mod voice_speaker;
pub mod laungagechange;
pub mod settings;

pub use engine::{create_engine, NavigationEngine};
pub use laungagechange::LanguageOption;

pub trait PlatformBridge: Send + Sync {
    fn speak(&self, text: String);
    fn set_banner(&self, text: String);
    fn draw_route(&self, geojson: String);
    fn move_camera(&self, lat: f64, lon: f64, bearing: f64, tilt: f64, zoom: f64);
}

uniffi::include_scaffolding!("nav_core");
