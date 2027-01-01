pub fn translate_maneuver(m_type: &str, modifier: &str, street: &str, lang: &str) -> String {
    let base = &lang[..lang.len().min(2)];
    let is_default_road = street.is_empty();

    match base {
        "hu" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Megérkeztél az úti célhoz",
                ("roundabout" | "rotary", _) => "Hajts be a körforgalomba",
                (_, "left") => "Fordulj balra",
                (_, "sharp left") => "Fordulj élesen balra",
                (_, "slight left") => "Tarts enyhén balra",
                (_, "right") => "Fordulj jobbra",
                (_, "sharp right") => "Fordulj élesen jobbra",
                (_, "slight right") => "Tarts enyhén jobbra",
                (_, "uturn") => "Fordulj vissza",
                _ => "Haladj tovább egyenesen",
            };
            if m_type == "arrive" {
                action.to_string()
            } else if is_default_road {
                format!("{} az úton", action)
            } else {
                format!("{} itt: {}", action, street)
            }
        }
        "de" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Sie haben Ihr Ziel erreicht",
                ("roundabout" | "rotary", _) => "In den Kreisverkehr einfahren",
                (_, "left" | "sharp left") => "Links abbiegen",
                (_, "slight left") => "Leicht links halten",
                (_, "right" | "sharp right") => "Rechts abbiegen",
                (_, "slight right") => "Leicht rechts halten",
                (_, "uturn") => "Bitte wenden",
                _ => "Geradeaus weiterfahren",
            };
            if m_type == "arrive" || is_default_road {
                action.to_string()
            } else {
                format!("{} auf {}", action, street)
            }
        }
        "sk" | "cs" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Dorazili ste do cieľa",
                (_, "left" | "sharp left" | "slight left") => "Odbočte vľavo",
                (_, "right" | "sharp right" | "slight right") => "Odbočte vpravo",
                (_, "uturn") => "Otočte sa",
                _ => "Pokračujte rovno",
            };
            if m_type == "arrive" || is_default_road {
                action.to_string()
            } else {
                format!("{} na {}", action, street)
            }
        }
        "ro" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Ați ajuns la destinație",
                (_, "left" | "sharp left" | "slight left") => "Virați la stânga",
                (_, "right" | "sharp right" | "slight right") => "Virați la dreapta",
                _ => "Continuați înainte",
            };
            if m_type == "arrive" || is_default_road {
                action.to_string()
            } else {
                format!("{} pe {}", action, street)
            }
        }
        "hr" | "sr" | "sl" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Stigli ste na odredište",
                (_, "left" | "sharp left" | "slight left") => "Skrenite lijevo",
                (_, "right" | "sharp right" | "slight right") => "Skrenite desno",
                _ => "Nastavite ravno",
            };
            if m_type == "arrive" || is_default_road {
                action.to_string()
            } else {
                format!("{} u {}", action, street)
            }
        }
        "fr" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Vous êtes arrivé à destination",
                (_, "left" | "sharp left" | "slight left") => "Tournez à gauche",
                (_, "right" | "sharp right" | "slight right") => "Tournez à droite",
                _ => "Continuez tout droit",
            };
            if m_type == "arrive" || is_default_road {
                action.to_string()
            } else {
                format!("{} sur {}", action, street)
            }
        }
        "es" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Has llegado a tu destino",
                (_, "left" | "sharp left" | "slight left") => "Gira a la izquierda",
                (_, "right" | "sharp right" | "slight right") => "Gira a la derecha",
                _ => "Continúa recto",
            };
            if m_type == "arrive" || is_default_road {
                action.to_string()
            } else {
                format!("{} hacia {}", action, street)
            }
        }
        "it" => {
            let action = match (m_type, modifier) {
                ("arrive", _) => "Sei arrivato a destinazione",
                (_, "left" | "sharp left" | "slight left") => "Gira a sinistra",
                (_, "right" | "sharp right" | "slight right") => "Gira a destra",
                _ => "Continua dritto",
            };
            if m_type == "arrive" || is_default_road {
                action.to_string()
            } else {
                format!("{} su {}", action, street)
            }
        }
        _ => {
            let road_name = if is_default_road { "the road" } else { street };
            format!("{} {} onto {}", m_type, modifier, road_name).replace("  ", " ")
        }
    }
}

pub fn format_phrase(
    kind: &str,
    dist: &str,
    inst: &str,
    next_dist: &str,
    next_inst: &str,
    lang: &str,
) -> String {
    let base = &lang[..lang.len().min(2)];
    let sentence = match (base, kind) {
        ("hu", "ready") => format!("Útvonal kész. {} múlva: {}", dist, inst),
        ("hu", "in") => format!("{} múlva: {}", dist, inst),
        ("hu", "now_then") => format!("Most: {}. Utána {} múlva: {}", inst, next_dist, next_inst),
        ("hu", "arrived") => "Megérkeztél az úti célhoz.".to_string(),
        ("hu", "reroute") => "Letértél az útvonalról. Újratervezés.".to_string(),

        ("de", "ready") => format!("Route bereit. In {}, {}", dist, inst),
        ("de", "in") => format!("In {}, {}", dist, inst),
        ("de", "now_then") => format!("Jetzt {}. Dann in {}, {}", inst, next_dist, next_inst),
        ("de", "arrived") => "Sie haben Ihr Ziel erreicht.".to_string(),
        ("de", "reroute") => "Route verlassen. Neuberechnung.".to_string(),

        ("sk" | "cs", "ready") => format!("Trasa pripravená. Za {}, {}", dist, inst),
        ("sk" | "cs", "in") => format!("Za {}, {}", dist, inst),
        ("sk" | "cs", "now_then") => format!("Teraz {}. Potom za {}, {}", inst, next_dist, next_inst),
        ("sk" | "cs", "arrived") => "Dorazili ste do cieľa.".to_string(),
        ("sk" | "cs", "reroute") => "Mimo trasy. Prepočítavam.".to_string(),

        ("fr", "ready") => format!("Itinéraire prêt. Dans {}, {}", dist, inst),
        ("fr", "in") => format!("Dans {}, {}", dist, inst),
        ("fr", "now_then") => format!("Maintenant {}. Puis dans {}, {}", inst, next_dist, next_inst),
        ("fr", "arrived") => "Vous êtes arrivé à destination.".to_string(),
        ("fr", "reroute") => "Hors itinéraire. Recalcul.".to_string(),

        ("es", "ready") => format!("Ruta lista. En {}, {}", dist, inst),
        ("es", "in") => format!("En {}, {}", dist, inst),
        ("es", "now_then") => format!("Ahora {}. Luego en {}, {}", inst, next_dist, next_inst),
        ("es", "arrived") => "Has llegado a tu destino.".to_string(),
        ("es", "reroute") => "Fuera de ruta. Recalculando.".to_string(),

        ("it", "ready") => format!("Percorso pronto. Tra {}, {}", dist, inst),
        ("it", "in") => format!("Tra {}, {}", dist, inst),
        ("it", "now_then") => format!("Ora {}. Poi tra {}, {}", inst, next_dist, next_inst),
        ("it", "arrived") => "Sei arrivato a destinazione.".to_string(),
        ("it", "reroute") => "Fuori percorso. Ricalcolo.".to_string(),

        (_, "ready") => format!("Route ready. In {}, {}", dist, inst),
        (_, "in") => format!("In {}, {}", dist, inst),
        (_, "now_then") => format!("Now, {}. Then in {}, {}", inst, next_dist, next_inst),
        (_, "arrived") => "You have arrived at your destination.".to_string(),
        (_, "reroute") => "Off route. Rerouting.".to_string(),
        _ => inst.to_string(),
    };

    if lang.starts_with("en") {
        sentence
    } else {
        format!("||{}||{}", lang, sentence)
    }
}
