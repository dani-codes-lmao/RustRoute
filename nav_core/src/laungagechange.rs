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

pub fn format_street_with_language(street: &str, lang_code: &str) -> String {
    let escaped = street
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");

    if lang_code == "auto" || lang_code.starts_with("en") {
        escaped
    } else {
        format!(r#"<lang xml:lang="{}">{}</lang>"#, lang_code, escaped)
    }
}
