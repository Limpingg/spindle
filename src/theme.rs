//! Shared palette, typography, icons, and base widgets.
//!
//! Inter provides real font weights, and Lucide provides a consistent icon set.
//! All colors use [`Palette`] so light, dark, and album-art-tinted themes stay
//! consistent.

use crate::i18n::{Locale, gettext};
use egui::{Color32, CornerRadius, Rect, Response, Sense, Stroke, Vec2};
use std::borrow::Cow;

/// A palette file from the themes directory.
pub type CustomTheme = fastframe_theme::CustomTheme<Palette>;
/// The palette files, and the Omarchy palette where the desktop has one.
pub type Catalog = fastframe_theme::Catalog<Palette>;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Palette {
    pub dark: bool,
    pub window: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub outline: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub overlay: Color32,
    pub shadow: Color32,
    /// The colour a page's header fades from when album art does not tint
    /// it; its alpha is the strength. Transparent leaves the plain window.
    #[serde(default)]
    pub tint: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            dark: true,
            window: Color32::from_rgb(0x0f, 0x11, 0x14),
            panel: Color32::from_rgb(0x15, 0x18, 0x1c),
            surface: Color32::from_rgb(0x1d, 0x21, 0x27),
            surface_hover: Color32::from_rgb(0x26, 0x2b, 0x33),
            surface_active: Color32::from_rgb(0x2f, 0x35, 0x3f),
            // Spindle: 3:1 against the page, so card edges and the off
            // toggle track read as controls (#2a3038 was 1.4:1).
            outline: Color32::from_rgb(0x6b, 0x73, 0x7e),
            text: Color32::from_rgb(0xf2, 0xf4, 0xf6),
            secondary: Color32::from_rgb(0xa9, 0xb1, 0xbc),
            // Spindle: 4.5:1 on surfaces for small text (was #6e7784).
            dim: Color32::from_rgb(0x84, 0x8d, 0x99),
            accent: Color32::from_rgb(0x1e, 0xd7, 0x60),
            accent_hover: Color32::from_rgb(0x3c, 0xe8, 0x7a),
            on_accent: Color32::from_rgb(0x0a, 0x14, 0x0e),
            danger: Color32::from_rgb(0xf5, 0x71, 0x7f),
            warning: Color32::from_rgb(0xf2, 0xb8, 0x5c),
            overlay: Color32::from_rgb(0x22, 0x27, 0x2e),
            shadow: Color32::from_black_alpha(140),
            tint: Color32::TRANSPARENT,
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            window: Color32::from_rgb(0xf8, 0xf9, 0xfb),
            panel: Color32::from_rgb(0xff, 0xff, 0xff),
            surface: Color32::from_rgb(0xee, 0xf0, 0xf3),
            surface_hover: Color32::from_rgb(0xd8, 0xdd, 0xe4),
            surface_active: Color32::from_rgb(0xd7, 0xdb, 0xe1),
            // Spindle: field and pill edges that show on the pale panes.
            outline: Color32::from_rgb(0x76, 0x7e, 0x88),
            text: Color32::from_rgb(0x14, 0x17, 0x1a),
            secondary: Color32::from_rgb(0x43, 0x4a, 0x54),
            // Spindle: green that reads as text on white (5:1); #15a64a was 3:1.
            dim: Color32::from_rgb(0x5c, 0x64, 0x70),
            accent: Color32::from_rgb(0x11, 0x6b, 0x34),
            accent_hover: Color32::from_rgb(0x0d, 0x5c, 0x2c),
            on_accent: Color32::WHITE,
            danger: Color32::from_rgb(0xd6, 0x3b, 0x4c),
            warning: Color32::from_rgb(0xb8, 0x7a, 0x14),
            overlay: Color32::from_rgb(0xff, 0xff, 0xff),
            shadow: Color32::from_black_alpha(50),
            tint: Color32::TRANSPARENT,
        }
    }

    /// Spindle: the dark gap between the window's rounded panes (sidebar,
    /// page, side panels), which the player bar also sits on.
    pub fn gutter(&self) -> Color32 {
        // Spindle: a song's colours reach the gap and the player bar too.
        if let Some(gutter) = SONG_GUTTER.with(std::cell::Cell::get) {
            return gutter;
        }
        if self.dark {
            Color32::from_rgb(0x00, 0x00, 0x00)
        } else {
            Color32::from_rgb(0xd9, 0xdd, 0xe2)
        }
    }

    /// Spindle: the big round play button: the brand green with a dark
    /// glyph on both themes, as Spotify has it.
    pub fn play_button(&self) -> (Color32, Color32, Color32) {
        // A light theme with an accent of its own (Sakura's pink) keeps it.
        if self.dark || self.accent != Self::light().accent {
            (self.accent, self.accent_hover, self.on_accent)
        } else {
            // A deeper green with a white glyph, so the disc holds 3:1
            // against a pale header.
            (
                Color32::from_rgb(0x14, 0x83, 0x3c),
                Color32::from_rgb(0x11, 0x70, 0x33),
                Color32::WHITE,
            )
        }
    }

    /// Spindle: a quiet hairline between parts of a list or panel, under
    /// the 3:1 edge that controls take.
    pub fn rule(&self) -> Color32 {
        // Spindle: a coloured theme's own ink, thinned; the plain dark and
        // light themes keep their greys.
        if self.tinted() {
            let (ground, ink) = (self.card(), self.text);
            let mix = |a: u8, b: u8| ((u16::from(a) * 85 + u16::from(b) * 15) / 100) as u8;
            return Color32::from_rgb(
                mix(ground.r(), ink.r()),
                mix(ground.g(), ink.g()),
                mix(ground.b(), ink.b()),
            );
        }
        if self.dark {
            Color32::from_rgb(0x2e, 0x34, 0x3d)
        } else {
            Color32::from_rgb(0xc9, 0xce, 0xd5)
        }
    }

    /// Whether a theme's window has a colour of its own, unlike Spindle's
    /// plain dark and light ones.
    fn tinted(&self) -> bool {
        let plain = if self.dark { Self::dark() } else { Self::light() };
        self.window != plain.window
    }

    /// Spindle: the fill of a card, between the pane and `surface`, so the
    /// controls on it still stand out. Mixed from the theme's own colours:
    /// a fixed grey sat on Igor's pink and on a song's colours alike.
    pub fn card(&self) -> Color32 {
        if !self.dark {
            return self.surface;
        }
        let (pane, surface) = (self.pane(), self.surface);
        let mix = |a: u8, b: u8| ((u16::from(a) + u16::from(b)) / 2) as u8;
        Color32::from_rgb(
            mix(pane.r(), surface.r()),
            mix(pane.g(), surface.g()),
            mix(pane.b(), surface.b()),
        )
    }

    /// Spindle: the fill of the rounded panes.
    pub fn pane(&self) -> Color32 {
        // A touch under white on the light theme: pure white glared.
        // Spindle: a light theme with a window of its own (Igor's pink)
        // keeps it.
        if self.dark || self.window != Self::light().window {
            self.window
        } else {
            Color32::from_rgb(0xf4, 0xf6, 0xf8)
        }
    }

    /// The hover fill of a disc filled with `text`, such as the play button.
    /// On a dark palette it is `text` a quarter brighter in linear light,
    /// capped at full brightness: the built-in dark text becomes white, and a
    /// theme's own text colour stays its colour (#1426). On a light palette
    /// it is `text` itself.
    pub fn text_hover(&self) -> Color32 {
        if !self.dark {
            return self.text;
        }
        // Premultiplied, so full brightness is the text's own alpha.
        let text = egui::Rgba::from(self.text);
        let brighter = |channel: f32| (channel * 1.25).min(text.a());
        egui::Rgba::from_rgba_premultiplied(
            brighter(text.r()),
            brighter(text.g()),
            brighter(text.b()),
            text.a(),
        )
        .into()
    }

    /// A colour derived from album art, softened so it can sit behind text.
    pub fn tint_from_art(&self, rgb: [u8; 3]) -> Color32 {
        let [r, g, b] = rgb.map(|c| c as f32 / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let lightness = (max + min) / 2.0;
        let target = if self.dark { 0.30 } else { 0.72 };
        let (r, g, b) = if lightness < 0.01 {
            (target, target, target)
        } else {
            let scale = target / lightness;
            (
                (r * scale).min(1.0),
                (g * scale).min(1.0),
                (b * scale).min(1.0),
            )
        };
        // Spindle: a muted wash. Strong colour is pulled toward grey, and
        // the khaki and olive of warm photos most of all, so a header stays
        // in the app's cool family.
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        let grey = (r + g + b) / 3.0;
        let hue = if hi - lo < 1e-3 {
            0.0
        } else if hi == r {
            60.0 * (((g - b) / (hi - lo)).rem_euclid(6.0))
        } else if hi == g {
            60.0 * ((b - r) / (hi - lo) + 2.0)
        } else {
            60.0 * ((r - g) / (hi - lo) + 4.0)
        };
        // Spindle: dull greens (moss, sage) read as olive too; a vivid
        // green keeps its hue.
        let olive = (35.0..=75.0).contains(&hue)
            || ((75.0..=140.0).contains(&hue) && hi - lo < 0.25);
        let cap = if olive { 0.06 } else { 0.18 };
        let keep = if hi - lo > cap { cap / (hi - lo) } else { 1.0 };
        let pull = |c: f32| grey + (c - grey) * keep;
        let (r, g, b) = (pull(r), pull(g), pull(b));
        // Spindle: khaki and olive never survive as a hue: such a cover
        // gives the app's own cool slate at the same lightness.
        let (r, g, b) = if olive && self.dark {
            (grey * 0.9, grey * 0.96, grey * 1.06)
        } else {
            (r, g, b)
        };
        Color32::from_rgb(
            (r.min(1.0) * 255.0) as u8,
            (g.min(1.0) * 255.0) as u8,
            (b.min(1.0) * 255.0) as u8,
        )
    }
}

impl fastframe_theme::Palette for Palette {
    fn base(base: fastframe_theme::Base) -> Self {
        match base {
            fastframe_theme::Base::Dark => Self::dark(),
            fastframe_theme::Base::Light => Self::light(),
        }
    }

    fn set(&mut self, name: &str, color: Color32) -> bool {
        match name {
            "window" => self.window = color,
            "panel" => self.panel = color,
            "surface" => self.surface = color,
            "surface_hover" => self.surface_hover = color,
            "surface_active" => self.surface_active = color,
            "outline" => self.outline = color,
            "text" => self.text = color,
            "secondary" => self.secondary = color,
            "dim" => self.dim = color,
            "accent" => self.accent = color,
            "accent_hover" => self.accent_hover = color,
            "on_accent" => self.on_accent = color,
            "danger" => self.danger = color,
            "warning" => self.warning = color,
            "overlay" => self.overlay = color,
            "shadow" => self.shadow = color,
            "tint" => self.tint = color,
            _ => return false,
        }
        true
    }

    /// Menus, tooltips and dialogs follow a file's window when it leaves
    /// `overlay` out, as Omarchy's template and the shared palettes do:
    /// otherwise they kept Spindle's own blue-grey on every other theme.
    /// The proportions are the built-in palettes': a step above the window
    /// toward the text in dark ones, the panel in light ones.
    fn derive(&mut self, given: &std::collections::BTreeSet<&str>) {
        if given.contains("overlay") || !given.contains("window") {
            return;
        }
        self.overlay = if self.dark {
            self.window.lerp_to_gamma(self.text, 0.08)
        } else {
            self.panel
        };
    }
}

impl fastframe_theme::PaletteBase for Palette {
    fn palette_base(&self) -> fastframe_theme::Base {
        fastframe_theme::Base::from_dark(self.dark)
    }
}

/// The palettes Follow system shows in light and dark mode.
pub type ThemePair = fastframe_theme::Pair<Palette>;

/// Adds the desktop's palettes to a normal launch: the eight shared palettes,
/// installed into the themes folder as files on the first launch, and
/// Omarchy's on Linux, with the packaged template and hook installed for the
/// user.
pub fn enable_desktop_themes(catalog: &mut Catalog) {
    catalog.enable_desktop_themes(fastframe_theme::DesktopThemes {
        slug: "spindle",
        omarchy_template: include_str!("../contrib/omarchy/spindle.json.tpl"),
        // The first template blended every shade from the background and
        // foreground; an unchanged copy of it is upgraded to Omarchy's own
        // semantic shades.
        omarchy_previous_templates: &[include_str!("omarchy_template_v1.json.tpl")],
        presets: true,
    });
}

/// The status line under the Theme setting, empty when all is well.
pub fn catalog_detail(
    catalog: &Catalog,
    locale: Locale,
    selected: Option<&str>,
) -> Cow<'static, str> {
    status_detail(catalog.status(selected), locale)
}

/// The status line under a Follow system light or dark theme setting.
pub fn pair_detail(
    catalog: &Catalog,
    locale: Locale,
    pair: &ThemePair,
    base: fastframe_theme::Base,
) -> Cow<'static, str> {
    status_detail(pair.status(base, catalog), locale)
}

fn status_detail(status: Option<fastframe_theme::Status>, locale: Locale) -> Cow<'static, str> {
    use fastframe_theme::{Problem, Status};
    let Some(status) = status else {
        return Cow::Borrowed("");
    };
    match status {
        Status::Loading => gettext(locale, "Loading local themes…"),
        Status::SelectedUnavailable => gettext(
            locale,
            "The selected theme is unavailable. Keeping the last usable appearance. See the log for details.",
        ),
        Status::Problem(Problem::Unreadable) => gettext(
            locale,
            "The themes folder could not be read. See the log for details.",
        ),
        Status::Problem(Problem::TooManyEntries) => gettext(
            locale,
            "The themes folder has more than 512 entries. Keep fewer files there to list the custom palettes.",
        ),
        Status::Problem(Problem::TooManyThemes) => gettext(
            locale,
            "Only 128 custom palettes can be listed. Keep fewer JSON files in the themes folder to see the rest.",
        ),
        Status::Problem(Problem::OmarchyUnreadable) => gettext(
            locale,
            "The Omarchy palette could not be loaded. Keeping the last usable appearance. See the log for details.",
        ),
        Status::Problem(_) => gettext(
            locale,
            "Custom themes could not be loaded. Run spindle reload-themes to try again.",
        ),
    }
}

/// Spindle's corners, one step per level, so what holds something is always
/// rounder than what it holds: a cover `RADIUS_SMALL` (4), a row
/// `RADIUS_ROW` (6), a card, menu or field `RADIUS` (8), a pane or dialog
/// `RADIUS_LARGE` (12), a sheet over the whole window `RADIUS_SHEET` (16).
/// Buttons, chips and search fields are pills. notes/design.md has the rest.
pub const RADIUS: u8 = 8;
pub const RADIUS_ROW: u8 = 6;
pub const RADIUS_LARGE: u8 = 12;
pub const RADIUS_SHEET: u8 = 16;
/// Spindle: the gap between the window's panes, and their corner radius.
pub const PANE_GAP: i8 = 8;
pub const PANE_RADIUS: u8 = RADIUS_LARGE;

/// Spindle: spacing, in steps of four points. egui adds `item_spacing`
/// (8, 8) after every widget by itself, so `add_space(space::S)` between two
/// widgets shows as 16: with both on the grid, so is every gap.
pub mod space {
    /// Between lines that read as one: a title and its subtitle.
    pub const XS: f32 = 4.0;
    /// Between parts of one thing.
    pub const S: f32 = 8.0;
    /// Between a cover and its text.
    pub const M: f32 = 12.0;
    /// Inside a card.
    pub const L: f32 = 16.0;
    /// From the window's edge to its content, and between sections.
    pub const XL: f32 = 24.0;
}

/// Spindle: how far content sits from the window's edge in every pane, the
/// player bar and the strips under it, so all of it starts on one line.
pub const KEYLINE: i8 = 24;
/// What a pane keeps inside its edge to put its content on [`KEYLINE`].
pub const PANE_INSET: i8 = KEYLINE - PANE_GAP;

/// Spindle: a card on a page or in a panel: one fill, one hairline, one
/// corner. The hairline is the quiet `rule`, not the `outline` controls
/// take, so a card never reads as something to press.
pub fn card_frame(palette: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.card())
        .stroke(Stroke::new(1.0, palette.rule()))
        .corner_radius(RADIUS)
}

/// Spindle: a box to type in, wherever it is that is not a search: filled,
/// with an edge that says it takes text.
pub fn input_frame(palette: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(RADIUS)
        .inner_margin(egui::Margin::symmetric(12, 8))
}

/// Spindle: from the top of a pane to the middle of the row at its head: the
/// top bar's, which the sidebar's heading and the side panels' titles share.
pub fn head_center() -> f32 {
    let padding = if cfg!(windows) && fastframe_titlebar::enabled() {
        // `topbar::show` balances the caption buttons with this much.
        4.0
    } else {
        0.0
    };
    padding + (top_bar_height() - padding) / 2.0
}

/// Spindle: a side panel's pane: content on [`KEYLINE`], the title in line
/// with the top bar.
pub fn side_panel_frame(palette: &Palette) -> egui::Frame {
    pane_frame(palette, true, true).inner_margin(egui::Margin {
        left: PANE_INSET,
        right: PANE_INSET,
        top: 13,
        bottom: 12,
    })
}

/// Spindle: the title of a side panel. Connect, Lyrics and Listening
/// activity take the same place and share it.
pub fn panel_title(ui: &mut egui::Ui, palette: &Palette, title: &str) {
    text(ui, title, bold(16.0), palette.text);
}

/// Spindle: the frame of one rounded pane. `left` and `right` say which
/// sides keep a gap to the window edge (the gap between two panes is the
/// right one of the first pane).
/// Spindle: a band at the foot of `rect` that fades from clear to `color`,
/// so content scrolled under the edge melts away.
pub fn fade_edge(painter: &egui::Painter, rect: egui::Rect, color: Color32, size: f32) {
    let size = size.min(rect.height() / 3.0);
    let clear = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);
    let top = rect.bottom() - size;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(egui::pos2(rect.left(), top), clear);
    mesh.colored_vertex(egui::pos2(rect.right(), top), clear);
    mesh.colored_vertex(egui::pos2(rect.left(), rect.bottom()), color);
    mesh.colored_vertex(egui::pos2(rect.right(), rect.bottom()), color);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.add(mesh);
}

thread_local! {
    /// Spindle: the gutter while the theme follows the song playing
    /// (`set_song_gutter`); `None` leaves each palette its own.
    static SONG_GUTTER: std::cell::Cell<Option<Color32>> = const { std::cell::Cell::new(None) };
}

/// Spindle: while the colours follow the song, the gap between the panes
/// and the player bar take a deeper shade of `window`, the song's pane
/// colour, in place of black; `None` gives the palette's own gutter back.
/// Kept beside the palette, not in it, so palette files keep their fields.
pub fn set_song_gutter(window: Option<Color32>) {
    let deeper = |channel: u8| (f32::from(channel) * 0.55).round() as u8;
    SONG_GUTTER.with(|gutter| {
        gutter.set(window.map(|window| {
            Color32::from_rgb(deeper(window.r()), deeper(window.g()), deeper(window.b()))
        }));
    });
}

pub fn pane_frame(palette: &Palette, left: bool, right: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.pane())
        .corner_radius(PANE_RADIUS)
        .outer_margin(egui::Margin {
            left: if left { PANE_GAP } else { 0 },
            right: if right { PANE_GAP } else { 0 },
            top: PANE_GAP,
            bottom: 0,
        })
}

/// Spindle: covers the square corners of whatever a pane painted to its
/// edges (a header's tint, the sidebar's cover) with the gutter colour, so
/// the pane keeps its rounded corners. egui has no rounded clip.
pub fn mask_pane_corners(painter: &egui::Painter, rect: egui::Rect, gutter: Color32) {
    let r = f32::from(PANE_RADIUS);
    let corners = [
        (rect.left_top(), egui::vec2(1.0, 1.0)),
        (rect.right_top(), egui::vec2(-1.0, 1.0)),
        (rect.left_bottom(), egui::vec2(1.0, -1.0)),
        (rect.right_bottom(), egui::vec2(-1.0, -1.0)),
    ];
    for (corner, dir) in corners {
        let centre = corner + dir * r;
        let mut points = vec![corner];
        let steps = 8;
        for i in 0..=steps {
            let angle = std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
            // From the edge along x to the edge along y, around the arc.
            let offset = egui::vec2(-dir.x * angle.cos(), -dir.y * angle.sin()) * r;
            points.push(centre + offset);
        }
        let mut mesh = egui::Mesh::default();
        for point in &points {
            mesh.colored_vertex(*point, gutter);
        }
        for i in 1..points.len() as u32 - 1 {
            mesh.add_triangle(0, i, i + 1);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
}
pub const RADIUS_SMALL: u8 = 4;
pub const ROW_HEIGHT: f32 = 56.0;
pub const COMPACT_ROW_HEIGHT: f32 = 48.0;
/// The compact track list: one line, no cover.
pub const THIN_ROW_HEIGHT: f32 = 36.0;
pub const PLAYER_BAR_HEIGHT: f32 = 88.0;
/// The narrowest either right-hand panel goes. The queue and the lyrics
/// take the same edge and swap places there, so a width that suits one
/// has to suit the other, or the window would jump on the swap.
pub const SIDE_PANEL_MIN_WIDTH: f32 = 280.0;
pub const TOP_BAR_HEIGHT: f32 = 56.0;
pub const CUSTOM_TOP_BAR_HEIGHT: f32 = 48.0;

/// Keep the custom Windows header close to its 36-point caption controls.
/// Linux's custom title bar keeps the ordinary height.
pub fn top_bar_height() -> f32 {
    if cfg!(windows) && fastframe_titlebar::enabled() {
        CUSTOM_TOP_BAR_HEIGHT
    } else {
        TOP_BAR_HEIGHT
    }
}

/// macOS hides the titlebar and draws the window content all the way to the
/// top edge, so whatever sits at the top of the window has to leave room for
/// the traffic lights. Zero everywhere else, and in fullscreen, where the
/// buttons are gone.
pub fn titlebar_inset(ctx: &egui::Context) -> f32 {
    if cfg!(target_os = "macos") && !ctx.input(|input| input.viewport().fullscreen.unwrap_or(false))
    {
        28.0
    } else {
        0.0
    }
}

/// Spindle: whether the interface draws in Figtree with each weight one
/// step heavier (Settings > Appearance > Bolder text), which sits closer to
/// Spotify's own face than Inter's thin regular. Off in tests, whose
/// layouts were measured in Inter.
static BOLDER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(!cfg!(test));

fn bolder() -> bool {
    BOLDER.load(std::sync::atomic::Ordering::Relaxed)
}

/// Switches the bolder face on or off, installing the fonts again on a
/// change.
pub fn set_bolder(ctx: &egui::Context, on: bool) {
    if BOLDER.swap(on, std::sync::atomic::Ordering::Relaxed) != on {
        install_fonts(ctx);
    }
}

/// Spindle: sets the bolder face before the window's fonts are first
/// installed, so a listener with Bolder text off does not have the fonts
/// built twice at each start.
pub fn preset_bolder(on: bool) {
    BOLDER.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Spindle's text sizes, one per job (notes/design.md): 10 a badge, 12 what
/// comes second, 13 controls and settings, 14 what you read, 16 the title of
/// a pane, 20 of a section or dialog, 28 of a page. Above that only the name
/// at the head of a playlist, album or artist, which shrinks to fit.
///
/// Rounded here rather than at each of the 150 places that name a size:
/// those are mostly Spotifast's lines, every changed one can conflict at a
/// merge, and whatever it adds next lands on the scale by itself.
pub fn text_size(size: f32) -> f32 {
    match size {
        size if size < 11.0 => 10.0,
        size if size < 13.0 => 12.0,
        size if size < 14.0 => 13.0,
        size if size < 15.0 => 14.0,
        size if size <= 16.0 => 16.0,
        size if size <= 22.0 => 20.0,
        size if size <= 30.0 => 28.0,
        size => size,
    }
}

/// Spindle's icon sizes: 16 beside text, in a row or in a menu, and 20 for a
/// button on its own. Under 13 is a mark inside a badge, and past 22 a page's
/// play row or an empty page's picture; those keep their size.
pub fn icon_size(size: f32) -> f32 {
    match size {
        size if size < 13.0 => size,
        size if size < 17.0 => 16.0,
        size if size <= 22.0 => 20.0,
        size => size,
    }
}

/// [`bold`] off the scale, for letters measured to fit or growing as they
/// are sung.
pub fn bold_exact(size: f32) -> egui::FontId {
    fastframe_fonts::Weight::Bold.font_id(size)
}

pub fn regular(size: f32) -> egui::FontId {
    let size = text_size(size);
    if bolder() {
        return fastframe_fonts::Weight::Medium.font_id(size);
    }
    fastframe_fonts::Weight::Regular.font_id(size)
}

pub fn medium(size: f32) -> egui::FontId {
    let size = text_size(size);
    if bolder() {
        return fastframe_fonts::Weight::SemiBold.font_id(size);
    }
    fastframe_fonts::Weight::Medium.font_id(size)
}

pub fn semibold(size: f32) -> egui::FontId {
    let size = text_size(size);
    if bolder() {
        return fastframe_fonts::Weight::Bold.font_id(size);
    }
    fastframe_fonts::Weight::SemiBold.font_id(size)
}

pub fn bold(size: f32) -> egui::FontId {
    bold_exact(text_size(size))
}

/// How the desktop renders text, read once per process.
///
/// Tests use the platform's default instead of asking the desktop, so they
/// neither wait on D-Bus nor depend on the machine's settings.
pub fn text_rendering() -> fastframe_text::TextRendering {
    static RENDERING: std::sync::OnceLock<fastframe_text::TextRendering> =
        std::sync::OnceLock::new();
    *RENDERING.get_or_init(|| {
        if cfg!(test) {
            fastframe_text::TextRendering::platform_default()
        } else {
            fastframe_text::detect()
        }
    })
}

/// Install fonts, icons, and the base style once.
pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);
    egui_extras::install_image_loaders(ctx);
    fastframe_icons::install::<Icon>(ctx);
    fastframe_titlebar::install(ctx);
    // Keep embedded SVG UI icon textures permanently cached across hover
    // transitions instead of letting egui's default loader evict secondary
    // icon sizes every pass (which re-rasterises with resvg and re-uploads
    // GPU textures on every row hover).
    ctx.add_texture_loader(std::sync::Arc::new(SvgIconTextureLoader::default()));
    // Colour emoji over every text egui draws (see `crate::emoji`).
    ctx.add_plugin(fastframe_emoji::EmojiPlugin::default());
}

type SvgCacheKey = (String, egui::load::SizeHint, egui::TextureOptions);
type SvgCacheMap = std::collections::HashMap<SvgCacheKey, (Vec2, egui::TextureHandle)>;

#[derive(Default)]
struct SvgIconTextureLoader {
    cache: std::sync::Mutex<SvgCacheMap>,
}

impl egui::load::TextureLoader for SvgIconTextureLoader {
    fn id(&self) -> &str {
        concat!(module_path!(), "::SvgIconTextureLoader")
    }

    fn load(
        &self,
        ctx: &egui::Context,
        uri: &str,
        texture_options: egui::TextureOptions,
        size_hint: egui::load::SizeHint,
    ) -> egui::load::TextureLoadResult {
        if !(uri.starts_with("bytes://") && uri.ends_with(".svg")) {
            return Err(egui::load::LoadError::NotSupported);
        }
        let key = (uri.to_owned(), size_hint, texture_options);
        if let Ok(guard) = self.cache.lock()
            && let Some((source_size, handle)) = guard.get(&key)
        {
            return Ok(egui::load::TexturePoll::Ready {
                texture: egui::load::SizedTexture::new(handle.id(), *source_size),
            });
        }
        match ctx.try_load_image(uri, size_hint)? {
            egui::load::ImagePoll::Pending { size } => {
                Ok(egui::load::TexturePoll::Pending { size })
            }
            egui::load::ImagePoll::Ready { image } => {
                let source_size = image.source_size();
                let handle = ctx.load_texture(uri, image, texture_options);
                let texture = egui::load::SizedTexture::new(handle.id(), source_size);
                if let Ok(mut guard) = self.cache.lock() {
                    if guard.len() >= 512 {
                        guard.clear();
                    }
                    guard.insert(key, (source_size, handle));
                }
                Ok(egui::load::TexturePoll::Ready { texture })
            }
        }
    }

    fn forget(&self, uri: &str) {
        if let Ok(mut guard) = self.cache.lock() {
            guard.retain(|(cached_uri, _, _), _| cached_uri != uri);
        }
    }

    fn forget_all(&self) {
        if let Ok(mut guard) = self.cache.lock() {
            guard.clear();
        }
    }

    fn byte_size(&self) -> usize {
        self.cache
            .lock()
            .map_or(0, |guard| guard.values().map(|(_, h)| h.byte_size()).sum())
    }
}

/// Applies the palette to egui's own widgets so dialogs, menus, and text
/// fields agree with the custom views.
pub fn apply(ctx: &egui::Context, palette: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    apply_to_style(&mut style, palette);
    ctx.set_global_style(style);
    crate::look::apply(ctx, palette);
}

/// Applies a palette to this view and children without changing global style.
pub fn apply_local(ui: &mut egui::Ui, palette: &Palette) {
    apply_to_style(ui.style_mut(), palette);
}

fn apply_to_style(style: &mut egui::Style, palette: &Palette) {
    let visuals = &mut style.visuals;
    *visuals = if palette.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = palette.dark;
    // Glyph coverage, hinting and sub-pixel positions as the desktop draws
    // them: linear coverage in both themes on Linux, where egui's dark curve
    // (2c - c²) made text heavier than GTK's.
    text_rendering().apply_to_visuals(visuals);
    // Spindle: the rounded panes' fill, which scroll edges fade into.
    visuals.panel_fill = palette.pane();
    visuals.window_fill = palette.overlay;
    visuals.extreme_bg_color = palette.surface;
    visuals.faint_bg_color = palette.surface;
    visuals.code.bg_color = palette.surface;
    visuals.override_text_color = Some(palette.text);
    visuals.weak_text_color = Some(palette.secondary);
    visuals.hyperlink_color = palette.text;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    visuals.window_stroke = Stroke::new(1.0, palette.outline);
    visuals.window_corner_radius = CornerRadius::same(RADIUS_LARGE);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: palette.shadow,
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: palette.shadow,
    };
    let corner = CornerRadius::same(RADIUS_SMALL + 2);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = corner;
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke = Stroke::new(1.0, palette.text);
        widget.expansion = 0.0;
    }
    visuals.widgets.noninteractive.corner_radius = corner;
    visuals.widgets.noninteractive.bg_fill = palette.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.outline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.bg_fill = palette.surface;
    visuals.widgets.inactive.weak_bg_fill = palette.surface;
    visuals.widgets.hovered.bg_fill = palette.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = palette.surface_hover;
    visuals.widgets.active.bg_fill = palette.surface_active;
    visuals.widgets.active.weak_bg_fill = palette.surface_active;
    visuals.widgets.open.bg_fill = palette.surface_hover;
    visuals.widgets.open.weak_bg_fill = palette.surface_hover;
    visuals.text_cursor.stroke = Stroke::new(2.0, palette.accent);
    visuals.grid.striped = false;
    visuals.table.striped = false;
    visuals.slider_trailing_fill = true;
    visuals.handle_shape = egui::style::HandleShape::Circle;

    use egui::FontFamily::{Monospace, Proportional};
    use egui::{FontId, TextStyle};
    style.text_styles = [
        (TextStyle::Small, FontId::new(12.0, Proportional)),
        (TextStyle::Body, FontId::new(14.0, Proportional)),
        (TextStyle::Button, FontId::new(14.0, Proportional)),
        (TextStyle::Heading, FontId::new(20.0, Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, Monospace)),
    ]
    .into();
    // Spindle: 8 down as well as across; at 6 every gap of the usual 4, 8,
    // 12 or 16 fell between the steps of the grid (`space`).
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size = Vec2::new(40.0, 28.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.spacing.window_margin = egui::Margin::same(16);
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 8.0,
        floating_width: 6.0,
        floating_allocated_width: 0.0,
        handle_min_length: 28.0,
        bar_inner_margin: 3.0,
        bar_outer_margin: 2.0,
        dormant_background_opacity: 0.0,
        dormant_handle_opacity: 0.0,
        active_background_opacity: 0.0,
        // Spindle: a quiet handle; at 0.55 of the text colour it was the
        // brightest thing under a shelf.
        active_handle_opacity: 0.28,
        interact_handle_opacity: 0.5,
        foreground_color: true,
        // Spindle: lists fade out at their edges instead of cutting a row
        // in half (the queue above the player bar, the library chips).
        fade: egui::style::ScrollFadeStyle {
            strength: 1.0,
            size: 24.0,
        },
        ..egui::style::ScrollStyle::floating()
    };
    style.interaction.selectable_labels = false;
    style.interaction.tooltip_delay = 0.4;
    style.animation_time = crate::motion::ANIMATION_TIME;
    style.url_in_tooltip = false;
}

/// Inter at its four weights with the monochrome emoji face right behind it
/// (so every emoji wears the same style, ahead of egui's own pair), then the
/// installed faces for the scripts Inter lacks, drawn the way the desktop
/// renders text.
fn install_fonts(ctx: &egui::Context) {
    let emoji = egui::FontData::from_static(include_bytes!("../assets/fonts/NotoEmoji.ttf"));
    // fastframe after eef4014 draws the platform's face by default;
    // Spindle keeps Inter.
    let mut setup = fastframe_fonts::FontSetup::default()
        .primary(fastframe_fonts::Primary::Inter)
        .companion("noto_emoji", std::sync::Arc::new(emoji));
    if bolder()
        && let Ok(font) = fastframe_fonts::LocalFont::from_bytes(
            include_bytes!("../assets/fonts/Figtree.ttf").to_vec(),
            0,
        )
    {
        setup = setup.local_font(font);
    }
    let mut fonts = setup.definitions();
    if bolder() {
        // Text drawn in egui's own styles (labels, menus, fields) steps up
        // with the rest: the proportional family leads with the medium
        // weight's faces.
        let medium = fonts
            .families
            .get(&fastframe_fonts::Weight::Medium.family())
            .cloned();
        if let Some(medium) = medium {
            fonts.families.insert(egui::FontFamily::Proportional, medium);
        }
    }
    text_rendering().apply_to(&mut fonts);
    ctx.set_fonts(fonts);
}

fastframe_icons::icons! {
    /// Every icon the interface draws. The shared Lucide icons come from
    /// fastframe-icons; the rest are Spindle's own files.
    pub enum Icon {
        prefix: "spindle-icon-",
        directory: "../assets/icons/",
        ArrowLeft => lucide "arrow-left",
        ArrowRight => "arrow-right",
        AudioLines => "audio-lines",
        BadgeCheck => "badge-check",
        Bookmark => "bookmark",
        BookmarkFilled => "bookmark-filled",
        Car => "car",
        Cast => "cast",
        Check => lucide "check",
        ChevronDown => lucide "chevron-down",
        ChevronLeft => lucide "chevron-left",
        ChevronRight => lucide "chevron-right",
        ChevronUp => lucide "chevron-up",
        CircleAlert => lucide "circle-alert",
        CircleCheck => lucide "circle-check",
        CirclePlay => "circle-play",
        CirclePlus => "circle-plus",
        CircleX => lucide "circle-x",
        Clock => lucide "clock",
        Compass => "compass",
        Copy => lucide "copy",
        Disc => "disc-3",
        Ellipsis => lucide "ellipsis",
        Expand => "expand",
        Eye => "eye",
        EyeOff => "eye-off",
        ExternalLink => lucide "external-link",
        Folder => "folder",
        Gamepad => "gamepad-2",
        Globe => "globe",
        GripVertical => "grip-vertical",
        Headphones => "headphones",
        Heart => "heart",
        HeartFilled => "heart-filled",
        House => "house",
        Info => lucide "info",
        Laptop => "laptop",
        Library => "library",
        LayoutGrid => "layout-grid",
        LayoutList => "layout-list",
        ListEnd => "list-end",
        ListMusic => "list-music",
        ListPlus => "list-plus",
        ListVideo => "list-video",
        Loader => "loader-circle",
        Lock => lucide "lock",
        LogOut => lucide "log-out",
        Mic => lucide "mic",
        MicVocal => "mic-vocal",
        Minus => lucide "minus",
        Monitor => lucide "monitor",
        Moon => lucide "moon",
        Music => "music",
        Pause => lucide "pause",
        PauseFilled => "pause-filled",
        PanelLeft => lucide "panel-left",
        PictureInPicture => "picture-in-picture",
        Pin => lucide "pin",
        PinOff => lucide "pin-off",
        Pencil => lucide "pencil",
        Play => lucide "play",
        PlayFilled => "play-filled",
        Plus => lucide "plus",
        Radio => "radio",
        Refresh => lucide "refresh-cw",
        Repeat => "repeat",
        Repeat1 => "repeat-1",
        Search => lucide "search",
        Settings => lucide "settings",
        Shrink => "shrink",
        Shuffle => "shuffle",
        SkipBack => "skip-back",
        SkipBackFilled => "skip-back-filled",
        SkipForward => "skip-forward",
        SkipForwardFilled => "skip-forward-filled",
        Smartphone => lucide "smartphone",
        Sparkles => "sparkles",
        Speaker => "speaker",
        Square => "square",
        SquarePen => lucide "square-pen",
        Sun => lucide "sun",
        Tablet => "tablet",
        Trash => lucide "trash-2",
        TrendingUp => "trending-up",
        Tv => "tv",
        User => lucide "user",
        Users => lucide "users",
        Volume => "volume",
        Volume1 => "volume-1",
        Volume2 => lucide "volume-2",
        VolumeX => lucide "volume-x",
        Watch => "watch",
        WifiOff => "wifi-off",
        X => lucide "x",
        Zap => "zap",
    }
}

/// A static icon.
pub fn icon(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> Response {
    ui.add(icon.image(color, icon_size(size)))
}

/// Paints an icon centred in `rect` without allocating space.
pub fn paint_icon(ui: &egui::Ui, icon: Icon, rect: egui::Rect, size: f32, color: Color32) {
    let size = icon_size(size);
    let icon_rect = egui::Rect::from_center_size(
        rect.center() + play_glyph_offset(icon, size),
        Vec2::splat(size),
    );
    icon.image(color, size).paint_at(ui, icon_rect);
}

/// Make keyboard focus visible without changing the control's layout.
pub fn focus_ring(ui: &egui::Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            4.0,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
}

/// The padding [`icon_button`] keeps around its glyph on every side. A
/// caller that places an icon button inside a fixed box must give the box
/// at least `size + ICON_BUTTON_PAD`: in a tighter one, egui clamps the
/// centered layout to the box's top edge and the glyph lands off-center.
pub const ICON_BUTTON_PAD: f32 = 12.0;

/// A frameless icon control whose colour lifts on hover: a fastframe-ui
/// icon-only button drawn with fastframe-ui's `FramelessIcon` (or
/// [`crate::look::PlayIconStyle`] for a play triangle), at the control size
/// nearest `size + ICON_BUTTON_PAD`.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
) -> Response {
    // A hidden row button (a song row's heart and More off hover) keeps its
    // place, focus and name but paints nothing anyway.
    let hidden = ui.opacity() == 0.0;
    let ctx = ui.ctx().clone();
    let response = show_icon_button(&ctx, icon, size, color, hover, hidden, |button| {
        ui.add(button)
    });
    name_icon_button(ui, response, tooltip)
}

/// An [`icon_button`] drawn at its own size centred in `rect`, without a
/// place in `ui`'s layout or a Ui of its own, and sensed as `id`: for a
/// button in a table's painted cell. `hidden` keeps its place, focus and
/// name but paints nothing, where `icon_button` reads that from `ui`'s
/// opacity.
#[allow(
    clippy::too_many_arguments,
    reason = "icon_button's own arguments and where to draw it"
)]
pub fn icon_button_at(
    ui: &egui::Ui,
    id: egui::Id,
    rect: Rect,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    hidden: bool,
    tooltip: &str,
) -> Response {
    let response = show_icon_button(ui.ctx(), icon, size, color, hover, hidden, |button| {
        button.show_at(ui, id, rect)
    });
    name_icon_button(ui, response, tooltip)
}

/// An [`icon_button`] in `cell`, as it is in a centred, justified child Ui
/// over the cell, without that Ui: it senses the whole cell, as `id`, and
/// paints at its own size in the middle. `hidden` as [`icon_button_at`].
#[allow(
    clippy::too_many_arguments,
    reason = "icon_button's own arguments and where to draw it"
)]
pub fn icon_button_in_cell(
    ui: &egui::Ui,
    id: egui::Id,
    cell: Rect,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    hidden: bool,
    tooltip: &str,
) -> Response {
    let response = show_icon_button(ui.ctx(), icon, size, color, hover, hidden, |button| {
        button.show_in_cell(ui, id, cell)
    });
    name_icon_button(ui, response, tooltip)
}

/// Builds an icon button and hands it to `show`.
fn show_icon_button(
    ctx: &egui::Context,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    hidden: bool,
    show: impl FnOnce(fastframe_ui::Button<'_>) -> Response,
) -> Response {
    // The control's height for its size: a bare icon button that names
    // its icon size and no height would be the icon and the size's padding
    // round it, 46 points rather than 38 for a 26-point icon.
    let control = crate::look::size_for(size + ICON_BUTTON_PAD);
    let height = icon_button_side(ctx, size);
    // Spindle: the box stays the one the caller made room for; only the
    // icon in it goes on the scale.
    let size = icon_size(size);
    let button = fastframe_ui::Button::icon_only(icon.image(Color32::WHITE, size))
        .size(control)
        .height(height)
        .icon_size(size);
    let frameless = play_glyph_offset(icon, size) == Vec2::ZERO;
    if frameless && hidden {
        // Hidden, it would paint nothing anyway: skip loading its icon,
        // which every row would pay every frame.
        show(button.style(&Unpainted))
    } else if frameless {
        let style = fastframe_ui::button_styles::FramelessIcon { color, hover };
        show(button.style(&style))
    } else {
        let style = crate::look::PlayIconStyle {
            icon,
            size,
            color,
            hover,
        };
        show(button.style(&style))
    }
}

/// Names an icon button by its tooltip and shows the tooltip.
fn name_icon_button(ui: &egui::Ui, response: Response, tooltip: &str) -> Response {
    // fastframe-ui names an icon-only button by its label, which it has none of.
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), tooltip));
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// The side of the square `icon_button` draws for a `size`-point icon:
/// its control size's height.
pub fn icon_button_side(ctx: &egui::Context, size: f32) -> f32 {
    let control = crate::look::size_for(size + ICON_BUTTON_PAD);
    fastframe_ui::tokens(ctx).shape.controls.heights[control]
}

/// The style of an icon button drawn at zero opacity, which would paint
/// nothing: it lays out as `FramelessIcon` does.
struct Unpainted;

impl fastframe_ui::ButtonStyle for Unpainted {
    fn paint(&self, _ui: &egui::Ui, _button: &fastframe_ui::ButtonConfiguration<'_>) {}

    fn fits_icon(&self) -> bool {
        true
    }
}

/// Horizontal offset that optically centers play triangles.
///
/// Lucide includes a 1/24-width shift; a measured 3% shift centers the icon at
/// Spindle's sizes. Use this everywhere instead of per-call adjustments.
pub fn play_glyph_offset(icon: Icon, icon_size: f32) -> Vec2 {
    if matches!(icon, Icon::PlayFilled | Icon::Play) {
        Vec2::new(icon_size * (0.03 - 1.0 / 24.0), 0.0)
    } else {
        Vec2::ZERO
    }
}

/// The app's mark, the same picture as the app icon: Nick's neon
/// headphones, scaled once per size by `util::app_icon_rgba` and drawn wherever
/// the app shows its logo.
pub fn logo(ui: &egui::Ui, center: egui::Pos2, diameter: f32) {
    let ppp = ui.ctx().pixels_per_point();
    // The raster keeps two pixels of margin on each side of the disc.
    let pixels = (diameter * ppp).round() as usize + 4;
    let id = egui::Id::unique(("spindle-logo", pixels));
    let texture = ui
        .ctx()
        .data(|data| data.get_temp::<egui::TextureHandle>(id))
        .unwrap_or_else(|| {
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [pixels, pixels],
                &crate::util::app_icon_rgba(pixels),
            );
            let texture =
                ui.ctx()
                    .load_texture("spindle-logo", image, egui::TextureOptions::LINEAR);
            ui.ctx()
                .data_mut(|data| data.insert_temp(id, texture.clone()));
            texture
        });
    let side = pixels as f32 / ppp;
    let rect = egui::Rect::from_center_size(center, Vec2::splat(side));
    ui.painter().image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

pub fn circle_button(
    ui: &mut egui::Ui,
    icon: Icon,
    diameter: f32,
    fill: Color32,
    fill_hover: Color32,
    icon_color: Color32,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::click());
    paint_circle_button(
        ui, rect, response, icon, diameter, fill, fill_hover, icon_color, tooltip,
    )
}

/// A [`circle_button`] in `cell`, as it is in a centred, justified child Ui
/// over the cell, without that Ui: it senses the whole cell, as `id`, and
/// paints at `diameter` in the middle.
#[allow(
    clippy::too_many_arguments,
    reason = "circle_button's own arguments and where to draw it"
)]
pub fn circle_button_in_cell(
    ui: &egui::Ui,
    id: egui::Id,
    cell: Rect,
    icon: Icon,
    diameter: f32,
    fill: Color32,
    fill_hover: Color32,
    icon_color: Color32,
    tooltip: &str,
) -> Response {
    use egui::emath::GuiRounding as _;
    let cell = cell.round_ui();
    let rect = egui::Align2::CENTER_CENTER
        .align_size_within_rect(Vec2::splat(diameter), cell)
        .round_ui();
    let response = ui.interact(cell, id, Sense::click());
    paint_circle_button(
        ui, rect, response, icon, diameter, fill, fill_hover, icon_color, tooltip,
    )
}

/// Names and paints a circle button at `rect`, sensed by `response`.
#[allow(
    clippy::too_many_arguments,
    reason = "circle_button's own arguments and where it landed"
)]
fn paint_circle_button(
    ui: &egui::Ui,
    rect: Rect,
    response: Response,
    icon: Icon,
    diameter: f32,
    fill: Color32,
    fill_hover: Color32,
    icon_color: Color32,
    tooltip: &str,
) -> Response {
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), tooltip));
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let grow = if hovered { 1.05 } else { 1.0 };
        let radius = diameter / 2.0 * grow;
        let fill = if hovered { fill_hover } else { fill };
        ui.painter().circle_filled(rect.center(), radius, fill);
        let icon_size = diameter * 0.46;
        let offset = play_glyph_offset(icon, icon_size);
        let icon_rect =
            egui::Rect::from_center_size(rect.center() + offset, Vec2::splat(icon_size));
        icon.image(icon_color, icon_size).paint_at(ui, icon_rect);
    }
    focus_ring(ui, &response);
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// A disc the size of a [`circle_button`] whose icon is replaced by a
/// spinner: the pressed play button itself shows that Spotify is reacting.
///
/// The arc fades in over [`crate::motion::ANIMATION_TIME`], so an answer that
/// comes in a frame or two leaves only a faint trace instead of a dark arc
/// flashing across the disc. It is gone the frame the button returns.
pub fn circle_spinner(
    ui: &mut egui::Ui,
    diameter: f32,
    fill: Color32,
    spin: Color32,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, ui.is_enabled(), tooltip)
    });
    let strength = spinner_strength(ui.ctx(), response.id.with("spinner-strength"));
    if ui.is_rect_visible(rect) {
        ui.painter()
            .circle_filled(rect.center(), diameter / 2.0, fill);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(
            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
        ));
        spinner(&mut child, diameter * 0.55, spin.gamma_multiply(strength));
    }
    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// How strongly the spinner kept under `id` is drawn, from 0 on the frame it
/// first shows to 1 after [`crate::motion::ANIMATION_TIME`]. A spinner
/// missing for a frame starts over, so each wait fades in its own arc.
fn spinner_strength(ctx: &egui::Context, id: egui::Id) -> f32 {
    let now = ctx.input(|input| input.time);
    let frame = ctx.cumulative_frame_nr();
    let started = ctx
        .data(|data| data.get_temp::<(f64, u64)>(id))
        .filter(|(_, seen)| frame.saturating_sub(*seen) <= 1)
        .map_or(now, |(started, _)| started);
    ctx.data_mut(|data| data.insert_temp(id, (started, frame)));
    ((now - started) / f64::from(crate::motion::ANIMATION_TIME)).clamp(0.0, 1.0) as f32
}

/// A pill-shaped text button: filled for the primary action, outlined otherwise.
pub fn pill_button(ui: &mut egui::Ui, palette: &Palette, label: &str, primary: bool) -> Response {
    let font = semibold(13.0);
    let color = if primary {
        palette.on_accent
    } else {
        palette.text
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, color);
    // Spindle: 32 px tall, as every pill and field is.
    let padding = Vec2::new(18.0, 8.0);
    let size = galley.size() + padding * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let radius = rect.height() / 2.0;
        if primary {
            let fill = if hovered {
                palette.accent_hover
            } else {
                palette.accent
            };
            ui.painter().rect_filled(rect, radius, fill);
        } else {
            let stroke_color = if hovered { palette.text } else { palette.dim };
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, stroke_color),
                egui::StrokeKind::Inside,
            );
        }
        let pos = rect.center() - galley.size() / 2.0;
        ui.painter().galley(pos, galley, color);
    }
    focus_ring(ui, &response);
    response
}

/// A muted button with an icon and label, for row and header actions.
pub fn soft_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    active: bool,
) -> Response {
    soft_button_inner(ui, palette, icon, label, active, false, false, 12.0).0
}

/// Spindle: a [`soft_button`] with 10 px sides, for a row of filter chips
/// that has to fit a narrow sidebar.
pub fn chip_button(ui: &mut egui::Ui, palette: &Palette, label: &str, active: bool) -> Response {
    soft_button_inner(ui, palette, None, label, active, false, false, 10.0).0
}

/// A [`soft_button`] whose icon turns into a cross on hover, allowing the
/// entry to be dismissed. The returned flag reports clicks on that cross.
pub fn soft_button_dismiss(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
) -> (Response, bool) {
    soft_button_inner(ui, palette, Some(icon), label, false, true, false, 12.0)
}

/// The width `soft_button` gives a button without an icon, for laying out
/// a row of them before drawing it.
pub fn soft_button_width(ui: &egui::Ui, label: &str) -> f32 {
    let galley = crate::bidi::layout_line(ui.painter(), label, medium(13.0), Color32::WHITE);
    galley.size().x + 24.0
}

/// Spindle: one option of a segmented control: no edge and no fill until
/// chosen or hovered, for a row set in [`segmented`].
pub fn segment_button(ui: &mut egui::Ui, palette: &Palette, label: &str, active: bool) -> Response {
    soft_button_inner(ui, palette, None, label, active, false, true, 12.0).0
}

/// Spindle: a rounded track that holds [`segment_button`]s side by side.
pub fn segmented<R>(
    ui: &mut egui::Ui,
    palette: &Palette,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    egui::Frame::new()
        .fill(palette.surface)
        .stroke(egui::Stroke::new(1.0, palette.outline))
        .corner_radius(18)
        .inner_margin(egui::Margin::same(1))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(add_contents).inner
        })
        .inner
}

fn soft_button_inner(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Option<Icon>,
    label: &str,
    active: bool,
    dismissible: bool,
    segment: bool,
    side: f32,
) -> (Response, bool) {
    // Spindle: in a segmented control the options at rest are quiet and
    // the chosen one is bold, so the choice reads at once.
    let font = if segment && active {
        semibold(13.0)
    } else if segment {
        regular(13.0)
    } else {
        medium(13.0)
    };
    let color = if active && segment && palette.dark {
        palette.text
    } else if active && !palette.dark {
        palette.text
    } else if active {
        palette.window
    } else if segment {
        palette.secondary
    } else {
        palette.text
    };
    let galley = crate::bidi::layout_line(ui.painter(), label, font, color);
    let icon_size = 15.0;
    let icon_width = if icon.is_some() { icon_size + 6.0 } else { 0.0 };
    // Spindle: 32 px tall, the height every pill and input shares; a
    // segment is 2 px shorter so its track, with edge and inset, is 32 too.
    let padding = Vec2::new(side, if segment { 7.0 } else { 8.0 });
    let size = Vec2::new(galley.size().x + icon_width, galley.size().y) + padding * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + padding.x + icon_size / 2.0, rect.center().y),
        Vec2::splat(icon_size),
    );
    // Claimed after the button, so the cross sits on top and keeps its own click.
    let dismiss = (dismissible && icon.is_some()).then(|| {
        let dismiss = ui.interact(
            icon_rect.expand(3.0),
            response.id.with("dismiss"),
            Sense::click(),
        );
        dismiss.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                ui.is_enabled(),
                format!("Remove {label}"),
            )
        });
        dismiss
    });
    let dismissed = dismiss.as_ref().is_some_and(Response::clicked);
    let over_dismiss = dismiss
        .as_ref()
        .is_some_and(|dismiss| dismiss.hovered() || dismiss.has_focus());
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered() || over_dismiss;
        // Spindle: a selected pill is a soft white, not the brightest
        // block on the screen.
        let fill = if active && segment && palette.dark {
            // Spindle: a chosen segment is a raised grey, not a white block.
            Color32::from_rgb(0x3e, 0x44, 0x4d)
        } else if active {
            if palette.dark {
                Color32::from_rgb(0xc9, 0xce, 0xd6)
            } else {
                // Spindle: a mid grey, the light theme's mirror of the
                // dark one's pale chip, not a solid black block.
                Color32::from_rgb(0xd5, 0xd9, 0xdf)
            }
        } else if hovered {
            palette.surface_hover
        } else if segment {
            Color32::TRANSPARENT
        } else {
            palette.surface
        };
        ui.painter().rect_filled(rect, rect.height() / 2.0, fill);
        // Spindle: an unselected pill keeps a hairline edge, so it still
        // reads as a button on a card of nearly its own grey.
        if !active && !segment {
            ui.painter().rect_stroke(
                rect,
                rect.height() / 2.0,
                egui::Stroke::new(1.0, palette.outline),
                egui::StrokeKind::Inside,
            );
        }
        let mut x = rect.left() + padding.x;
        if let Some(icon) = icon {
            let icon = if dismiss.is_some() && hovered {
                Icon::X
            } else {
                icon
            };
            icon.image(color, icon_size).paint_at(ui, icon_rect);
            x += icon_width;
        }
        let pos = egui::pos2(x, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(pos, galley, color);
    }
    focus_ring(ui, &response);
    if let Some(dismiss) = dismiss {
        focus_ring(ui, &dismiss);
    }
    (response, dismissed)
}

/// Asks for the next frame `interval` from now, for animations that mean to
/// run slower than the display. Since 0.37 egui keeps the whole delay
/// instead of taking one predicted frame off it.
pub fn repaint_after(ctx: &egui::Context, interval: std::time::Duration) {
    ctx.request_repaint_after(interval);
}

/// Asks for a moving visualiser's next frame at `rate` frames a second, from
/// [`crate::power::visualiser_fps`]: 0 is the display's own rate, and `None`
/// asks for nothing, since nobody can see it.
pub fn visualiser_frame(ctx: &egui::Context, rate: Option<u32>) {
    let Some(rate) = rate else {
        return;
    };
    if rate == 0 {
        // The display paces it, through the vsync swap or, on Wayland, the
        // compositor's frame callback that eframe waits for.
        ctx.request_repaint();
        return;
    }
    let interval = 1.0 / f64::from(rate);
    let id = egui::Id::unique("visualiser-frame-due");
    let now = ctx.input(|input| input.time);
    let pass = ctx.cumulative_pass_nr();
    let (mut due, seen) = ctx
        .data(|data| data.get_temp::<(f64, u64)>(id))
        .unwrap_or((now, u64::MAX));
    // Count each pass once, however many visualisers it draws.
    if seen != pass {
        due = next_beat(due, now, interval);
    }
    ctx.data_mut(|data| data.insert_temp(id, (due, pass)));
    let wait = due - now;
    if wait <= 0.0 {
        ctx.request_repaint();
    } else {
        repaint_after(ctx, std::time::Duration::from_secs_f64(wait));
    }
}

/// When the frame after one drawn at `now` is due, when this one was `due`.
///
/// Frames are due on a fixed beat, each one interval after the last was due
/// rather than after it was drawn, so a rate the display does not divide
/// evenly (60 on a 144 Hz screen) still averages out to the rate asked for,
/// and a rate equal to the display's does not slip to every other refresh.
/// A frame up to a millisecond early counts as on time; one drawn before
/// that (something else asked for it) keeps the beat; and after a pause
/// the beat starts again from now rather than rushing to catch up.
fn next_beat(due: f64, now: f64, interval: f64) -> f64 {
    if now + 0.001 < due {
        due
    } else if now - due > interval {
        now + interval
    } else {
        due + interval
    }
}

/// An animated busy indicator: the look's spinner, which steps ten times a
/// second (`motion::STEPPED_FPS`, fastframe-ui's default for every
/// indicator without a value). It holds still in a background window and
/// under reduced motion, and asks for no frames there. It is `size` points
/// square, as callers lay out its room (fastframe-ui's own sides come in
/// only four sizes, 12, 14, 16 and 24 points), in the control size nearest
/// below it.
pub fn spinner(ui: &mut egui::Ui, size: f32, color: Color32) -> Response {
    let step = if size < 13.0 {
        fastframe_ui::Size::XSmall
    } else if size < 15.0 {
        fastframe_ui::Size::Small
    } else if size < 20.0 {
        fastframe_ui::Size::Medium
    } else {
        fastframe_ui::Size::Large
    };
    ui.add(
        fastframe_ui::Progress::new()
            .color(color)
            .size(step)
            .width(size),
    )
}

/// Truncated single-line text in a given font and colour.
pub fn text(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    text_with_sense(ui, text, font, color, Sense::hover())
}

pub fn draggable_text(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    text_with_sense(ui, text, font, color, Sense::click_and_drag())
}

fn text_with_sense(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
    sense: Sense,
) -> Response {
    let text = text.into();
    if crate::bidi::is_rtl(&text) {
        // Laid out here so a cut lands at the reading end, on the left.
        let galley = crate::bidi::layout(
            ui.painter(),
            &text,
            font,
            color,
            ui.available_width(),
            1,
            Some(crate::bidi::ELLIPSIS),
        );
        return ui.add(egui::Label::new(galley).selectable(false).sense(sense));
    }
    ui.add(
        egui::Label::new(egui::RichText::new(text).font(font).color(color))
            .truncate()
            .selectable(false)
            .sense(sense),
    )
}

/// Single-line text that acts like a link: underlines on hover, clickable.
pub fn link(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    link_with_sense(ui, text, font, color, Sense::click())
}

pub fn draggable_link(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    link_with_sense(ui, text, font, color, Sense::click_and_drag())
}

fn link_with_sense(
    ui: &mut egui::Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
    sense: Sense,
) -> Response {
    let text = text.into();
    let response = if crate::bidi::is_rtl(&text) {
        let galley = crate::bidi::layout(
            ui.painter(),
            &text,
            font,
            color,
            ui.available_width(),
            1,
            Some(crate::bidi::ELLIPSIS),
        );
        ui.add(egui::Label::new(galley).selectable(false).sense(sense))
    } else {
        ui.add(
            egui::Label::new(egui::RichText::new(text.clone()).font(font).color(color))
                .truncate()
                .selectable(false)
                .sense(sense),
        )
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), &text));
    focus_ring(ui, &response);
    if response.hovered() {
        let rect = response.rect;
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, color));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn section_title(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    // Spindle: section headings a clear step under the page title.
    text(ui, label, bold(20.0), palette.text)
}

pub fn subtle(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    text(ui, label, regular(13.0), palette.secondary)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Spindle: whatever size a line names, letters come in seven sizes up to
    /// a page's title, and an icon in two.
    #[test]
    fn text_and_icons_keep_to_their_sizes() {
        let steps = || (0..=60).map(|half| half as f32 * 0.5);
        let mut text: Vec<f32> = steps().map(text_size).collect();
        text.dedup();
        assert_eq!(text, [10.0, 12.0, 13.0, 14.0, 16.0, 20.0, 28.0]);
        let mut icons: Vec<f32> = steps()
            .filter(|size| (13.0..=22.0).contains(size))
            .map(icon_size)
            .collect();
        icons.dedup();
        assert_eq!(icons, [16.0, 20.0]);
        // A size on the scale stays as it is, and so does a big name.
        for size in text.into_iter().chain([40.0, 56.0]) {
            assert_eq!(text_size(size), size);
            assert_eq!(regular(size).size, size);
        }
        assert_eq!(bold_exact(23.0).size, 23.0);
    }

    /// The play disc's hover follows the palette's text (#1426): the
    /// built-in dark theme's is white as it always was, a custom theme's
    /// stays that theme's colour, and a light palette keeps its text.
    #[test]
    fn the_play_discs_hover_follows_the_palettes_text() {
        assert_eq!(Palette::dark().text_hover(), Color32::WHITE);
        assert_eq!(Palette::light().text_hover(), Palette::light().text);

        let red = Palette {
            text: Color32::from_rgb(0xff, 0x00, 0x3c),
            ..Palette::dark()
        };
        let hover = red.text_hover();
        assert_ne!(hover, Color32::WHITE);
        assert_eq!((hover.r(), hover.g()), (0xff, 0x00), "{hover:?}");
        assert!(hover.b() >= 0x3c && hover.b() < 0x50, "{hover:?}");
    }

    /// The logo drawn in the app is the app icon's own picture, not a
    /// disc in the theme's accent colour: it uploads the icon's pixels.
    #[test]
    fn the_logo_in_the_app_is_the_app_icon() {
        // #given the logo drawn 40 points wide at twice the pixel density
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(2.0);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            logo(ui, egui::pos2(40.0, 40.0), 40.0);
        });

        // #then the frame uploads the icon rasterised at that size
        let uploaded = output
            .textures_delta
            .set
            .values()
            .flat_map(|deltas| deltas.iter())
            .find_map(|delta| match &delta.image {
                egui::ImageData::Color(image) if image.resolution() == [84, 84] => {
                    Some(image.clone())
                }
                _ => None,
            })
            .expect("the logo's texture");
        let icon = crate::util::app_icon_rgba(84);
        for (x, y) in [(42, 10), (47, 42), (42, 4)] {
            let expected = &icon[(y * 84 + x) * 4..(y * 84 + x) * 4 + 4];
            let got = uploaded.pixels()[y * 84 + x].to_srgba_unmultiplied();
            assert_eq!(&got[..], expected, "pixel {x},{y}");
        }
        output.textures_delta.clear();
    }

    /// A button placed in its cell (`icon_button_in_cell`,
    /// `circle_button_in_cell`) senses, hovers and paints as it did in a
    /// centred, justified child Ui over the cell, where the transport's
    /// buttons and a song row's Like and More sat before.
    #[test]
    fn a_button_in_its_cell_matches_one_in_a_centred_child() {
        type Draw = dyn Fn(&mut egui::Ui, Rect) -> Response;
        // The last of a few frames: the button's rect, whether the pointer
        // hovers it, and what it painted.
        fn frame(pixels_per_point: f32, pointer: egui::Pos2, draw: &Draw) -> (Rect, bool, String) {
            let ctx = egui::Context::default();
            install(&ctx);
            let cell = Rect::from_min_size(egui::pos2(40.3, 20.7), egui::vec2(29.0, 36.0));
            let mut last = None;
            for _ in 0..3 {
                let mut input = egui::RawInput::default();
                input
                    .viewports
                    .entry(egui::ViewportId::ROOT)
                    .or_default()
                    .native_pixels_per_point = Some(pixels_per_point);
                input.events.push(egui::Event::PointerMoved(pointer));
                let mut drawn = None;
                let mut output = ctx.run_ui(input, |ui| {
                    let response = draw(ui, cell);
                    drawn = Some((response.rect, response.hovered()));
                });
                output.textures_delta.clear();
                let (rect, hovered) = drawn.expect("drawn");
                last = Some((rect, hovered, format!("{:?}", output.shapes)));
            }
            last.expect("a frame")
        }
        let child = |ui: &mut egui::Ui, cell: Rect| {
            ui.new_child(egui::UiBuilder::new().max_rect(cell).layout(
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
            ))
        };
        let id = egui::Id::unique("in-cell-test");
        let white = Color32::WHITE;
        let grey = Color32::GRAY;
        let icon_child: &Draw = &move |ui, cell| {
            icon_button(
                &mut child(ui, cell),
                Icon::Shuffle,
                17.0,
                grey,
                white,
                "Shuffle",
            )
        };
        let icon_in_cell: &Draw = &move |ui, cell| {
            icon_button_in_cell(
                ui,
                id,
                cell,
                Icon::Shuffle,
                17.0,
                grey,
                white,
                false,
                "Shuffle",
            )
        };
        let disc_child: &Draw = &move |ui, cell| {
            circle_button(
                &mut child(ui, cell),
                Icon::PlayFilled,
                29.0,
                white,
                grey,
                grey,
                "Play",
            )
        };
        let disc_in_cell: &Draw = &move |ui, cell| {
            circle_button_in_cell(
                ui,
                id,
                cell,
                Icon::PlayFilled,
                29.0,
                white,
                grey,
                grey,
                "Play",
            )
        };
        for pixels_per_point in [1.0, 1.5] {
            // The cell's corner, outside the button but inside its cell,
            // and far away.
            for pointer in [egui::pos2(41.0, 21.5), egui::pos2(300.0, 300.0)] {
                for (before, after) in [(icon_child, icon_in_cell), (disc_child, disc_in_cell)] {
                    assert_eq!(
                        frame(pixels_per_point, pointer, before),
                        frame(pixels_per_point, pointer, after),
                        "at {pixels_per_point}x, pointer at {pointer:?}"
                    );
                }
            }
        }
    }

    /// Palette files name the sixteen colours every app shares and
    /// Spindle's own `tint`, and only those: a typo is an invalid file,
    /// not an ignored colour.
    #[test]
    fn palette_files_set_every_base_colour() {
        use fastframe_theme::Palette as _;
        for name in fastframe_theme::BASE_COLORS.iter().chain(&["tint"]) {
            let mut palette = Palette::dark();
            assert!(palette.set(name, Color32::from_rgb(1, 2, 3)), "{name}");
            assert_ne!(palette, Palette::dark(), "{name}");
        }
        assert!(!Palette::dark().set("typo", Color32::RED));
        assert_eq!(Palette::dark().tint, Color32::TRANSPARENT);
        assert_eq!(Palette::light().tint, Color32::TRANSPARENT);
        let light: Palette =
            fastframe_theme::parse_palette(r##"{"base":"light","colors":{"accent":"#8c3fa5"}}"##)
                .unwrap();
        assert!(!light.dark);
        assert_eq!(light.accent, Color32::from_rgb(140, 63, 165));
        assert_eq!(light.window, Palette::light().window);
    }

    /// Ristretto's brown window must not open blue-grey menus.
    #[test]
    fn menus_follow_a_palette_that_leaves_overlay_out() {
        let shared: Palette = fastframe_theme::presets::themes()
            .find(|theme: &CustomTheme| theme.filename == "Ristretto.json")
            .unwrap()
            .palette;
        let [r, _, b, _] = shared.overlay.to_array();
        assert!(r > b, "{:?}", shared.overlay);
        assert_ne!(shared.overlay, Palette::dark().overlay);

        let latte: Palette = fastframe_theme::parse_palette(
            r##"{"base":"light","colors":{"window":"#eff1f5","panel":"#edeff3"}}"##,
        )
        .unwrap();
        assert_eq!(latte.overlay, latte.panel);

        let own: Palette = fastframe_theme::parse_palette(
            r##"{"colors":{"window":"#2c2525","overlay":"#010203"}}"##,
        )
        .unwrap();
        assert_eq!(own.overlay, Color32::from_rgb(1, 2, 3));
        let accent_only: Palette =
            fastframe_theme::parse_palette(r##"{"colors":{"accent":"#8c3fa5"}}"##).unwrap();
        assert_eq!(accent_only.overlay, Palette::dark().overlay);
    }

    /// Compared line by line: a Windows checkout may turn the files' line
    /// endings into CRLF, which no Linux package ships.
    #[test]
    fn the_shipped_omarchy_files_are_the_shared_ones() {
        let lines = |text: &str| text.replace("\r\n", "\n");
        assert_eq!(
            lines(include_str!("../contrib/omarchy/spindle-theme")),
            lines(&fastframe_theme::omarchy::hook_script("spindle"))
        );
        // The first template was the shared one, so an unchanged copy of it
        // is recognised and upgraded.
        assert_eq!(
            lines(include_str!("omarchy_template_v1.json.tpl")),
            lines(fastframe_theme::omarchy::BASE_TEMPLATE)
        );
    }

    /// Spindle's own template takes Omarchy's semantic shades: the panels
    /// its darker background, selections its selection, outlines its muted
    /// colour, menus its lighter background.
    #[test]
    fn the_omarchy_template_uses_the_themes_own_shades() {
        let colors = "accent\t#7fbbb3\nbackground\t#2d353b\ndark_background\t#21272c\n\
            darker_background\t#181d20\nlighter_background\t#343f44\nforeground\t#d3c6aa\n\
            muted\t#475258\nselection\t#3d484d\nred\t#e67e80\nyellow\t#dbbc7f\nmode\tdark\n";
        let text = fastframe_theme::omarchy::render_seed::<Palette>(
            include_str!("../contrib/omarchy/spindle.json.tpl"),
            colors,
        )
        .unwrap();
        let palette: Palette = fastframe_theme::parse_palette(&text).unwrap();
        assert!(palette.dark);
        assert_eq!(palette.window, Color32::from_rgb(0x2d, 0x35, 0x3b));
        assert_eq!(palette.panel, Color32::from_rgb(0x21, 0x27, 0x2c));
        assert_eq!(palette.surface_active, Color32::from_rgb(0x3d, 0x48, 0x4d));
        assert_eq!(palette.outline, Color32::from_rgb(0x3a, 0x44, 0x4a));
        assert_eq!(palette.accent, Color32::from_rgb(0x7f, 0xbb, 0xb3));
        assert!(palette.tint.a() > 0 && palette.tint.a() < 64);
        assert!(palette.shadow.a() < 255);
    }

    #[test]
    fn every_catalog_problem_has_a_sentence() {
        let catalog = Catalog::default();
        assert_eq!(catalog_detail(&catalog, Locale::English, None), "");
        assert!(
            catalog_detail(&catalog, Locale::English, Some("gone.json")).contains("last usable")
        );
    }

    /// A palette replaces egui's visuals, which must not take back the
    /// desktop's text rendering: on Linux, linear coverage in both themes.
    #[test]
    fn palettes_keep_the_desktops_text_rendering() {
        for palette in [Palette::dark(), Palette::light()] {
            let ctx = egui::Context::default();
            apply(&ctx, &palette);
            let options = ctx.global_style().visuals.text_options;
            assert_eq!(
                options.color_transfer_function,
                text_rendering().color_transfer_function(palette.dark),
                "dark: {}",
                palette.dark
            );
            if cfg!(target_os = "linux") {
                assert_eq!(
                    options.color_transfer_function,
                    egui::epaint::FontColorTransferFunction::Off
                );
            }
            assert!(options.subpixel_binning);
        }
    }

    /// Native desktop apps keep the arrow over buttons and switch to the
    /// hand only over links (#508).
    /// An icon button keeps the control height of its size, whatever the
    /// icon's size: a 26-point icon sits in a 38-point square, as the
    /// player's controls always did, and a 17-point one (the heart) in 28.
    #[test]
    fn icon_buttons_keep_their_control_height() {
        let ctx = egui::Context::default();
        install(&ctx);
        let palette = Palette::dark();
        apply(&ctx, &palette);
        let mut sides = Vec::new();
        for _ in 0..2 {
            sides.clear();
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                for (icon, size) in [(Icon::Heart, 17.0), (Icon::Shuffle, 26.0)] {
                    let rect =
                        icon_button(ui, icon, size, palette.secondary, palette.text, "").rect;
                    sides.push((rect.width(), rect.height()));
                }
            });
            output.textures_delta.clear();
        }
        assert_eq!(sides, [(28.0, 28.0), (38.0, 38.0)]);
    }

    #[test]
    fn only_links_show_the_hand_cursor() {
        let ctx = egui::Context::default();
        install(&ctx);
        let palette = Palette::dark();
        let draw = |ctx: &egui::Context, pointer: Option<egui::Pos2>| {
            let mut rects = (
                egui::Rect::NOTHING,
                egui::Rect::NOTHING,
                egui::Rect::NOTHING,
            );
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                events: pointer
                    .map(|at| vec![egui::Event::PointerMoved(at)])
                    .unwrap_or_default(),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                rects.0 = pill_button(ui, &palette, "Play", true).rect;
                rects.1 = link(ui, "Bonobo", regular(14.0), palette.text).rect;
                rects.2 = icon_button(
                    ui,
                    Icon::Heart,
                    17.0,
                    palette.secondary,
                    palette.text,
                    "Save",
                )
                .rect;
            });
            output.textures_delta.clear();
            (rects, output.platform_output.cursor_icon)
        };
        draw(&ctx, None);
        let ((button, link_rect, icon), _) = draw(&ctx, None);
        let (_, over_button) = draw(&ctx, Some(button.center()));
        assert_eq!(over_button, egui::CursorIcon::Default);
        let (_, over_icon) = draw(&ctx, Some(icon.center()));
        assert_eq!(over_icon, egui::CursorIcon::Default);
        let (_, over_link) = draw(&ctx, Some(link_rect.center()));
        assert_eq!(over_link, egui::CursorIcon::PointingHand);
    }

    #[test]
    fn a_local_palette_keeps_spindles_widget_style_local() {
        let ctx = egui::Context::default();
        apply(&ctx, &Palette::light());
        let dark = Palette::dark();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            apply_local(ui, &dark);
            let style = ui.style();
            assert!(style.visuals.dark_mode);
            assert_eq!(
                style.visuals.widgets.inactive.corner_radius,
                CornerRadius::same(RADIUS_SMALL + 2)
            );
            assert_eq!(
                style.visuals.selection.stroke,
                Stroke::new(1.0, dark.accent)
            );
            assert_eq!(style.spacing.button_padding, Vec2::new(12.0, 6.0));
        });
        output.textures_delta.clear();
        assert!(!ctx.global_style().visuals.dark_mode);
    }

    #[test]
    fn fonts_install_and_layout_emojis() {
        let ctx = egui::Context::default();
        install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let galley = ui.painter().layout_no_wrap(
                "Rosewood 🔥 Otomo 🎵 ❤️ 🚀".to_string(),
                regular(14.0),
                Color32::WHITE,
            );
            assert!(galley.rows[0].glyphs.len() >= 5);
        });
        output.textures_delta.clear();
    }

    /// The monochrome emoji face comes right after Inter at every weight
    /// and in the monospace family, ahead of egui's own emoji pair.
    #[test]
    fn the_emoji_face_follows_inter_everywhere() {
        let ctx = egui::Context::default();
        install(&ctx);
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let fonts = ctx.fonts(|fonts| fonts.definitions().clone());
        for weight in fastframe_fonts::Weight::ALL {
            let family = &fonts.families[&weight.family()];
            assert_eq!(family[..2], [weight.name(), "noto_emoji"], "{weight:?}");
        }
        assert_eq!(
            fonts.families[&egui::FontFamily::Monospace][1],
            "noto_emoji"
        );
    }

    #[test]
    fn fonts_install_and_layout_mixed_cjk() {
        let ctx = egui::Context::default();
        install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let galley = ui.painter().layout_no_wrap(
                "Track 87: 恋におちて -Fall in love- (Live)".to_string(),
                regular(14.0),
                Color32::WHITE,
            );
            assert!(!galley.rows.is_empty());
            assert!(galley.rows[0].glyphs.len() >= 10);
        });
        output.textures_delta.clear();
    }

    /// An animation asking for its next frame in 33 ms gets it in 33 ms, not
    /// in the 16 ms left after egui's predicted frame.
    #[test]
    fn a_timed_repaint_waits_the_whole_interval() {
        let ctx = egui::Context::default();
        let delays = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = std::sync::Arc::clone(&delays);
        ctx.set_request_repaint_callback(move |info| seen.lock().unwrap().push(info.delay));
        repaint_after(&ctx, std::time::Duration::from_millis(33));
        let delays = delays.lock().unwrap();
        assert_eq!(delays.len(), 1);
        let ms = delays[0].as_secs_f64() * 1_000.0;
        assert!((ms - 33.0).abs() < 0.5, "{ms} ms");
    }

    /// Frames `add` draws in two seconds with no input, the next coming
    /// when egui's repaint delay says, in a focused window or not.
    pub(crate) fn frames_in_two_seconds(focused: bool, mut add: impl FnMut(&mut egui::Ui)) -> u32 {
        let ctx = egui::Context::default();
        crate::look::apply(&ctx, &Palette::dark());
        let mut time = 0.0;
        let mut frames = 0;
        while time < 2.0 {
            let mut input = egui::RawInput {
                time: Some(time),
                focused,
                ..Default::default()
            };
            input
                .viewports
                .entry(egui::ViewportId::ROOT)
                .or_default()
                .focused = Some(focused);
            let mut output = ctx.run_ui(input, |ui| add(ui));
            output.textures_delta.clear();
            frames += 1;
            let delay = output
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .map_or(std::time::Duration::MAX, |viewport| viewport.repaint_delay);
            if delay == std::time::Duration::MAX {
                break;
            }
            time += delay.as_secs_f64().max(0.001);
        }
        frames
    }

    /// Both spinners, the bare one and the one in a circle, step ten times
    /// a second, fastframe-ui's default for an indicator without a value
    /// now that Spindle keeps no spinner style of its own, and draw no
    /// more frames than that; in a background window they hold still and
    /// ask for none once drawn.
    #[test]
    fn the_spinners_step_at_ten_frames_a_second() {
        let spinners: [fn(&mut egui::Ui); 2] = [
            |ui| {
                spinner(ui, 16.0, Color32::WHITE);
            },
            |ui| {
                circle_spinner(ui, 32.0, Color32::BLACK, Color32::WHITE, "Loading");
            },
        ];
        for add in spinners {
            let frames = frames_in_two_seconds(true, add);
            assert!((19..=23).contains(&frames), "{frames} frames in 2 s");
            let frames = frames_in_two_seconds(false, add);
            assert!(frames <= 3, "{frames} frames in 2 s in the background");

            // Once settled, the indicator is what asks for the next frame,
            // a tenth of a second on from the last step.
            let ctx = egui::Context::default();
            crate::look::apply(&ctx, &Palette::dark());
            let mut frame = fastframe_ui::motion::RequestedFrame::default();
            for time in [1.0, 1.02, 1.04, 1.06] {
                let input = egui::RawInput {
                    time: Some(time),
                    focused: true,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, add);
                frame = fastframe_ui::motion::requested_frame(&ctx, &output);
                output.textures_delta.clear();
            }
            let next = frame.indicator.expect("the spinner asked for a frame");
            assert!(
                next.abs_diff(std::time::Duration::from_millis(40))
                    < std::time::Duration::from_millis(1),
                "{next:?}"
            );
            assert_eq!(frame.delay, frame.indicator);
        }
    }

    /// A visualiser nobody can see asks for no frames at all.
    #[test]
    fn an_unseen_visualiser_asks_for_no_frame() {
        let ctx = egui::Context::default();
        let asked = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let seen = std::sync::Arc::clone(&asked);
        ctx.set_request_repaint_callback(move |_| {
            seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        });
        visualiser_frame(&ctx, None);
        assert_eq!(asked.load(std::sync::atomic::Ordering::Relaxed), 0);
        visualiser_frame(&ctx, Some(30));
        assert_eq!(asked.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    /// Frames drawn in one second of a display refreshing `hz` times, when
    /// the visualiser asks for `rate`: each frame lands on the first refresh
    /// at or after it is due.
    fn frames_in_a_second(hz: u32, rate: u32) -> u32 {
        let refresh = 1.0 / f64::from(hz);
        let interval = 1.0 / f64::from(rate);
        let mut due = 0.0;
        let mut drawn = 0;
        for tick in 0..hz {
            let now = f64::from(tick) * refresh;
            if now + 0.001 >= due {
                drawn += 1;
                due = next_beat(due, now, interval);
            }
        }
        drawn
    }

    /// The beat holds the rate asked for whether or not the display divides
    /// it, and a rate equal to the display's draws every refresh.
    #[test]
    fn the_visualiser_keeps_its_beat_on_any_display() {
        assert_eq!(frames_in_a_second(144, 144), 144, "no slipped refreshes");
        assert_eq!(frames_in_a_second(60, 60), 60);
        assert_eq!(frames_in_a_second(144, 72), 72);
        let sixty = frames_in_a_second(144, 60);
        assert!((59..=61).contains(&sixty), "60 on 144 Hz drew {sixty}");
        let thirty = frames_in_a_second(165, 30);
        assert!((29..=31).contains(&thirty), "30 on 165 Hz drew {thirty}");
        assert_eq!(frames_in_a_second(60, 144), 60, "never above the display");
    }

    /// A frame something else asked for keeps the beat, and a pause starts
    /// it again from now instead of rushing frames to catch up.
    #[test]
    fn the_visualiser_beat_ignores_extra_frames_and_restarts_after_a_pause() {
        let interval = 1.0 / 60.0;
        assert_eq!(next_beat(1.0, 0.99, interval), 1.0, "early frame");
        assert_eq!(next_beat(1.0, 1.0, interval), 1.0 + interval);
        assert_eq!(
            next_beat(1.0, 5.0, interval),
            5.0 + interval,
            "after a pause"
        );
    }

    /// Embedded SVG icons rendered at multiple sizes stay cached across passes
    /// instead of being evicted when a hover-only size temporarily disappears.
    #[test]
    fn svg_icon_textures_stay_cached_across_passes() {
        let ctx = egui::Context::default();
        install(&ctx);
        let uri = Icon::PlayFilled.uri();
        let opts = egui::TextureOptions::LINEAR;
        let large = egui::load::SizeHint::Size {
            width: 24,
            height: 24,
            maintain_aspect_ratio: true,
        };
        let hover = egui::load::SizeHint::Size {
            width: 18,
            height: 18,
            maintain_aspect_ratio: true,
        };

        let load_id = |size: egui::load::SizeHint| match ctx.try_load_texture(uri, opts, size) {
            Ok(egui::load::TexturePoll::Ready { texture }) => texture.id,
            Ok(egui::load::TexturePoll::Pending { .. }) => {
                panic!("expected ready SVG icon texture, got Pending")
            }
            Err(err) => panic!("expected ready SVG icon texture, got error: {err}"),
        };

        let large_id = load_id(large);
        let hover_id = load_id(hover);
        assert_ne!(large_id, hover_id);

        // Advance several passes using only the large size; the hover size
        // must keep the exact same TextureId without re-uploading.
        for _ in 0..4 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |_ui| {
                assert_eq!(load_id(large), large_id);
            });
            out.textures_delta.clear();
        }
        assert_eq!(load_id(hover), hover_id);
    }

    /// Draws a play disc's spinner in one frame at `time` (or nothing, for a
    /// frame that shows the button instead), and answers the alpha its arc is
    /// drawn with, or `None` when it draws no arc.
    fn spinner_alpha(ctx: &egui::Context, time: f64, drawn: bool) -> Option<u8> {
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            if drawn {
                circle_spinner(ui, 36.0, Color32::WHITE, Color32::BLACK, "");
            }
        });
        output.textures_delta.clear();
        fn arc_alpha(shape: &egui::Shape) -> Option<u8> {
            match shape {
                egui::Shape::Vec(shapes) => shapes.iter().find_map(arc_alpha),
                egui::Shape::Path(path) => match path.stroke.color {
                    egui::epaint::ColorMode::Solid(color) => Some(color.a()),
                    egui::epaint::ColorMode::UV(_) => None,
                },
                _ => None,
            }
        }
        output
            .shapes
            .iter()
            .find_map(|clipped| arc_alpha(&clipped.shape))
    }

    /// A play button's spinner fades its arc in, so an answer that comes
    /// within a frame or two never flashes a dark arc on the disc.
    #[test]
    fn a_play_spinner_fades_its_arc_in() {
        // #given a spinner that first shows at 10 s
        let ctx = egui::Context::default();

        // #then its arc is invisible on that frame, faint soon after, and
        // fully drawn once it has had time to fade in
        assert_eq!(spinner_alpha(&ctx, 10.0, true), Some(0), "first frame");
        let partway = spinner_alpha(&ctx, 10.06, true).expect("an arc");
        assert!(
            (1..255).contains(&partway),
            "a faint arc, got alpha {partway}"
        );
        assert_eq!(spinner_alpha(&ctx, 10.2, true), Some(255), "faded in");
        assert_eq!(spinner_alpha(&ctx, 11.0, true), Some(255), "stays drawn");
    }

    /// Each wait fades in its own arc: a spinner that went away for a frame
    /// starts again from nothing rather than coming back fully drawn.
    #[test]
    fn a_play_spinner_starts_over_after_the_button_returns() {
        // #given a spinner that faded in fully, then gave way to the button
        let ctx = egui::Context::default();
        spinner_alpha(&ctx, 10.0, true);
        assert_eq!(spinner_alpha(&ctx, 10.5, true), Some(255));
        spinner_alpha(&ctx, 10.6, false);

        // #then the next wait starts with an invisible arc again
        assert_eq!(spinner_alpha(&ctx, 10.7, true), Some(0));
    }
}
