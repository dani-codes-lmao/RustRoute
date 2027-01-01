pub fn detect_lang_from_coords(lat: f64, lon: f64) -> &'static str {
    const REGIONS: &[(f64, f64, f64, f64, &str)] = &[
        (45.74, 48.59, 16.11, 22.90, "hu-HU"),
        (46.37, 49.02, 9.53, 17.16, "de-AT"),
        (47.27, 55.06, 5.87, 15.04, "de-DE"),
        (47.73, 49.61, 16.83, 22.57, "sk-SK"),
        (48.55, 51.06, 12.09, 18.86, "cs-CZ"),
        (49.00, 54.84, 14.12, 24.15, "pl-PL"),
        (43.62, 48.27, 20.26, 29.72, "ro-RO"),
        (42.39, 46.55, 13.49, 19.43, "hr-HR"),
        (36.65, 47.09, 6.63, 18.52, "it-IT"),
        (41.33, 51.09, -5.14, 9.56, "fr-FR"),
        (36.00, 43.79, -9.30, 3.33, "es-ES"),
    ];

    REGIONS
        .iter()
        .find(|&&(min_lat, max_lat, min_lon, max_lon, _)| {
            lat >= min_lat && lat <= max_lat && lon >= min_lon && lon <= max_lon
        })
        .map(|&(_, _, _, _, lang)| lang)
        .unwrap_or("en-US")
}

pub fn resolve_lang<'a>(lang_code: &'a str, lat: f64, lon: f64) -> &'a str {
    if lang_code == "auto" {
        detect_lang_from_coords(lat, lon)
    } else {
        lang_code
    }
}
