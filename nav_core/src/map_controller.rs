use std::sync::Mutex;
use crate::PlatformBridge;

pub struct MapController {
    follow_user: Mutex<bool>,
}

impl MapController {
    pub fn new() -> Self {
        Self {
            follow_user: Mutex::new(true),
        }
    }

    pub fn set_follow(&self, follow: bool) {
        *self.follow_user.lock().unwrap() = follow;
    }

    pub fn is_following(&self) -> bool {
        *self.follow_user.lock().unwrap()
    }

    pub fn snap_overview(&self, bridge: &dyn PlatformBridge, lat: f64, lon: f64, bearing: f64) {
        bridge.move_camera(lat, lon, bearing, 0.0, 14.0);
    }

    pub fn snap_driving_3d(&self, bridge: &dyn PlatformBridge, lat: f64, lon: f64, bearing: f64) {
        bridge.move_camera(lat, lon, bearing, 50.0, 17.0);
    }

    pub fn follow_tick(&self, bridge: &dyn PlatformBridge, lat: f64, lon: f64, bearing: f64) {
        if self.is_following() {
            self.snap_driving_3d(bridge, lat, lon, bearing);
        }
    }

    pub fn draw_route(&self, bridge: &dyn PlatformBridge, geojson: String) {
        bridge.draw_route(geojson);
    }

    pub fn clear_route(&self, bridge: &dyn PlatformBridge) {
        bridge.draw_route(r#"{"type":"FeatureCollection","features":[]}"#.to_string());
    }

    pub fn set_banner(&self, bridge: &dyn PlatformBridge, text: String) {
        bridge.set_banner(text);
    }
}
