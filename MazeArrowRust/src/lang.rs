//! Langue de l'interface : français ou anglais. Par défaut celle de Windows (français si Windows
//! est en français, anglais sinon) ; les options permettent d'en imposer une.
//!
//! Les textes sont écrits sur place, dans les deux langues : `t("Fermer", "Close")`. Les noms qui
//! viennent du moteur (difficultés, rythmes, silhouettes) restent en français dans `game.rs`, dont
//! dépendent les rapports de contrôle, et passent par `name` au moment de l'affichage.

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// Applique le réglage `Language` : "fr", "en", ou autre chose pour suivre Windows.
pub fn apply(setting: &str) {
    let english = match setting {
        "fr" => false,
        "en" => true,
        _ => !crate::win::system_is_french(),
    };
    ENGLISH.store(english, Ordering::Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// Le texte dans la langue en cours.
pub fn t(fr: &'static str, en: &'static str) -> &'static str {
    if english() { en } else { fr }
}

/// Nom venu du moteur (difficulté, rythme, silhouette), dans la langue en cours.
pub fn name(fr: &'static str) -> &'static str {
    if !english() {
        return fr;
    }
    match fr {
        "Progressive" => "Progressive",
        "Facile" => "Easy",
        "Moyen" => "Medium",
        "Difficile" => "Hard",
        "Expert" => "Expert",
        "Lente" => "Slow",
        "Normale" => "Normal",
        "Rapide" => "Fast",
        "Tutoriel" => "Tutorial",
        "Défi du jour" => "Daily challenge",
        "Rectangle" => "Rectangle",
        "Cœur" => "Heart",
        "Disque" => "Disc",
        "Maison" => "House",
        "Étoile" => "Star",
        "Chat" => "Cat",
        "Losange" => "Diamond",
        "Sapin" => "Fir tree",
        "Poisson" => "Fish",
        "Lune" => "Moon",
        "Champignon" => "Mushroom",
        "Anneau" => "Ring",
        "Croix" => "Cross",
        "Hexagone" => "Hexagon",
        "Papillon" => "Butterfly",
        "Goutte" => "Drop",
        "Couronne" => "Crown",
        "Trèfle" => "Clover",
        "Éclair" => "Lightning",
        "Flèche" => "Arrow",
        other => other,
    }
}
