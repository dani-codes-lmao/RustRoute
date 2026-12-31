use std::sync::{Mutex, OnceLock};
use country_geocoder::CountryGeocoder;
use geo::Point;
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

pub fn lang_tag_for_coords(lat: f64, lon: f64) -> Option<&'static str> {
    static GEOCODER: OnceLock<CountryGeocoder> = OnceLock::new();
    let geocoder = GEOCODER.get_or_init(CountryGeocoder::new);
    let iso_a2 = geocoder.iso_a2(Point::new(lon, lat))?;

    match iso_a2 {
        "HU" => Some("hu-HU"),
        "AT" | "DE" | "CH" | "LI" => Some("de-DE"),
        "SK" => Some("sk-SK"),
        "CZ" => Some("cs-CZ"),
        "PL" => Some("pl-PL"),
        "RO" => Some("ro-RO"),
        "HR" => Some("hr-HR"),
        "SI" => Some("sl-SI"),
        "RS" => Some("sr-RS"),
        "UA" => Some("uk-UA"),
        "IT" => Some("it-IT"),
        "FR" | "BE" => Some("fr-FR"),
        "ES" => Some("es-ES"),
        "PT" => Some("pt-PT"),
        "NL" => Some("nl-NL"),
        "SE" => Some("sv-SE"),
        "NO" => Some("nb-NO"),
        "DK" => Some("da-DK"),
        "FI" => Some("fi-FI"),
        "GR" => Some("el-GR"),
        "TR" => Some("tr-TR"),
        "JP" => Some("ja-JP"),
        "KR" => Some("ko-KR"),
        _ => None, // English-speaking or fallback to default Locale.US
    }
}

pub fn escape_ssml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn format_ssml_street(street: &str, lat: f64, lon: f64) -> String {
    let escaped = escape_ssml(street);
    match lang_tag_for_coords(lat, lon) {
        Some(lang) => format!(r#"<lang xml:lang="{}">{}</lang>"#, lang, escaped),
        None => escaped,
    }
}
