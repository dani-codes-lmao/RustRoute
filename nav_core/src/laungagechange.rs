#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageOption {
    pub code: String,
    pub label: String,
}

pub fn available_languages() -> Vec<LanguageOption> {
    let entries = [
        ("auto", "Auto (Detect from GPS)"),
        ("en-US", "English (US)"),
        ("en-GB", "English (UK)"),
        ("hu-HU", "Magyar (Hungarian)"),
        ("de-DE", "Deutsch (German)"),
        ("de-AT", "Deutsch (Austrian)"),
        ("sk-SK", "Slovenčina (Slovak)"),
        ("cs-CZ", "Čeština (Czech)"),
        ("pl-PL", "Polski (Polish)"),
        ("ro-RO", "Română (Romanian)"),
        ("hr-HR", "Hrvatski (Croatian)"),
        ("sl-SI", "Slovenščina (Slovenian)"),
        ("sr-RS", "Srpski (Serbian)"),
        ("uk-UA", "Українська (Ukrainian)"),
        ("bg-BG", "Български (Bulgarian)"),
        ("fr-FR", "Français (French)"),
        ("fr-CA", "Français (Canadian)"),
        ("es-ES", "Español (Spain)"),
        ("es-MX", "Español (Mexico)"),
        ("it-IT", "Italiano (Italian)"),
        ("pt-PT", "Português (Portugal)"),
        ("pt-BR", "Português (Brazil)"),
        ("nl-NL", "Nederlands (Dutch)"),
        ("sv-SE", "Svenska (Swedish)"),
        ("nb-NO", "Norsk (Norwegian)"),
        ("da-DK", "Dansk (Danish)"),
        ("fi-FI", "Suomi (Finnish)"),
        ("el-GR", "Ελληνικά (Greek)"),
        ("tr-TR", "Türkçe (Turkish)"),
        ("ru-RU", "Русский (Russian)"),
        ("ar-SA", "العربية (Arabic)"),
        ("he-IL", "עברית (Hebrew)"),
        ("hi-IN", "हिन्दी (Hindi)"),
        ("ja-JP", "日本語 (Japanese)"),
        ("ko-KR", "한국어 (Korean)"),
        ("zh-CN", "中文 (Simplified)"),
        ("zh-TW", "中文 (Traditional)"),
        ("vi-VN", "Tiếng Việt (Vietnamese)"),
        ("th-TH", "ไทย (Thai)"),
        ("id-ID", "Bahasa Indonesia"),
    ];

    entries
        .iter()
        .map(|(code, label)| LanguageOption {
            code: (*code).to_string(),
            label: (*label).to_string(),
        })
        .collect()
}

pub fn detect_lang_from_coords(lat: f64, lon: f64) -> Option<&'static str> {
    // Bounding boxes: (min_lat, max_lat, min_lon, max_lon, bcp47_tag)
    const REGIONS: &[(f64, f64, f64, f64, &str)] = &[
        (45.74, 48.59, 16.11, 22.90, "hu-HU"), // Hungary
        (46.37, 49.02, 9.53, 17.16, "de-AT"),  // Austria
        (47.27, 55.06, 5.87, 15.04, "de-DE"),  // Germany
        (47.73, 49.61, 16.83, 22.57, "sk-SK"), // Slovakia
        (48.55, 51.06, 12.09, 18.86, "cs-CZ"), // Czechia
        (49.00, 54.84, 14.12, 24.15, "pl-PL"), // Poland
        (43.62, 48.27, 20.26, 29.72, "ro-RO"), // Romania
        (42.39, 46.55, 13.49, 19.43, "hr-HR"), // Croatia
        (45.42, 46.88, 13.38, 16.61, "sl-SI"), // Slovenia
        (42.23, 46.19, 18.83, 23.01, "sr-RS"), // Serbia
        (44.38, 52.38, 22.14, 40.23, "uk-UA"), // Ukraine
        (36.65, 47.09, 6.63, 18.52, "it-IT"),  // Italy
        (41.33, 51.09, -5.14, 9.56, "fr-FR"),  // France
        (36.00, 43.79, -9.30, 3.33, "es-ES"),  // Spain
        (36.96, 42.15, -9.50, -6.19, "pt-PT"), // Portugal
        (50.75, 53.56, 3.36, 7.23, "nl-NL"),   // Netherlands
        (55.34, 69.06, 11.11, 24.16, "sv-SE"), // Sweden
        (57.96, 71.19, 4.65, 31.08, "nb-NO"),  // Norway
        (54.56, 57.75, 8.07, 15.16, "da-DK"),  // Denmark
        (59.81, 70.09, 20.55, 31.59, "fi-FI"), // Finland
        (34.80, 41.75, 19.37, 28.25, "el-GR"), // Greece
        (35.81, 42.11, 25.67, 44.82, "tr-TR"), // Turkey
        (24.40, 45.55, 122.93, 145.82, "ja-JP"), // Japan
        (33.11, 38.61, 124.61, 131.87, "ko-KR"), // South Korea
    ];

    REGIONS
        .iter()
        .find(|&&(min_lat, max_lat, min_lon, max_lon, _)| {
            lat >= min_lat && lat <= max_lat && lon >= min_lon && lon <= max_lon
        })
        .map(|&(_, _, _, _, lang)| lang)
}

pub fn format_street_with_language(street: &str, lang_code: &str, lat: f64, lon: f64) -> String {
    let escaped = street
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");

    let resolved_lang: Option<&str> = if lang_code == "auto" {
        detect_lang_from_coords(lat, lon)
    } else if lang_code.starts_with("en") {
        None
    } else {
        Some(lang_code)
    };

    match resolved_lang {
        Some(lang) => format!(r#"<lang xml:lang="{}">{}</lang>"#, lang, escaped),
        None => escaped,
    }
}
