use std::sync::Mutex;
use crate::laungagechange::{available_languages, LanguageOption};

pub struct SettingsState {
    is_open: Mutex<bool>,
    selected_lang: Mutex<String>,
}

impl SettingsState {
    pub fn new() -> Self {
        Self {
            is_open: Mutex::new(false),
            selected_lang: Mutex::new("auto".to_string()),
        }
    }

    pub fn toggle_open(&self) -> bool {
        let mut open = self.is_open.lock().unwrap();
        *open = !*open;
        *open
    }

    pub fn set_open(&self, open_val: bool) {
        *self.is_open.lock().unwrap() = open_val;
    }

    pub fn is_open(&self) -> bool {
        *self.is_open.lock().unwrap()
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
}
