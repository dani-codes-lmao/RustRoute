use std::sync::Mutex;
use crate::PlatformBridge;

pub struct VoiceSpeaker {
    last_spoken: Mutex<String>,
}

impl VoiceSpeaker {
    pub fn new() -> Self {
        Self {
            last_spoken: Mutex::new(String::new()),
        }
    }

    pub fn speak(&self, bridge: &dyn PlatformBridge, text: &str) {
        let mut last = self.last_spoken.lock().unwrap();
        if *last != text {
            *last = text.to_string();
            drop(last);
            bridge.speak(text.to_string());
        }
    }

    pub fn reset(&self) {
        self.last_spoken.lock().unwrap().clear();
    }
}
