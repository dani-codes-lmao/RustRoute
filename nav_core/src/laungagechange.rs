pub use crate::lang_detect::{detect_lang_from_coords, resolve_lang};
pub use crate::lang_phrases::{format_phrase, translate_maneuver};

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
        ("es-ES", "Español (Spain)"),
        ("it-IT", "Italiano (Italian)"),
        ("pt-PT", "Português (Portugal)"),
        ("nl-NL", "Nederlands (Dutch)"),
        ("sv-SE", "Svenska (Swedish)"),
        ("nb-NO", "Norsk (Norwegian)"),
        ("da-DK", "Dansk (Danish)"),
        ("fi-FI", "Suomi (Finnish)"),
        ("el-GR", "Ελληνικά (Greek)"),
        ("tr-TR", "Türkçe (Turkish)"),
        ("ru-RU", "Русский (Russian)"),
        ("ja-JP", "日本語 (Japanese)"),
        ("ko-KR", "한국어 (Korean)"),
        ("zh-CN", "中文 (Simplified)"),
    ];

    entries
        .iter()
        .map(|(code, label)| LanguageOption {
            code: (*code).to_string(),
            label: (*label).to_string(),
        })
        .collect()
}
