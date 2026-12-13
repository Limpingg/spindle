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

/// Hue, saturation and value of a screen colour (sRGB, not linear light),
/// each from 0 to 1.
#[derive(Clone, Copy)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    fn from_rgb(rgb: [u8; 3]) -> Self {
        let [r, g, b] = rgb.map(|channel| f32::from(channel) / 255.0);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let spread = max - min;
        let h = if spread == 0.0 {
            0.0
        } else if max == r {
            ((g - b) / spread).rem_euclid(6.0)
        } else if max == g {
            (b - r) / spread + 2.0
        } else {
            (r - g) / spread + 4.0
        } / 6.0;
        Self {
            h,
            s: if max == 0.0 { 0.0 } else { spread / max },
            v: max,
        }
    }

    fn to_rgb(self) -> [u8; 3] {
        let sector = (self.h.rem_euclid(1.0)) * 6.0;
        let chroma = self.v * self.s;
        let middle = chroma * (1.0 - (sector.rem_euclid(2.0) - 1.0).abs());
        let (r, g, b) = match sector as u32 {
            0 => (chroma, middle, 0.0),
            1 => (middle, chroma, 0.0),
            2 => (0.0, chroma, middle),
            3 => (0.0, middle, chroma),
            4 => (middle, 0.0, chroma),
            _ => (chroma, 0.0, middle),
        };
        let lift = self.v - chroma;
        [r, g, b].map(|channel| ((channel + lift) * 255.0).round().clamp(0.0, 255.0) as u8)
    }
}

/// How light a screen colour is, 0 to 1 (WCAG's relative luminance).
fn light(rgb: [u8; 3]) -> f32 {
    let channel = |value: u8| {
        let value = f32::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
}

/// The file a picture's own colours are written to in the themes folder.
pub const PICTURE_THEME: &str = "My Picture.json";

/// A palette file made from a picture's colours, for the theme that goes
/// with a background picture of the listener's own: the panes take the
/// picture's overall hue, dark and muted so words stay readable, and the
/// accent is its most vivid colour.
pub fn from_picture(bytes: &[u8]) -> Option<String> {
    let picture = image::load_from_memory(bytes).ok()?.thumbnail(64, 64).to_rgb8();
    let pixels: Vec<Hsv> = picture
        .pixels()
        .map(|pixel| Hsv::from_rgb([pixel[0], pixel[1], pixel[2]]))
        .collect();
    if pixels.is_empty() {
        return None;
    }
    // Hues in twelve bins. The base is the hue covering the most of the
    // picture; the accent the bin with the most vivid colour in it,
    // counted by saturation and brightness so a small bright subject wins
    // over a large dull ground.
    let mut cover = [0.0f32; 12];
    let mut vivid = [(0.0f32, 0.0f32, 0.0f32, 0.0f32); 12];
    let mut saturation = 0.0;
    for colour in &pixels {
        let bin = ((colour.h * 12.0) as usize).min(11);
        // A grey pixel has no hue worth counting.
        let weight = colour.s.max(0.05);
        cover[bin] += weight;
        saturation += colour.s;
        let punch = colour.s * colour.s * colour.v;
        let entry = &mut vivid[bin];
        entry.0 += punch;
        entry.1 += colour.h * punch;
        entry.2 += colour.s * punch;
        entry.3 += colour.v * punch;
    }
    let saturation = saturation / pixels.len() as f32;
    let base_bin = (0..12).max_by(|a, b| cover[*a].total_cmp(&cover[*b]))?;
    let base_hue = (base_bin as f32 + 0.5) / 12.0;
    // The accent comes from another part of the wheel when the picture
    // has one, so it stands out from the panes.
    let accent_bin = (0..12)
        .filter(|bin| {
            let apart = (*bin as i32 - base_bin as i32).rem_euclid(12);
            apart.min(12 - apart) >= 2
        })
        .max_by(|a, b| vivid[*a].0.total_cmp(&vivid[*b].0))
        .filter(|bin| vivid[*bin].0 > vivid[base_bin].0 * 0.05 && vivid[*bin].0 > 0.5)
        .unwrap_or(base_bin);
    let (punch, hue, _, _) = vivid[accent_bin];
    let accent_hue = if punch > 0.0 { hue / punch } else { base_hue };
    // A grey picture gets grey panes and a white accent.
    let grey = saturation < 0.06;
    Some(palette_text(base_hue, saturation, grey, (punch > 0.0).then_some(accent_hue)))
}

/// A palette made from a cover's colours as `images::art_palette` reads
/// them (the cover's main colour first), for the theme that follows the
/// song playing: the panes take the main hue, the accent the cover's next
/// hue, or the main one again on a cover of one colour. `None` for a cover
/// with no colours read.
pub fn from_colours(colours: &[[u8; 3]]) -> Option<crate::theme::Palette> {
    let mut hues = colours
        .iter()
        .filter(|colour| crate::images::has_hue(**colour))
        .map(|colour| Hsv::from_rgb(*colour));
    let text = match hues.next() {
        Some(base) => {
            let accent = hues.next().unwrap_or(base);
            palette_text(base.h, base.s, false, Some(accent.h))
        }
        // A black and white cover: grey panes, a white accent.
        None if !colours.is_empty() => palette_text(0.0, 0.0, true, None),
        None => return None,
    };
    fastframe_theme::parse_palette(&text).ok()
}

/// The palette file for dark panes of `base_hue` (muted from `saturation`,
/// grey when `grey`) with an accent of `accent_hue`, white without one.
fn palette_text(base_hue: f32, saturation: f32, grey: bool, accent_hue: Option<f32>) -> String {
    let pane = |value: f32| {
        let s = if grey { 0.0 } else { saturation.clamp(0.18, 0.42) };
        Hsv { h: base_hue, s, v: value }
    };
    let ink = |s: f32, value: f32| Hsv { h: base_hue, s: if grey { 0.0 } else { s }, v: value };
    let accent = |s: f32, value: f32| match accent_hue {
        Some(hue) if !grey => Hsv { h: hue, s, v: value },
        _ => Hsv { h: 0.0, s: 0.0, v: value },
    };
    // A deep blue or violet at full strength is too dark to read on dark
    // panes or to carry a dark glyph: it pales until it is bright enough.
    let bright = |mut s: f32, value: f32| {
        while s > 0.0 && light(accent(s, value).to_rgb()) < 0.32 {
            s -= 0.05;
        }
        accent(s.max(0.0), value)
    };
    let hex = |colour: Hsv| {
        let [r, g, b] = colour.to_rgb();
        format!("#{r:02x}{g:02x}{b:02x}")
    };
    let colours = [
        ("window", hex(pane(0.17))),
        ("panel", hex(pane(0.20))),
        ("surface", hex(pane(0.26))),
        ("surface_hover", hex(pane(0.32))),
        ("surface_active", hex(pane(0.38))),
        ("outline", hex(ink(0.20, 0.66))),
        ("text", hex(ink(0.06, 0.98))),
        ("secondary", hex(ink(0.10, 0.84))),
        ("dim", hex(ink(0.12, 0.74))),
        ("accent", hex(bright(0.80, 0.97))),
        ("accent_hover", hex(bright(0.60, 1.0))),
        ("on_accent", hex(accent(0.60, 0.10))),
    ];
    let fields: Vec<String> = colours
        .iter()
        .map(|(name, value)| format!("    \"{name}\": \"{value}\""))
        .collect();
    let tint = format!("{}88", hex(pane(0.34)));
    format!(
        "{{\n  \"base\": \"dark\",\n  \"colors\": {{\n{},\n    \"tint\": \"{tint}\"\n  }}\n}}\n",
        fields.join(",\n")
    )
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
            // Only those few files are read at each start.
            if !OLD.iter().any(|(old, _)| old == name) {
                continue;
            }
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

    /// A picture of one flat colour with a block of another, as PNG bytes.
    fn picture(ground: [u8; 3], subject: [u8; 3]) -> Vec<u8> {
        let mut image = image::RgbImage::from_pixel(60, 60, image::Rgb(ground));
        for x in 20..40 {
            for y in 20..50 {
                image.put_pixel(x, y, image::Rgb(subject));
            }
        }
        let mut bytes = std::io::Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn a_pictures_theme_takes_its_ground_for_the_panes_and_its_subject_for_the_accent() {
        // Plum ground, yellow subject.
        let text = from_picture(&picture([0x4e, 0x38, 0x4b], [0xf7, 0xc5, 0x18])).unwrap();
        let palette = fastframe_theme::parse_palette::<crate::theme::Palette>(&text).unwrap();
        let hue = |colour: egui::Color32| Hsv::from_rgb([colour.r(), colour.g(), colour.b()]).h;
        assert!((0.75..0.95).contains(&hue(palette.window)), "plum panes: {text}");
        assert!((0.10..0.18).contains(&hue(palette.accent)), "a yellow accent: {text}");
        for (what, colour, least) in [
            ("text", palette.text, 7.0),
            ("secondary", palette.secondary, 4.5),
            ("dim", palette.dim, 4.5),
        ] {
            for ground in [palette.window, palette.panel, palette.surface] {
                assert!(contrast(colour, ground) >= least, "{what} on the panes: {text}");
            }
        }
        assert!(contrast(palette.on_accent, palette.accent) >= 4.5);
    }

    #[test]
    fn a_grey_picture_and_any_vivid_one_still_read() {
        for (ground, subject) in [
            ([0x80, 0x80, 0x80], [0x20, 0x20, 0x20]),
            ([0xff, 0x00, 0x00], [0x00, 0xff, 0x00]),
            ([0x00, 0x00, 0xff], [0xff, 0xff, 0xff]),
            ([0xff, 0xff, 0x00], [0xff, 0xff, 0x00]),
        ] {
            let text = from_picture(&picture(ground, subject)).unwrap();
            let palette = fastframe_theme::parse_palette::<crate::theme::Palette>(&text).unwrap();
            for ground in [palette.window, palette.panel, palette.surface] {
                assert!(contrast(palette.text, ground) >= 7.0, "{text}");
                assert!(contrast(palette.dim, ground) >= 4.5, "{text}");
            }
            assert!(contrast(palette.on_accent, palette.accent) >= 4.5, "{text}");
        }
        assert!(from_picture(b"not a picture").is_none());
    }

    #[test]
    fn a_covers_colours_make_a_theme_that_reads() {
        let hue = |colour: egui::Color32| Hsv::from_rgb([colour.r(), colour.g(), colour.b()]).h;
        // A blue cover with an orange second colour.
        let palette = from_colours(&[[0x20, 0x50, 0xc0], [0xf0, 0x80, 0x10]]).unwrap();
        assert!(palette.dark);
        assert!((0.55..0.70).contains(&hue(palette.window)), "blue panes");
        assert!((0.02..0.14).contains(&hue(palette.accent)), "an orange accent");
        assert!(from_colours(&[]).is_none());
        for colours in [
            vec![[0x20, 0x50, 0xc0], [0xf0, 0x80, 0x10]],
            vec![[0x10, 0x10, 0xf0]],
            vec![[0xff, 0xff, 0x00], [0xff, 0x00, 0xff], [0x00, 0xff, 0xff]],
            vec![[0x80, 0x80, 0x80]],
            vec![[0x10, 0x10, 0x10], [0xe0, 0x20, 0x20]],
        ] {
            let palette = from_colours(&colours).unwrap();
            for ground in [palette.window, palette.panel, palette.surface] {
                assert!(contrast(palette.text, ground) >= 7.0, "{colours:?}");
                assert!(contrast(palette.secondary, ground) >= 4.5, "{colours:?}");
                assert!(contrast(palette.dim, ground) >= 4.5, "{colours:?}");
            }
            assert!(contrast(palette.on_accent, palette.accent) >= 4.5, "{colours:?}");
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
