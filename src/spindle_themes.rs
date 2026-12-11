//! Spindle: its own themes, shipped as palette files beside the shared ones.
//!
//! [`install`] writes each into the themes folder the first time it runs,
//! where the theme picker lists every file. From then on a file is the
//! listener's: never rewritten, and a deleted one stays deleted. A theme
//! added in a later version is written once when it arrives.

use std::collections::BTreeSet;
use std::path::Path;

/// The file in the themes folder that lists Spindle's themes already
/// written there, one filename per line.
const INSTALLED: &str = ".installed-spindle-themes";

/// Every theme: its filename and its JSON.
pub const FILES: &[(&str, &str)] = &[
    ("Blackout.json", include_str!("../assets/themes/Blackout.json")),
    ("Midnight.json", include_str!("../assets/themes/Midnight.json")),
    ("Neon.json", include_str!("../assets/themes/Neon.json")),
    ("Sunset.json", include_str!("../assets/themes/Sunset.json")),
    ("Crimson.json", include_str!("../assets/themes/Crimson.json")),
    ("Ocean.json", include_str!("../assets/themes/Ocean.json")),
    ("Gold.json", include_str!("../assets/themes/Gold.json")),
    ("Mono.json", include_str!("../assets/themes/Mono.json")),
    ("Daylight.json", include_str!("../assets/themes/Daylight.json")),
    ("Sakura.json", include_str!("../assets/themes/Sakura.json")),
    // Named for the records whose covers they borrow their colours from.
    ("Nitrous.json", include_str!("../assets/themes/Nitrous.json")),
    ("Igor.json", include_str!("../assets/themes/Igor.json")),
    ("Call Me If You Get Lost.json", include_str!("../assets/themes/Call Me If You Get Lost.json")),
    ("Flower Boy.json", include_str!("../assets/themes/Flower Boy.json")),
    (
        "Pompeii Utility.json",
        include_str!("../assets/themes/Pompeii Utility.json"),
    ),
    (
        "Oh Yeah.json",
        include_str!("../assets/themes/Oh Yeah.json"),
    ),
    (
        "Melt.json",
        include_str!("../assets/themes/Melt.json"),
    ),
    (
        "Gap Year.json",
        include_str!("../assets/themes/Gap Year.json"),
    ),
    (
        "Liim Lasalle Loves You.json",
        include_str!("../assets/themes/Liim Lasalle Loves You.json"),
    ),
    (
        "The Melodic Blue.json",
        include_str!("../assets/themes/The Melodic Blue.json"),
    ),
    (
        "Samara Cyn.json",
        include_str!("../assets/themes/Samara Cyn.json"),
    ),
    (
        "Charm.json",
        include_str!("../assets/themes/Charm.json"),
    ),
    // Plum, yellow and cream, from a picture Nick sent.
    ("Homer.json", include_str!("../assets/themes/Homer.json")),
];

/// Earlier colours of a theme: a file still holding them was never touched
/// by the listener, so [`install`] writes the newer colours over it.
const OLD: &[(&str, &str)] = &[
    ("Nitrous.json", include_str!("../assets/themes/old/Nitrous-1.json")),
    (
        "Pompeii Utility.json",
        include_str!("../assets/themes/old/Pompeii Utility-1.json"),
    ),
];

/// The theme called `name` ("Midnight"), read into Spindle's palette.
pub fn find(name: &str) -> Option<crate::theme::CustomTheme> {
    let (filename, text) = FILES
        .iter()
        .find(|(filename, _)| {
            // "flower-boy" in a demo flag is "Flower Boy" here.
            fastframe_theme::display_name(filename)
                .replace(' ', "-")
                .eq_ignore_ascii_case(&name.replace(' ', "-"))
        })?;
    Some(crate::theme::CustomTheme {
        filename: (*filename).to_owned(),
        palette: fastframe_theme::parse_palette(text).ok()?,
    })
}

/// Writes the themes not yet recorded into `directory`, unless a file
/// already has the name.
pub fn install(directory: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let record = directory.join(INSTALLED);
    let mut installed: BTreeSet<String> = std::fs::read_to_string(&record)
        .map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default();
    let before = installed.len();
    for (name, contents) in FILES {
        if installed.contains(*name) {
            // Colours that changed since reach a file left as it was written.
            let path = directory.join(name);
            let untouched = std::fs::read_to_string(&path).is_ok_and(|text| {
                OLD.iter().any(|(old, was)| old == name && text == *was)
            });
            if untouched {
                std::fs::write(&path, contents)?;
            }
            continue;
        }
        let path = directory.join(name);
        if !path.exists() {
            std::fs::write(&path, contents)?;
        }
        installed.insert((*name).to_owned());
    }
    if installed.len() != before {
        let lines: Vec<&str> = installed.iter().map(String::as_str).collect();
        std::fs::write(&record, lines.join("\n") + "\n")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: egui::Color32) -> f32 {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }

    fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_theme_reads_and_its_text_stands_out() {
        for (filename, _) in FILES {
            let name = fastframe_theme::display_name(filename);
            let palette = find(name).unwrap_or_else(|| panic!("{name} does not read")).palette;
            for (what, color, least) in [
                ("text", palette.text, 7.0),
                ("secondary", palette.secondary, 4.5),
                ("dim", palette.dim, 4.5),
            ] {
                for ground in [palette.window, palette.panel, palette.surface] {
                    let got = contrast(color, ground);
                    assert!(got >= least, "{name}: {what} is {got:.1}:1");
                }
            }
            assert!(
                contrast(palette.on_accent, palette.accent) >= 4.5,
                "{name}: the glyph on the accent"
            );
        }
    }

    #[test]
    fn newer_colours_reach_an_untouched_file_and_spare_an_edited_one() {
        let folder = std::env::temp_dir().join(format!("spindle-themes-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        install(&folder).unwrap();
        let nitrous = folder.join("Nitrous.json");
        let pompeii = folder.join("Pompeii Utility.json");
        std::fs::write(&nitrous, OLD[0].1).unwrap();
        std::fs::write(&pompeii, "{ \"mine\": true }").unwrap();
        install(&folder).unwrap();
        assert_ne!(std::fs::read_to_string(&nitrous).unwrap(), OLD[0].1);
        assert_eq!(std::fs::read_to_string(&pompeii).unwrap(), "{ \"mine\": true }");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_theme_is_written_once_and_a_deleted_one_stays_deleted() {
        let folder = std::env::temp_dir().join(format!("spindle-themes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        install(&folder).unwrap();
        let midnight = folder.join("Midnight.json");
        assert!(midnight.exists());
        std::fs::remove_file(&midnight).unwrap();
        install(&folder).unwrap();
        assert!(!midnight.exists());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
