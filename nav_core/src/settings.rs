use std::sync::Mutex;
use crate::laungagechange::{available_languages, LanguageOption};

pub struct SettingsState {
    is_open: Mutex<bool>,
    selected_lang: Mutex<String>,
    travel_mode: Mutex<String>,
    avoid_tolls: Mutex<bool>,
}

impl SettingsState {
    pub fn new() -> Self {
        Self {
            is_open: Mutex::new(false),
            selected_lang: Mutex::new("auto".to_string()),
            travel_mode: Mutex::new("driving".to_string()),
            avoid_tolls: Mutex::new(false),
        }
    }

    pub fn toggle_open(&self) -> bool {
        let mut open = self.is_open.lock().unwrap();
        *open = !*open;
        *open
    }

    pub fn set_language(&self, code: String) {
        let valid = available_languages().iter().any(|l| l.code == code);
        if valid {
            *self.selected_lang.lock().unwrap() = code;
        }
    }

    pub fn get_language(&self) -> String {
        self.selected_lang.lock().unwrap().clone()
    }

    pub fn get_languages(&self) -> Vec<LanguageOption> {
        available_languages()
    }

    pub fn set_travel_mode(&self, mode: String) {
        if matches!(mode.as_str(), "driving" | "bike" | "foot") {
            *self.travel_mode.lock().unwrap() = mode;
        }
    }

    pub fn get_travel_mode(&self) -> String {
        self.travel_mode.lock().unwrap().clone()
    }

    pub fn set_avoid_tolls(&self, avoid: bool) {
        *self.avoid_tolls.lock().unwrap() = avoid;
    }

    pub fn get_avoid_tolls(&self) -> bool {
        *self.avoid_tolls.lock().unwrap()
    }
}
