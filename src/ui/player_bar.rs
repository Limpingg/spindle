//! The now-playing bar along the bottom of the window.

use egui::emath::GuiRounding as _;
use egui::{Align, Color32, Frame, Layout, Margin, Rect, Sense, UiBuilder, Vec2, pos2, vec2};

use crate::app::{App, NowPlaying};
use crate::i18n::gettext;
use crate::model::{Action, DragTrack, Page};
use crate::player::RepeatMode;
use crate::theme::{self, Icon};
use crate::util;

use super::widgets::{SliderEvent, thin_slider, thin_slider_at};

/// How much of the playing art's tint the bar's fill carries.
const TINT_STRENGTH: f32 = 0.12;
/// How long the bar takes to cross over to a new song's tint.
const TINT_FADE_SECONDS: f32 = 0.45;
const TINT_SESSION_ID: &str = "player-bar-tint-session";
/// The Add to playlist menu the plus by the title opens.
const ADD_POPUP_ID: &str = "player-bar-add-to-playlist";
/// How strongly the visualizer shows through behind the controls: the
/// spectrum's bars fade from their foot to their top, with a glow around
/// them, a brighter cap above, and a pulse along the foot with the bass.
const SPECTRUM_ALPHA: (f32, f32) = (0.28, 0.08);
const GLOW_ALPHA: f32 = 0.12;
const PEAK_ALPHA: f32 = 0.7;
const PULSE_ALPHA: f32 = 0.35;
/// The peak cap's thickness, and its gap above the band.
const PEAK_HEIGHT: f32 = 2.0;
const PEAK_GAP: f32 = 2.0;
/// The waveform's line, as layers from the widest glow to the core, the
/// shading under it, and its mirrored echo.
const WAVE_LAYERS: [(f32, f32); 3] = [(9.0, 0.06), (4.0, 0.16), (1.6, 0.85)];
const WAVE_FILL_ALPHA: f32 = 0.14;
const WAVE_ECHO_ALPHA: f32 = 0.18;
/// How much more strongly the visualizer paints over a light bar.
const LIGHT_STRENGTH: f32 = 1.5;
/// The gap between spectrum bars.
const SPECTRUM_GAP: f32 = 2.0;

/// Forget this bar's animation session while the sign-in screen is shown.
pub(crate) fn end_tint_session(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<u64>(egui::Id::unique(TINT_SESSION_ID)));
}

/// Spindle: the green strip under the player bar while a Jam runs or the
/// music plays on another device, as in Spotify: the Jam, then where the
/// sound is. Each half opens its own window.
/// The strip's band and words: the accent mixed a fifth into the bar's own
/// colour, and the accent (a deeper green on the light theme, where the
/// bright one fails contrast on a pale band).
/// Spindle: the dot under a player bar button whose panel is open, as
/// Spotify has it, so the state does not rest on colour alone.
fn active_dot(ui: &egui::Ui, button: Rect, color: egui::Color32) {
    ui.painter()
        .circle_filled(pos2(button.center().x, button.bottom() + 3.0), 2.0, color);
}

fn strip_colors(palette: &theme::Palette) -> (egui::Color32, egui::Color32) {
    let mix = |a: u8, b: u8, t: f32| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    let (base, accent) = (palette.gutter(), palette.accent);
    let t = if palette.dark { 0.22 } else { 0.16 };
    let fill = egui::Color32::from_rgb(
        mix(base.r(), accent.r(), t),
        mix(base.g(), accent.g(), t),
        mix(base.b(), accent.b(), t),
    );
    if palette.dark && palette.accent != theme::Palette::dark().accent {
        // Spindle: a theme with an accent of its own (a song's colours, a
        // picked accent, Igor's pink) gets a band in that colour, not
        // bottle green under pink words.
        (fill, palette.accent)
    } else if palette.dark {
        // Spindle: a calm band for long sessions, light green words.
        // One green family: the Connect card's surface and the brand
        // green for words and icon.
        (
            egui::Color32::from_rgb(0x13, 0x26, 0x1b),
            palette.accent,
        )
    } else {
        // A clear green band with deep green words (6.6:1) on the light
        // theme, where a mix into the grey bar came out grey.
        (
            egui::Color32::from_rgb(0xe4, 0xf2, 0xe8),
            egui::Color32::from_rgb(0x13, 0x69, 0x2f),
        )
    }
}

/// Spindle: the four listening counts (src/listening.rs) as label and
/// value: this session, today, this year, all time.
pub fn listening_pieces(app: &App) -> [(String, String); 4] {
    let locale = app.locale;
    let today = crate::listening::today();
    let year = today.get(..4).unwrap_or("").to_string();
    let tally = |tally: crate::listening::Tally| {
        let songs = if tally.songs == 1 {
            gettext(locale, "1 song").into_owned()
        } else {
            // Translators: {count} is a number of songs.
            gettext(locale, "{count} songs")
                .replace("{count}", &crate::listening::thousands(u64::from(tally.songs)))
        };
        format!("{songs}, {}", crate::listening::time(tally.ms))
    };
    [
        (gettext(locale, "This session").into_owned(), tally(app.listened.session())),
        (gettext(locale, "Today").into_owned(), tally(app.listened.day(&today))),
        (year, tally(app.listened.year(&today))),
        (gettext(locale, "All time").into_owned(), tally(app.listened.all())),
    ]
}

/// Spindle: the right-click menu of the listening counts, wherever they
/// sit: move them, hide them, or open the full window.
pub fn listening_menu(app: &mut App, response: &egui::Response) {
    let palette = app.palette;
    let locale = app.locale;
    fastframe_ui::Menu::new().show_context(response, |ui| {
        let (label, sidebar) = if app.settings.listening_in_sidebar {
            (gettext(locale, "Move to the bottom of the window"), false)
        } else {
            (gettext(locale, "Move to the sidebar"), true)
        };
        if super::widgets::menu_item(ui, &palette, Some(Icon::PanelLeft), &label) {
            app.settings.listening_in_sidebar = sidebar;
            app.actions.push(Action::SettingsChanged);
        }
        if super::widgets::menu_item(
            ui,
            &palette,
            Some(Icon::EyeOff),
            &gettext(locale, "Hide listening stats"),
        ) {
            app.settings.listening_line = false;
            app.actions.push(Action::SettingsChanged);
            app.toast(gettext(
                locale,
                "Listening stats hidden. They stay in the profile menu.",
            ));
        }
        if super::widgets::menu_item(
            ui,
            &palette,
            Some(Icon::Info),
            &gettext(locale, "Open listening stats"),
        ) {
            app.actions
                .push(Action::ShowDialog(crate::model::Dialog::ListeningStats));
        }
    });
}

const LISTENING_TIP: &str = "Songs count once they play 30 seconds, as Spotify counts a play. Counted on this computer since Spindle 1.0.1, wherever the music plays. Right-click to move or hide.";

/// Spindle: a quiet line across the very bottom of the window with the
/// songs and time played this session, today, this year and in all.
/// Pieces that do not fit a narrow window drop from the right.
pub fn listening_strip(app: &mut App, ui: &mut egui::Ui) {
    if !app.settings.listening_line || app.settings.listening_in_sidebar {
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    let pieces = listening_pieces(app);
    let response = egui::Panel::bottom("listening-strip")
        .exact_size(20.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin::symmetric(theme::KEYLINE, 0)))
        .show(ui, |ui| {
            let label_font = theme::regular(11.5);
            let value_font = theme::medium(11.5);
            let gap = 20.0;
            let room = ui.available_width();
            // The pieces that fit, in order.
            let mut shown = Vec::new();
            let mut width = 0.0;
            for (label, value) in &pieces {
                let label_galley =
                    ui.painter()
                        .layout_no_wrap(label.clone(), label_font.clone(), palette.secondary);
                let value_galley =
                    ui.painter()
                        .layout_no_wrap(value.clone(), value_font.clone(), palette.text);
                let piece = label_galley.size().x + 6.0 + value_galley.size().x;
                let next = width + if shown.is_empty() { 0.0 } else { gap } + piece;
                if next > room {
                    break;
                }
                width = next;
                shown.push((label_galley, value_galley));
            }
            let rect = ui.max_rect();
            let mut x = rect.center().x - width / 2.0;
            let painter = ui.painter();
            for (index, (label, value)) in shown.into_iter().enumerate() {
                if index > 0 {
                    x += gap;
                }
                let y = rect.center().y - label.size().y / 2.0;
                let label_width = label.size().x;
                painter.galley(egui::pos2(x, y), label, palette.secondary);
                x += label_width + 6.0;
                let value_width = value.size().x;
                painter.galley(egui::pos2(x, y), value, palette.text);
                x += value_width;
            }
            ui.allocate_rect(rect, egui::Sense::click())
                .on_hover_text(gettext(locale, LISTENING_TIP))
        })
        .inner;
    listening_menu(app, &response);
}

/// Spindle: the listening counts at the foot of the sidebar, one per line,
/// when the listener moved them there.
pub fn listening_sidebar(app: &mut App, ui: &mut egui::Ui) {
    if !app.settings.listening_line || !app.settings.listening_in_sidebar {
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    let pieces = listening_pieces(app);
    let row = 16.0;
    let response = egui::Panel::bottom("sidebar-listening")
        .exact_size(row * pieces.len() as f32 + 12.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin {
            left: 10,
            right: 10,
            top: 8,
            bottom: 4,
        }))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter();
            for (index, (label, value)) in pieces.iter().enumerate() {
                let y = rect.top() + row * index as f32 + row / 2.0;
                painter.text(
                    egui::pos2(rect.left(), y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    theme::regular(11.5),
                    palette.secondary,
                );
                painter.text(
                    egui::pos2(rect.right(), y),
                    egui::Align2::RIGHT_CENTER,
                    value,
                    theme::medium(11.5),
                    palette.text,
                );
            }
            ui.allocate_rect(rect, egui::Sense::click())
                .on_hover_text(gettext(locale, LISTENING_TIP))
        })
        .inner;
    listening_menu(app, &response);
}

pub fn connect_strip(app: &mut App, ui: &mut egui::Ui) {
    let jam = matches!(app.jam, crate::model::JamState::Live(_));
    let remote = app
        .now_playing()
        .filter(|now| !now.local && !app.targets_own_soloist());
    if !jam && remote.is_none() {
        return;
    }
    #[cfg(test)]
    if app.hide_connect_strip {
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    // Spindle: a soft green band with green words, not a full accent band:
    // it sits at the bottom of every page for as long as another device
    // plays, so it must not outshout the page.
    let (fill, ink) = strip_colors(&palette);
    let mark = if palette.dark { palette.accent } else { ink };
    let (device, kind) = match &remote {
        Some(now) => (
            now.device_name
                .clone()
                .unwrap_or_else(|| gettext(locale, "Another device").into_owned()),
            now.device_kind.clone().unwrap_or_default(),
        ),
        None => (app.settings.device_name.clone(), "computer".to_string()),
    };
    egui::Panel::bottom("connect-strip")
        .exact_size(24.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(fill)
                .inner_margin(Margin::symmetric(theme::KEYLINE, 0)),
        )
        .show(ui, |ui| {
            // Spindle: a status line read left to right from under the
            // cover: where the sound is, then the Jam.
            ui.with_layout(
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let label = if remote.is_some() {
                        // Translators: {device} is the name of the device playing the music.
                        gettext(locale, "Playing on {device}").replace("{device}", &device)
                    } else {
                        device.clone()
                    };
                    let device_response = ui
                        .scope(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            theme::icon(
                                ui,
                                crate::ui::devices::device_icon(&kind),
                                14.0,
                                mark,
                            );
                            theme::text(ui, &label, theme::medium(12.5), ink);
                        })
                        .response
                        .interact(egui::Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if device_response.clicked() && !app.show_devices {
                        app.actions.push(Action::ToggleDevicesPopup);
                    }
                    if jam {
                        ui.add_space(4.0);
                        let line = ui.available_rect_before_wrap();
                        let x = ui.cursor().min.x;
                        ui.painter().vline(
                            x,
                            (line.center().y - 6.0)..=(line.center().y + 6.0),
                            egui::Stroke::new(1.0, ink.gamma_multiply(0.5)),
                        );
                        ui.add_space(12.0);
                        let owner = app
                            .user
                            .as_ref()
                            .map(|user| user.name().to_string())
                            .unwrap_or_default();
                        // Translators: {name} is the account's display name.
                        let label = gettext(locale, "{name}'s Jam").replace("{name}", &owner);
                        let jam_response = ui
                            .scope(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                theme::icon(ui, Icon::Headphones, 14.0, mark);
                                theme::text(ui, &label, theme::medium(12.5), ink);
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        // Spindle: the Jam opens at the top of the Queue panel.
                        if jam_response.clicked() {
                            if !app.show_queue_panel {
                                app.actions.push(Action::ToggleQueuePanel);
                            }
                            app.actions.push(Action::SetQueueTab(crate::model::QueueTab::Queue));
                        }
                    }
                },
            );
        });
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    // Spindle: the bar sits on the gutter, under the rounded panes.
    // Spindle: one bar colour on every page; a cover's tint showed only on
    // pages that had read that cover's colour.
    let fill = eased_fill(ui.ctx(), palette.gutter(), None);
    egui::Panel::bottom("player-bar")
        .exact_size(theme::PLAYER_BAR_HEIGHT)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(fill)
                // Spindle: on the line all content starts on.
                .inner_margin(Margin::symmetric(theme::KEYLINE, 0)),
        )
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let now = app.now_playing();
            // The whole bar, margins included, behind everything else.
            let behind = rect.expand2(vec2(f32::from(theme::KEYLINE), 0.0));
            if visualizer(app, ui, behind, now.as_ref()) {
                theme::visualiser_frame(ui.ctx(), app.visualiser_fps());
            }
            // Its empty space is the visualizer's control, as Winamp's
            // visualizer was: a click moves to the next mode. The controls
            // drawn after it take their own clicks.
            let empty =
                (app.settings.player_bar_vis_click && app.visualizers_available()).then(|| {
                    ui.interact(
                        behind,
                        ui.scope_id().with("player-bar-visualizer"),
                        Sense::click(),
                    )
                });
            if empty.as_ref().is_some_and(egui::Response::clicked) {
                app.actions.push(Action::CyclePlayerBarVis);
            }
            // Spindle: no rule on top; the gutter under the panes divides.
            let width = rect.width();
            let side = (width * 0.3).clamp(200.0, 420.0);
            let cy = rect.center().y;
            let left = Rect::from_min_max(rect.min, pos2(rect.left() + side, rect.bottom()));
            let center = Rect::from_min_max(
                pos2(rect.left() + side, rect.top()),
                pos2(rect.right() - side, rect.bottom()),
            );

            // egui's cross-axis centring is unreliable across nested layouts of
            // mixed heights, so each region is placed in an explicit band that
            // is sized to its content and centred on the bar's midline.
            now_playing_block(app, ui, left, now.as_ref());

            transport(app, ui, now.as_ref(), center);

            let right_band =
                Rect::from_min_size(pos2(rect.right() - side, cy - 15.0), vec2(side, 30.0));
            let mut right_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(right_band)
                    .layout(Layout::right_to_left(Align::Center)),
            );
            let transport_right = center.center().x + transport_width() / 2.0;
            extras(app, &mut right_ui, now.as_ref(), transport_right);
            // An open tooltip stays while the pointer is inside its widget's
            // rect, and this one spans the bar: offer it only while the empty
            // space itself is hovered, not the controls over it.
            if let Some(empty) = empty
                && empty.hovered()
            {
                empty.on_hover_text_at_pointer(gettext(
                    app.locale,
                    "Click to change the visualizer",
                ));
            }
        });
}

/// Draws the chosen spectrum or waveform of the song playing on this
/// computer across `rect`, in colours drawn from the cover. It reads the
/// same post-equalizer, pre-volume sound as the mini player's visualizer,
/// so the volume never moves it. Returns whether it is still moving.
fn visualizer(app: &mut App, ui: &egui::Ui, rect: Rect, now: Option<&NowPlaying>) -> bool {
    use crate::settings::PlayerBarVis;
    use crate::vis;
    let mode = app.settings.player_bar_vis;
    // Spindle: switched off (the default), nothing is worked out per frame.
    if mode == PlayerBarVis::Off {
        return false;
    }
    let sounding = app.visualizer_sounding(now);
    let dark = ui.visuals().dark_mode;
    let colours = vis_colours(app.now_playing_palette(), app.palette.accent, dark);
    // Over a light bar the same colour paints more strongly, or white
    // would wash it out.
    let strength = if dark { 1.0 } else { LIGHT_STRENGTH };
    let painter = ui.painter().with_clip_rect(rect);
    match mode {
        PlayerBarVis::Off => false,
        PlayerBarVis::Spectrum => {
            if !sounding && app.player_bar_analyser.settled() {
                return false;
            }
            let samples = if sounding {
                app.winamp
                    .tap
                    .window(vis::WIDE_SAMPLES, app.visualizer_lag())
            } else {
                Vec::new()
            };
            let levels = app
                .player_bar_analyser
                .step(&samples, std::time::Instant::now());
            let peaks = app.player_bar_analyser.peaks();
            spectrum(&painter, rect, &levels, &peaks, &colours, strength);
            sounding || !app.player_bar_analyser.settled()
        }
        PlayerBarVis::Waveform => {
            if !sounding {
                return false;
            }
            // Winamp's scope with a column every eight points or so.
            let count = (rect.width() / 8.0).clamp(75.0, 320.0) as usize;
            let samples = app
                .winamp
                .tap
                .window(count * vis::SCOPE_STEP, app.visualizer_lag());
            waveform(
                &painter,
                rect,
                &vis::scope_line(&samples, count),
                &colours,
                strength,
            );
            true
        }
    }
}

/// The visualizer's colours, swept across from the bass to the treble. With
/// colour from album art they are the cover's own: its hues in the cover's
/// order, then its grey, drawn as a plain grey even when it is a near-black
/// with a cast, so the bass and its pulse carry a hue whenever the cover has
/// one. Otherwise they are the theme's accent for the bass, and the same
/// turned a sixth of the way round the colour wheel for the treble. Each hue
/// is made vivid, then all are kept to a band of
/// brightness, so the words the bars pass behind always stand out: no lighter
/// than [`DARK_CEILING`] under the dark theme's white text, no darker than
/// [`LIGHT_FLOOR`] under the light theme's dark text.
fn vis_colours(art: Option<&[[u8; 3]]>, accent: Color32, dark: bool) -> Vec<Color32> {
    use crate::images::has_hue;
    use egui::ecolor::Hsva;
    let keep = |mut colour: Hsva, vivid: bool| {
        colour.s = if vivid { colour.s.max(0.55) } else { 0.0 };
        colour.v = 1.0;
        colour.a = 1.0;
        within_brightness(Color32::from(colour), dark)
    };
    if let Some(art) = art.filter(|art| !art.is_empty()) {
        let colours = |vivid: bool| {
            art.iter()
                .filter(move |&&rgb| has_hue(rgb) == vivid)
                .map(move |&rgb| keep(Hsva::from_srgb(rgb), vivid))
        };
        return colours(true).chain(colours(false)).collect();
    }
    let low = Hsva::from(accent);
    let mut high = low;
    high.h = (high.h + 1.0 / 6.0).fract();
    vec![keep(low, true), keep(high, true)]
}

/// The colour `at` the given fraction of the way along `colours`, from the
/// first at 0 to the last at 1.
fn swept(colours: &[Color32], at: f32) -> Color32 {
    let Some(last) = colours.len().checked_sub(1) else {
        return Color32::TRANSPARENT;
    };
    if last == 0 {
        return colours[0];
    }
    let place = at.clamp(0.0, 1.0) * last as f32;
    let index = (place as usize).min(last - 1);
    colours[index].lerp_to_gamma(colours[index + 1], place - index as f32)
}

/// The most luminance a visualizer colour has under the dark theme, and the
/// band it is kept in under the light theme, as relative luminance from 0
/// to 1. On white the colour must be dark enough to show at all yet light
/// enough that dark words stay clear over it.
const DARK_CEILING: f32 = 0.35;
const LIGHT_FLOOR: f32 = 0.2;
const LIGHT_CEILING: f32 = 0.4;

/// `colour` with its hue kept and its brightness moved into the band the
/// theme's text reads against: darkened towards black when too light,
/// lightened towards white when too dark.
fn within_brightness(colour: Color32, dark: bool) -> Color32 {
    let linear = egui::Rgba::from(colour);
    let luminance = 0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b();
    let ceiling = if dark { DARK_CEILING } else { LIGHT_CEILING };
    let adjusted = if luminance > ceiling {
        linear * (ceiling / luminance)
    } else if !dark && luminance < LIGHT_FLOOR {
        let toward_white = (LIGHT_FLOOR - luminance) / (1.0 - luminance).max(f32::EPSILON);
        egui::Rgba::from_rgb(
            linear.r() + (1.0 - linear.r()) * toward_white,
            linear.g() + (1.0 - linear.g()) * toward_white,
            linear.b() + (1.0 - linear.b()) * toward_white,
        )
    } else {
        linear
    };
    Color32::from(egui::Rgba::from_rgb(
        adjusted.r(),
        adjusted.g(),
        adjusted.b(),
    ))
}

/// Adds a rectangle shaded from `top` to `bottom`.
fn shaded(mesh: &mut egui::Mesh, rect: Rect, top: Color32, bottom: Color32) {
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
}

/// Bars rising from the foot of the player bar, swept across the
/// visualizer's colours from the bass to the treble, with a soft glow, a
/// peak cap hanging above each, and the whole foot of the bar breathing with
/// the bass.
fn spectrum(
    painter: &egui::Painter,
    rect: Rect,
    levels: &[f32],
    peaks: &[f32],
    colours: &[Color32],
    strength: f32,
) {
    let bands = levels.len() as f32;
    let width = (rect.width() - SPECTRUM_GAP * (bands - 1.0)) / bands;
    // A full band reaches the top, with room above for its cap.
    let reach = rect.height() - PEAK_GAP - PEAK_HEIGHT - 1.0;
    let mut mesh = egui::Mesh::default();

    // The bass pulse: a glow along the foot, as strong as the low bands.
    let bass = levels.iter().take(levels.len() / 8).copied().sum::<f32>()
        / (levels.len() / 8).max(1) as f32;
    let pulse = Rect::from_min_max(pos2(rect.left(), rect.center().y), rect.right_bottom());
    shaded(
        &mut mesh,
        pulse,
        Color32::TRANSPARENT,
        swept(colours, 0.0).gamma_multiply(PULSE_ALPHA * strength * bass * bass),
    );

    for (index, (level, peak)) in levels.iter().zip(peaks).enumerate() {
        let left = rect.left() + index as f32 * (width + SPECTRUM_GAP);
        let colour = swept(colours, index as f32 / (bands - 1.0));
        let height = level * reach;
        if height >= 1.0 {
            let bar = Rect::from_min_max(
                pos2(left, rect.bottom() - height),
                pos2(left + width, rect.bottom()),
            );
            // The glow: the bar again, wider and fainter.
            shaded(
                &mut mesh,
                bar.expand2(vec2(SPECTRUM_GAP, 3.0)),
                colour.gamma_multiply(GLOW_ALPHA * strength * 0.3),
                colour.gamma_multiply(GLOW_ALPHA * strength),
            );
            let (foot, top) = (SPECTRUM_ALPHA.0 * strength, SPECTRUM_ALPHA.1 * strength);
            shaded(
                &mut mesh,
                bar,
                colour.gamma_multiply(foot + (top - foot) * level),
                colour.gamma_multiply(foot),
            );
        }
        let cap = peak * reach;
        if cap >= 2.0 {
            let y = rect.bottom() - cap - PEAK_GAP;
            shaded(
                &mut mesh,
                Rect::from_min_max(pos2(left, y - PEAK_HEIGHT), pos2(left + width, y)),
                colour.gamma_multiply(PEAK_ALPHA),
                colour.gamma_multiply(PEAK_ALPHA),
            );
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// The wave as a neon line in layers of glow, swept across the visualizer's
/// colours from the bass to the treble, over a faint shading down to the
/// midline and a dim mirrored echo.
fn waveform(
    painter: &egui::Painter,
    rect: Rect,
    trace: &[f32],
    colours: &[Color32],
    strength: f32,
) {
    if trace.len() < 2 {
        return;
    }
    let reach = rect.height() * 0.46;
    let step = rect.width() / (trace.len() - 1) as f32;
    let midline = rect.center().y;
    let point =
        |index: usize, value: f32| pos2(rect.left() + index as f32 * step, midline - value * reach);
    let colour_at = |index: usize| swept(colours, index as f32 / (trace.len() - 1) as f32);

    // The shading between the wave and the midline.
    let mut mesh = egui::Mesh::default();
    for index in 0..trace.len() - 1 {
        let colour = colour_at(index).gamma_multiply(WAVE_FILL_ALPHA * strength);
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(point(index, trace[index]), colour);
        mesh.colored_vertex(point(index + 1, trace[index + 1]), colour);
        mesh.colored_vertex(pos2(point(index + 1, 0.0).x, midline), Color32::TRANSPARENT);
        mesh.colored_vertex(pos2(point(index, 0.0).x, midline), Color32::TRANSPARENT);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(egui::Shape::mesh(mesh));

    // Short runs of line, so the colour can sweep along the wave.
    let run = 8;
    let stroke = |mirror: f32, width: f32, alpha: f32| {
        let mut start = 0;
        while start < trace.len() - 1 {
            let end = (start + run).min(trace.len() - 1);
            let points = (start..=end)
                .map(|index| point(index, trace[index] * mirror))
                .collect();
            let colour = colour_at((start + end) / 2).gamma_multiply(alpha);
            painter.add(egui::Shape::line(points, egui::Stroke::new(width, colour)));
            start = end;
        }
    };
    stroke(-0.6, 1.0, WAVE_ECHO_ALPHA);
    for (width, alpha) in WAVE_LAYERS {
        stroke(1.0, width, alpha);
    }
}

/// Ease the final fill's RGB. Untinted custom panels keep their alpha while
/// the colour returns to the panel colour.
fn eased_fill(ctx: &egui::Context, panel: Color32, tint: Option<Color32>) -> Color32 {
    let target = tint.map_or(panel, |tint| super::blend(panel, tint, TINT_STRENGTH));
    // Color32 stores premultiplied RGB, so interpolate unmultiplied channels.
    let [r, g, b, _] = target.to_srgba_unmultiplied();
    // A new pass after sign-out gets new ids without clearing other animations.
    let pass = ctx.cumulative_pass_nr();
    let session = ctx.data_mut(|data| {
        *data.get_temp_mut_or_insert_with(egui::Id::unique(TINT_SESSION_ID), || pass)
    });
    let channel = |axis: &'static str, value: u8| {
        ctx.animate_value_with_time(
            egui::Id::unique(("player-bar-tint", session, axis)),
            f32::from(value),
            crate::motion::seconds(ctx, TINT_FADE_SECONDS),
        )
        .round() as u8
    };
    let eased = [channel("r", r), channel("g", g), channel("b", b)];
    if eased == [r, g, b] {
        target
    } else {
        Color32::from_rgba_unmultiplied(eased[0], eased[1], eased[2], target.a())
    }
}

fn now_playing_block(app: &mut App, ui: &mut egui::Ui, region: Rect, now: Option<&NowPlaying>) {
    let palette = app.palette;
    let cy = region.center().y;
    let cover_rect = Rect::from_min_size(pos2(region.left(), cy - 28.0), Vec2::splat(56.0));

    let Some(now) = now else {
        super::widgets::paint_cover(ui, &palette, None, cover_rect, 6.0, Icon::Music, None);
        let text_left = cover_rect.right() + 12.0;
        let text_rect = Rect::from_min_size(
            pos2(text_left, cy - 17.0),
            vec2((region.right() - text_left - 8.0).max(40.0), 34.0),
        );
        let mut text_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(text_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        text_ui.spacing_mut().item_spacing.y = 2.0;
        theme::text(
            &mut text_ui,
            gettext(app.locale, "Nothing playing"),
            theme::medium(14.0),
            palette.secondary,
        );
        theme::text(
            &mut text_ui,
            gettext(app.locale, "Pick a song, album, or playlist"),
            theme::regular(12.0),
            palette.dim,
        );
        return;
    };

    super::widgets::playing_cover(
        ui,
        &palette,
        app.backend.art(),
        "player-bar",
        app.small_art(now, cover_rect.width()),
        cover_rect,
        6.0,
    );
    let song = app.now_playing_item();
    let drag_sense = if song.is_some() {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    let cover_response = ui
        .interact(
            cover_rect,
            egui::Id::unique("now-playing-cover"),
            drag_sense,
        )
        .on_hover_cursor(if song.is_some() {
            egui::CursorIcon::Grab
        } else {
            egui::CursorIcon::Default
        });
    // Hovering the cover offers to dock the art large at the sidebar's
    // bottom, the way Spotify expands it. (#92)
    let art_available = now.art_url.is_some() || now.art_small.is_some();
    let expand_rect = Rect::from_center_size(
        pos2(cover_rect.right() - 10.0, cover_rect.top() + 10.0),
        Vec2::splat(18.0),
    );
    let offer_expand = art_available && !app.settings.art_expanded && app.settings.sidebar_visible;
    let over_expand = offer_expand && ui.rect_contains_pointer(expand_rect);
    if cover_response.clicked() && !over_expand {
        if let Some(id) = &now.album_id {
            app.actions.push(Action::Open(Page::Album(id.clone())));
        } else if let Some(id) = &now.show_id {
            app.actions.push(Action::Open(Page::Show(id.clone())));
        }
    }
    if offer_expand && (cover_response.hovered() || over_expand) {
        let expand = ui.interact(
            expand_rect,
            egui::Id::unique("now-playing-art-expand"),
            Sense::click(),
        );
        ui.painter()
            .circle_filled(expand_rect.center(), 9.0, palette.panel.gamma_multiply(0.9));
        Icon::ChevronUp.image(palette.text, 12.0).paint_at(
            ui,
            Rect::from_center_size(expand_rect.center(), Vec2::splat(12.0)),
        );
        if expand.clicked() {
            app.settings.art_expanded = true;
            app.actions.push(Action::SettingsChanged);
        }
    }
    let add_width = if now.is_episode { 0.0 } else { 42.0 };
    let text_left = cover_rect.right() + 12.0;
    let text_width = (region.right() - text_left - add_width).max(40.0);
    // What Soloist reports for the song, on a line of its own under the
    // artist, as Spotify's Lossless is. Without it the two lines stay centred.
    let format = app.soloist_stream(&now.uri).map(|stream| {
        let colour = if stream.lossless() {
            palette.accent
        } else {
            palette.secondary
        };
        let detail = stream_detail(app.locale, stream, app.settings.soloist_normalize);
        (stream.label(), colour, detail)
    });
    let format_font = theme::medium(12.0);
    let displayed_text_width: f32 = {
        let title =
            ui.painter()
                .layout_no_wrap(now.title.clone(), theme::semibold(14.0), palette.text);
        let subtitle = ui.painter().layout_no_wrap(
            now.subtitle.clone(),
            theme::regular(12.0),
            palette.secondary,
        );
        let format = format.as_ref().map_or(0.0, |(label, colour, _)| {
            ui.painter()
                .layout_no_wrap(label.clone(), format_font.clone(), *colour)
                .size()
                .x
        });
        title
            .size()
            .x
            .max(subtitle.size().x)
            .max(format)
            .min(text_width)
    };
    let text_height = if format.is_some() { 53.0 } else { 36.0 };
    let info_rect = Rect::from_min_size(
        pos2(text_left, cy - text_height / 2.0),
        vec2(text_width, text_height),
    );

    let mut text_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(info_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    text_ui.set_clip_rect(info_rect.intersect(ui.clip_rect()));
    text_ui.spacing_mut().item_spacing.y = 2.0;
    // A title with nowhere to go reads as plain text: only a real
    // destination earns the link's underline.
    let title_response = if now.album_id.is_some() || now.show_id.is_some() {
        theme::link(&mut text_ui, &now.title, theme::semibold(14.0), palette.text)
    } else {
        theme::text(&mut text_ui, &now.title, theme::semibold(14.0), palette.text)
    }
    .interact(drag_sense);
    if title_response.clicked() {
        if let Some(id) = &now.album_id {
            app.actions.push(Action::Open(Page::Album(id.clone())));
        } else if let Some(id) = &now.show_id {
            app.actions.push(Action::Open(Page::Show(id.clone())));
        }
    }
    let mut responses = vec![cover_response, title_response];
    text_ui.horizontal_top(|ui| {
        if now.artists.is_empty() {
            // An episode: the line under the title is the show's name, a
            // link only when the show's page exists.
            let response = if now.show_id.is_some() {
                theme::link(ui, &now.subtitle, theme::regular(12.0), palette.secondary)
            } else {
                theme::text(ui, &now.subtitle, theme::regular(12.0), palette.secondary)
            }
            .interact(drag_sense);
            if response.clicked()
                && let Some(id) = &now.show_id
            {
                app.actions.push(Action::Open(Page::Show(id.clone())));
            }
            responses.push(response);
        } else {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, artist) in now.artists.iter().enumerate() {
                if index > 0 {
                    theme::text(ui, ", ", theme::regular(12.0), palette.secondary);
                }
                let response = if artist.id.is_some() {
                    theme::link(ui, &artist.name, theme::regular(12.0), palette.secondary)
                } else {
                    theme::text(ui, &artist.name, theme::regular(12.0), palette.secondary)
                }
                .interact(drag_sense);
                if response.clicked()
                    && let Some(id) = &artist.id
                {
                    app.actions.push(Action::Open(Page::Artist(id.clone())));
                }
                responses.push(response);
            }
        }
    });
    if let Some((label, colour, detail)) = format {
        // It takes the pointer as the other lines do, so the visualizer
        // behind it is not hovered and keeps its own tooltip away (#1512).
        let response = theme::text(&mut text_ui, label, format_font, colour)
            .interact(drag_sense)
            .on_hover_text(detail);
        responses.push(response);
    }
    if responses
        .iter()
        .any(|response| response.drag_started_by(egui::PointerButton::Primary))
        && let Some(item) = &song
    {
        egui::DragAndDrop::set_payload(
            ui.ctx(),
            DragTrack {
                title: item.name().to_string(),
                image: app.item_image(item, 64),
                items: vec![item.clone()],
                from: None,
                source_playlist: None,
                from_queue: false,
            },
        );
    }

    // The playing thing answers the same right-click menu as a table row,
    // from the cover or the words.
    if let Some(item) = &song {
        let context = app.editable_context_playlist();
        for response in &responses {
            fastframe_ui::Menu::new().show_context(response, |ui| {
                super::widgets::item_menu(ui, app, item, context.as_ref(), None)
            });
        }
    }

    // Spindle: Nick keeps his songs in playlists, not Liked Songs, so the
    // button by the title is Add to playlist on every song: a plus that
    // opens the playlist picker. It neither likes nor shows a like.
    if !now.is_episode {
        let tooltip = gettext(app.locale, "Add to playlist");
        // Sit the button just past the actual text, not at the region's far
        // edge, so it stays visually attached to the title.
        let add_x = (text_left + displayed_text_width + 21.0).min(region.right() - 21.0);
        let add_rect = Rect::from_center_size(pos2(add_x, cy), Vec2::splat(30.0));
        let mut add_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(add_rect)
                .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
        );
        let response = theme::icon_button(
            &mut add_ui,
            Icon::CirclePlus,
            17.0,
            palette.secondary,
            palette.text,
            &tooltip,
        );
        let popup_id = egui::Id::unique(ADD_POPUP_ID);
        let query_id = popup_id.with("query");
        match song.as_ref() {
            None => egui::Popup::close_id(ui.ctx(), popup_id),
            Some(item) => {
                let shown = egui::Popup::menu(&response)
                    .id(popup_id)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .frame(super::widgets::menu_frame(&palette))
                    .show(|ui| {
                        let stored = ui.data(|data| data.get_temp::<String>(query_id));
                        let fresh = stored.is_none();
                        let mut query = stored.unwrap_or_default();
                        let before = app.actions.len();
                        let field = super::widgets::playlist_picker(
                            ui,
                            app,
                            std::slice::from_ref(item),
                            &mut query,
                            None,
                        );
                        if fresh {
                            field.request_focus();
                        }
                        ui.data_mut(|data| data.insert_temp(query_id, query));
                        // A playlist or New playlist closes it.
                        if app.actions.len() > before {
                            ui.close();
                        }
                    });
                if shown.is_none() {
                    ui.data_mut(|data| data.remove::<String>(query_id));
                }
            }
        }
    }
}

/// The transport's button widths: icon buttons occupy icon size + 12; the
/// disc is 36.
const TRANSPORT_WIDTHS: [f32; 5] = [29.0, 30.0, 36.0, 30.0, 29.0];
const TRANSPORT_GAP: f32 = 10.0;

/// The transport's buttons from Shuffle to Repeat, centred in the bar.
/// "Song · Artist" for the song after this one, when the queue read for
/// this song has it.
fn up_next(app: &App, now: Option<&NowPlaying>) -> Option<String> {
    let now = now?;
    let queue = app.queue.get()?;
    if queue.currently_playing.as_ref()?.uri() != now.uri {
        return None;
    }
    let item = queue.queue.first()?;
    let subtitle = item.subtitle();
    Some(if subtitle.is_empty() {
        item.name().to_string()
    } else {
        format!("{} \u{b7} {subtitle}", item.name())
    })
}

fn transport_width() -> f32 {
    TRANSPORT_WIDTHS.iter().sum::<f32>() + TRANSPORT_GAP * 4.0
}

/// The id of the transport's `name` button, drawn in its cell without the
/// child Ui it once had: the id the child took from `ui` stays taken, so
/// the bar's later widgets keep theirs.
fn transport_id(ui: &mut egui::Ui, name: &'static str) -> egui::Id {
    ui.skip_ahead_auto_ids(1);
    ui.scope_id().with(("transport", name))
}

/// Whether the transport draws its loading spinner in place of play/pause.
/// It spins from a press of Play or a song pick until Spotify reacts. A play
/// held for a connecting engine keeps the pause control instead: the wait may
/// be long, and Pause is what cancels it (#1324).
pub(crate) fn transport_shows_spinner(app: &App, now: Option<&NowPlaying>) -> bool {
    let playing = now.is_some_and(|now| now.playing);
    let loading = now.is_some_and(|now| now.loading);
    (loading || app.any_play_pending()) && !(playing && app.play_held())
}

fn transport(app: &mut App, ui: &mut egui::Ui, now: Option<&NowPlaying>, region: Rect) {
    let palette = app.palette;
    // Everything here is placed with explicit rects: egui's implicit rows
    // centre each widget in the row height known when it is added, which
    // left earlier icons riding high next to the play disc.
    //
    // The buttons row (36) and the progress row (~15, after a 6px gap) form
    // one cluster, centred as a group in the 88px bar: the buttons sit 8px
    // above the bar's midline and the progress row 23px below it. Measured
    // on screen this puts equal breathing room above and beneath the
    // cluster.
    let cy = region.center().y - 8.0;
    let enabled = now.is_some_and(|now| now.can_control) || app.is_connected();
    let playing = now.is_some_and(|now| now.playing);
    let shuffle = now.map_or_else(|| app.playing_context_shuffle(), |now| now.shuffle);
    let repeat = now.map(|now| now.repeat).unwrap_or_default();
    let dim = if enabled {
        palette.secondary
    } else {
        palette.dim
    };

    let widths = TRANSPORT_WIDTHS;
    let mut x = region.center().x - transport_width() / 2.0;
    let mut slot = |width: f32| {
        let rect = Rect::from_center_size(pos2(x + width / 2.0, cy), vec2(width, 36.0));
        x += width + TRANSPORT_GAP;
        rect
    };
    let centered = |ui: &mut egui::Ui, rect: Rect| {
        ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
        )
    };
    let hidden = ui.opacity() == 0.0;

    let shuffle_color = if shuffle { palette.accent } else { dim };
    let id = transport_id(ui, "shuffle");
    let shuffle_button = theme::icon_button_in_cell(
        ui,
        id,
        slot(widths[0]),
        Icon::Shuffle,
        17.0,
        shuffle_color,
        if shuffle {
            palette.accent_hover
        } else {
            palette.text
        },
        hidden,
        &gettext(app.locale, "Shuffle"),
    );
    shuffle_button.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            ui.is_enabled(),
            shuffle,
            gettext(app.locale, "Shuffle"),
        )
    });
    if shuffle_button.clicked() {
        app.actions.push(Action::ToggleShuffle);
    }

    let id = transport_id(ui, "previous");
    if theme::icon_button_in_cell(
        ui,
        id,
        slot(widths[1]),
        Icon::SkipBackFilled,
        18.0,
        dim,
        palette.text,
        hidden,
        &gettext(app.locale, "Previous"),
    )
    .clicked()
    {
        app.actions.push(Action::Previous);
    }

    let disc = slot(widths[2]);
    if transport_shows_spinner(app, now) {
        let mut cell = centered(ui, disc);
        theme::circle_spinner(
            &mut cell,
            36.0,
            palette.text,
            palette.window,
            &gettext(app.locale, "Loading…"),
        );
    } else {
        let icon = if playing {
            Icon::PauseFilled
        } else {
            Icon::PlayFilled
        };
        let hover = palette.text_hover();
        let id = transport_id(ui, "play");
        if theme::circle_button_in_cell(
            ui,
            id,
            disc,
            icon,
            36.0,
            palette.text,
            hover,
            palette.window,
            &if playing {
                gettext(app.locale, "Pause")
            } else {
                gettext(app.locale, "Play")
            },
        )
        .clicked()
        {
            app.actions.push(Action::TogglePlay);
        }
    }

    let id = transport_id(ui, "next");
    let next = theme::icon_button_in_cell(
        ui,
        id,
        slot(widths[3]),
        Icon::SkipForwardFilled,
        18.0,
        dim,
        palette.text,
        hidden,
        &gettext(app.locale, "Next"),
    );
    // Spindle: the song Next plays, as a second tooltip line. The button
    // keeps "Next" as its name for screen readers.
    // Built only while the tooltip can show, not on every frame.
    let next = match (next.hovered() || next.has_focus())
        .then(|| up_next(app, now))
        .flatten()
    {
        Some(song) => next.on_hover_text(song),
        None => next,
    };
    if next.clicked() {
        app.actions.push(Action::Next);
    }

    let (repeat_icon, repeat_color, tooltip) = match repeat {
        RepeatMode::Off => (Icon::Repeat, dim, gettext(app.locale, "Repeat")),
        RepeatMode::Context => (
            Icon::Repeat,
            palette.accent,
            gettext(app.locale, "Repeat one"),
        ),
        RepeatMode::Track => (
            Icon::Repeat1,
            palette.accent,
            gettext(app.locale, "Repeat off"),
        ),
    };
    let id = transport_id(ui, "repeat");
    if theme::icon_button_in_cell(
        ui,
        id,
        slot(widths[4]),
        repeat_icon,
        17.0,
        repeat_color,
        if repeat == RepeatMode::Off {
            palette.text
        } else {
            palette.accent_hover
        },
        hidden,
        &tooltip,
    )
    .clicked()
    {
        app.actions.push(Action::CycleRepeat);
    }

    // Progress row, just below the buttons (disc bottom + 6px gap + half of
    // the time text's line height).
    let row_cy = cy + 31.0;
    let slider_width = (region.width() - 120.0).clamp(120.0, 620.0);
    let (position, duration) = now
        .map(|now| (now.position_ms, now.duration_ms))
        .unwrap_or((0, 0));
    let shown_position = match app.seek_preview {
        Some(fraction) => (fraction * duration as f32) as u32,
        None => position,
    };
    let time_color = if now.is_some() {
        palette.secondary
    } else {
        palette.dim
    };
    let slider_left = region.center().x - slider_width / 2.0;
    ui.painter().text(
        pos2(slider_left - 8.0, row_cy),
        egui::Align2::RIGHT_CENTER,
        util::format_duration_ms(shown_position),
        theme::regular(11.5),
        time_color,
    );
    let slider_rect =
        Rect::from_center_size(pos2(region.center().x, row_cy), vec2(slider_width, 16.0));
    // The slider fills its rectangle, as it did in a child Ui of its own;
    // the id that child took stays taken, so the bar's later ids keep.
    ui.skip_ahead_auto_ids(1);
    let fraction = if duration > 0 {
        position as f32 / duration as f32
    } else {
        0.0
    };
    match thin_slider_at(
        ui,
        &palette,
        egui::Id::unique("seek-slider"),
        &gettext(app.locale, "Playback position (%)"),
        fraction,
        slider_rect.round_ui(),
        None,
    ) {
        SliderEvent::Dragging(value) => app.seek_preview = Some(value),
        SliderEvent::Committed(value) => {
            app.seek_preview = None;
            if duration > 0 {
                app.actions
                    .push(Action::Seek((value * duration as f32) as u32));
            }
        }
        SliderEvent::None => {}
    }
    ui.painter().text(
        pos2(slider_left + slider_width + 8.0, row_cy),
        egui::Align2::LEFT_CENTER,
        util::format_duration_ms(duration),
        theme::regular(11.5),
        time_color,
    );
}

/// Spindle: the player bar's right-hand buttons, left to right, before
/// Nick arranges them.
pub const DEFAULT_ORDER: [&str; 5] = ["friends", "lyrics", "queue", "devices", "volume"];

/// The arranged order, left to right: the saved names that are known, then
/// any known name the saved list lacks.
pub fn bar_order(saved: &[String]) -> Vec<&'static str> {
    let mut order: Vec<&'static str> = Vec::new();
    for name in saved {
        if let Some(known) = DEFAULT_ORDER.iter().find(|known| **known == name.as_str())
            && !order.contains(known)
        {
            order.push(known);
        }
    }
    for known in DEFAULT_ORDER {
        if !order.contains(&known) {
            order.push(known);
        }
    }
    order
}

/// Moves `dragged` to where `target` is, shifting the rest.
pub fn move_slot(order: &mut Vec<&'static str>, dragged: &str, target: &str) {
    let (Some(from), Some(to)) = (
        order.iter().position(|name| *name == dragged),
        order.iter().position(|name| *name == target),
    ) else {
        return;
    };
    if from != to {
        let item = order.remove(from);
        order.insert(to, item);
    }
}

/// The controls at the bar's right end.
fn extras(app: &mut App, ui: &mut egui::Ui, now: Option<&NowPlaying>, transport_right: f32) {
    ui.spacing_mut().item_spacing.x = 6.0;
    let order = bar_order(&app.settings.player_bar_order);
    let mut slots: Vec<(&'static str, egui::Rect, egui::Rect)> = Vec::new();
    // The layout runs right to left, so the rightmost button goes first.
    for name in order.iter().rev().copied() {
        // Spindle: Listening activity lives in the top bar, beside the
        // profile picture, as in Spotify.
        if name == "friends" {
            continue;
        }
        // Listening activity is the first to go in a narrow window, so it
        // never crowds the transport.
        if name == "friends" {
            let left = ui.min_rect().left()
                - ui.spacing().item_spacing.x
                - (18.0 + theme::ICON_BUTTON_PAD);
            if left - transport_right < TRANSPORT_GAP {
                continue;
            }
        }
        let slot = ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                bar_button(app, ui, now, name);
            });
        });
        // The volume slot drags by its speaker icon only, so its slider still
        // slides.
        let rect = slot.response.rect;
        let handle = if name == "volume" {
            egui::Rect::from_min_size(
                rect.min,
                egui::vec2((18.0 + theme::ICON_BUTTON_PAD).min(rect.width()), rect.height()),
            )
        } else {
            rect
        };
        slots.push((name, rect, handle));
    }
    // Spindle: the drag is read from the pointer rather than from a drag
    // widget over the buttons, which would take their clicks. A press on a
    // button that moves past a few points is a drag; a press that stays put
    // is the button's own click.
    let drag_id = egui::Id::unique("player-bar-drag");
    let (pressed, down, released, origin, pointer) = ui.input(|input| {
        (
            input.pointer.primary_pressed(),
            input.pointer.primary_down(),
            input.pointer.primary_released(),
            input.pointer.press_origin(),
            input.pointer.interact_pos(),
        )
    });
    // (the button pressed, whether the press has moved far enough to be a
    // drag). Kept across frames: on the frame the button comes up, egui no
    // longer reports where the press began.
    let mut dragging: Option<(&'static str, bool)> =
        ui.ctx().data(|data| data.get_temp::<(&'static str, bool)>(drag_id));
    if pressed {
        dragging = origin.and_then(|origin| {
            slots
                .iter()
                .find(|(_, _, handle)| handle.contains(origin))
                .map(|(name, _, _)| (*name, false))
        });
    }
    if let (Some((_, moving)), Some(origin), Some(pointer)) = (dragging.as_mut(), origin, pointer)
        && origin.distance(pointer) > 6.0
    {
        *moving = true;
    }
    let target = pointer.and_then(|pointer| {
        slots
            .iter()
            .find(|(_, rect, _)| rect.contains(pointer))
            .map(|(name, rect, _)| (*name, *rect))
    });
    if let Some((dragged, true)) = dragging {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        if let Some((name, rect)) = target
            && name != dragged
        {
            ui.painter().rect_stroke(
                rect.expand(2.0),
                6.0,
                egui::Stroke::new(1.0, app.palette.accent),
                egui::StrokeKind::Outside,
            );
        }
    }
    let mut moved = None;
    if released || !down {
        if let (Some((dragged, true)), Some((name, _))) = (dragging, target) {
            moved = Some((dragged, name));
        }
        dragging = None;
    }
    ui.ctx().data_mut(|data| match dragging {
        Some(state) => {
            data.insert_temp(drag_id, state);
        }
        None => data.remove::<(&'static str, bool)>(drag_id),
    });
    if let Some((dragged, target)) = moved
        && dragged != target
    {
        let mut order = order;
        move_slot(&mut order, dragged, target);
        app.settings.player_bar_order = order.iter().map(|name| name.to_string()).collect();
        app.mark_settings_dirty();
    }
    if history_badge(app, ui, now, transport_right) {
        app.actions.push(Action::StartSoloistSetup);
    }
}

/// Spindle: plays through the built-in player never reach Spotify's
/// Recently played, On Repeat or Wrapped (checked 2026-11-24), so while it
/// plays here a quiet badge says so; Soloist is Spotify's own player.
fn history_badge(app: &App, ui: &mut egui::Ui, now: Option<&NowPlaying>, transport_right: f32) -> bool {
    if !now.is_some_and(|now| now.local && now.playing) {
        return false;
    }
    let palette = app.palette;
    let locale = app.locale;
    let colour = palette.dim;
    let label = gettext(locale, "Not in history");
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), theme::semibold(12.0), colour);
    let padding = vec2(6.0, 2.0);
    let size = galley.size() + padding * 2.0;
    let left = ui.min_rect().left() - ui.spacing().item_spacing.x - size.x;
    if left - transport_right < TRANSPORT_GAP {
        return false;
    }
    // A click opens Soloist's setup, the way to plays Spotify counts.
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0, colour),
        egui::StrokeKind::Inside,
    );
    painter.galley(rect.min + padding, galley, colour);
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(gettext(
            locale,
            "Songs played through Spindle's built-in player don't reach Spotify's Recently played, On Repeat, Wrapped or your friends' feed. Click to set up Spotify Soloist, Spotify's own player, so every play counts.",
        ));
    response.clicked()
}

fn stream_detail(
    locale: crate::i18n::Locale,
    stream: &crate::soloist::quality::Stream,
    normalize: bool,
) -> String {
    let mut lines = vec![format!(
        "{}: {}",
        gettext(locale, "Format"),
        if stream.lossless() {
            format!("{} ({})", stream.codec_name(), gettext(locale, "lossless"))
        } else {
            stream.codec_name()
        }
    )];
    if let Some(bits) = stream.bit_depth() {
        lines.push(format!("{}: {bits}-bit", gettext(locale, "Bit depth")));
    }
    lines.push(format!(
        "{}: {} kHz",
        gettext(locale, "Sample rate"),
        stream.khz()
    ));
    if stream.average_bitrate > 0 {
        lines.push(format!(
            "{}: {} kbps",
            gettext(locale, "Bitrate"),
            stream.kbps()
        ));
    }
    if stream.bitrate > 0 {
        lines.push(format!(
            "{}: {} kbps",
            gettext(locale, "Quality tier"),
            stream.bitrate / 1000
        ));
    }
    if !stream.sample_format.is_empty() {
        lines.push(format!(
            "{}: {}",
            gettext(locale, "Decoded as"),
            stream.sample_format
        ));
    }
    if !stream.output.is_empty() {
        lines.push(format!("{}: {}", gettext(locale, "Output"), stream.output));
    }
    let normalization = match stream.gain_db {
        _ if !normalize => gettext(locale, "Off").into_owned(),
        Some(gain) => format!("{} ({gain:+.1} dB)", stream.normalization),
        None if stream.normalization.is_empty() => gettext(locale, "On").into_owned(),
        None => stream.normalization.clone(),
    };
    lines.push(format!(
        "{}: {normalization}",
        gettext(locale, "Normalization")
    ));
    lines.join("\n")
}

/// One of the player bar's right-hand buttons, by name.
fn bar_button(app: &mut App, ui: &mut egui::Ui, now: Option<&NowPlaying>, name: &str) {
    let palette = app.palette;
    match name {
        "volume" => {
            let volume = now
                .map(|now| now.volume_percent)
                .unwrap_or_else(|| crate::app::volume_to_percent(app.local.volume));
            let shown = match app.volume_preview {
                Some(fraction) => (fraction * 100.0).round() as u8,
                None => volume,
            };
            // Some remote devices, such as a phone playing over Bluetooth, refuse
            // volume changes from other apps: show their volume but don't offer to
            // change it.
            let adjustable = !app.soloist_waiting() && now.is_none_or(|now| now.can_set_volume);
            let controls = ui.add_enabled_ui(adjustable, |ui| {
                match thin_slider(
                    ui,
                    &palette,
                    egui::Id::unique("volume-slider"),
                    &gettext(app.locale, "Volume (%)"),
                    shown as f32 / 100.0,
                    92.0,
                    Some(0.05),
                ) {
                    SliderEvent::Dragging(value) => {
                        app.volume_preview = Some(value);
                        app.actions
                            .push(Action::PreviewVolume((value * 100.0).round() as u8));
                    }
                    SliderEvent::Committed(value) => {
                        app.volume_preview = None;
                        app.actions
                            .push(Action::SetVolume((value * 100.0).round() as u8));
                    }
                    SliderEvent::None => {}
                }
                let volume_icon = match shown {
                    0 => Icon::VolumeX,
                    1..=33 => Icon::Volume,
                    34..=66 => Icon::Volume1,
                    _ => Icon::Volume2,
                };
                if theme::icon_button(
                    ui,
                    volume_icon,
                    18.0,
                    palette.secondary,
                    palette.text,
                    &if shown == 0 {
                        gettext(app.locale, "Unmute")
                    } else {
                        gettext(app.locale, "Mute")
                    },
                )
                .clicked()
                {
                    app.actions.push(Action::ToggleMute);
                }
            });
            if !adjustable {
                ui.interact(
                    controls.response.rect,
                    egui::Id::unique("volume-fixed"),
                    egui::Sense::hover(),
                )
                .on_hover_text(gettext(
                    app.locale,
                    "This device's volume can't be changed from Spindle",
                ));
            }
        }
        "devices" => {
            let remote = now.is_some_and(|now| !now.local) && !app.targets_own_soloist();
            // Playing elsewhere, the button shows that device's own icon.
            let icon = now
                .filter(|_| remote)
                .and_then(|now| now.device_kind.as_deref())
                .map_or(Icon::Speaker, super::devices::device_icon);
            let devices = theme::icon_button(
                ui,
                icon,
                18.0,
                if remote {
                    palette.accent
                } else {
                    palette.secondary
                },
                palette.text,
                &gettext(app.locale, "Connect to a device"),
            );
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::unique(super::devices::BUTTON_RECT_ID), devices.rect)
            });
            if app.show_devices {
                active_dot(ui, devices.rect, palette.accent);
            }
            if devices.clicked() {
                app.actions.push(Action::ToggleDevicesPopup);
            }
        }
        "queue" => {
            let queue_open = app.show_queue_panel || matches!(app.page(), Page::Queue);
            let queue_button = theme::icon_button(
                ui,
                Icon::ListVideo,
                18.0,
                if queue_open {
                    palette.accent
                } else {
                    palette.secondary
                },
                palette.text,
                &gettext(app.locale, "Queue"),
            );
            if queue_open {
                active_dot(ui, queue_button.rect, palette.accent);
            }
            if queue_button.clicked() {
                app.actions.push(Action::ToggleQueuePanel);
            }
            // A dragged song dropped on the queue button queues it, same as the
            // "Add to queue" menu item.
            if let Some(track) = queue_button.dnd_release_payload::<DragTrack>() {
                app.actions.push(Action::QueueMany {
                    songs: track
                        .items
                        .iter()
                        .map(|item| (item.uri().to_string(), item.name().to_string()))
                        .collect(),
                });
            }
        }
        "lyrics" => {
            let lyrics_button = theme::icon_button(
                ui,
                // Spindle: the tilted vocal mic Spotify uses for lyrics.
                Icon::MicVocal,
                18.0,
                if app.show_lyrics_panel {
                    palette.accent
                } else {
                    palette.secondary
                },
                palette.text,
                &gettext(app.locale, "Lyrics"),
            );
            if app.show_lyrics_panel {
                active_dot(ui, lyrics_button.rect, palette.accent);
            }
            if lyrics_button.clicked() {
                app.actions.push(Action::ToggleLyricsPanel);
            }
        }
        "friends" => {
            if theme::icon_button(
                ui,
                Icon::Users,
                18.0,
                if app.show_friends_panel {
                    palette.accent
                } else {
                    palette.secondary
                },
                palette.text,
                &gettext(app.locale, "Listening activity"),
            )
            .clicked()
            {
                app.actions.push(Action::ToggleFriendsPanel);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod bar_order_tests {
    use super::*;

    #[test]
    fn the_bar_keeps_every_button_and_moves_one_where_it_is_dropped() {
        assert_eq!(bar_order(&[]), DEFAULT_ORDER);
        let saved = vec!["volume".into(), "bogus".into(), "lyrics".into(), "volume".into()];
        assert_eq!(bar_order(&saved), ["volume", "lyrics", "friends", "queue", "devices"]);
        let mut order = bar_order(&[]);
        move_slot(&mut order, "volume", "friends");
        assert_eq!(order, ["volume", "friends", "lyrics", "queue", "devices"]);
        move_slot(&mut order, "friends", "devices");
        assert_eq!(order, ["volume", "lyrics", "queue", "devices", "friends"]);
    }
}

#[cfg(test)]
mod player_bar_tint_tests {
    use super::*;
    use crate::theme::Palette;

    /// Run one frame at `time` and report the bar's actual fill.
    fn frame(ctx: &egui::Context, time: f64, panel: Color32, tint: Option<Color32>) -> Color32 {
        let mut fill = Color32::PLACEHOLDER;
        let mut output = ctx.run_ui(
            egui::RawInput {
                time: Some(time),
                ..Default::default()
            },
            |ui| fill = eased_fill(ui.ctx(), panel, tint),
        );
        output.textures_delta.clear();
        fill
    }

    #[test]
    fn a_song_without_art_preserves_translucent_panel() {
        for panel in [
            Palette::dark().panel,
            Palette::light().panel,
            Color32::from_rgba_unmultiplied(80, 120, 180, 128),
        ] {
            let ctx = egui::Context::default();
            assert_eq!(frame(&ctx, 0.0, panel, None), panel);
            let art = Color32::from_rgb(200, 40, 90);
            frame(&ctx, 0.1, panel, Some(art));
            frame(&ctx, 0.6, panel, Some(art));
            assert_eq!(frame(&ctx, 0.7, panel, None).a(), panel.a());
            assert_eq!(frame(&ctx, 1.2, panel, None), panel);
        }
    }

    #[test]
    fn the_first_frame_shows_the_tint_without_fading_in() {
        let ctx = egui::Context::default();
        let panel = Palette::dark().panel;
        let art = Color32::from_rgb(200, 40, 90);
        assert_eq!(
            frame(&ctx, 0.0, panel, Some(art)),
            super::super::blend(panel, art, TINT_STRENGTH)
        );
    }

    #[test]
    fn first_art_after_an_untinted_frame_fades_in() {
        let ctx = egui::Context::default();
        let panel = Palette::dark().panel;
        let art = Color32::from_rgb(220, 140, 160);
        let target = super::super::blend(panel, art, TINT_STRENGTH);
        let fade = f64::from(TINT_FADE_SECONDS);

        assert_eq!(frame(&ctx, 0.0, panel, None), panel);
        assert_eq!(frame(&ctx, 0.1, panel, Some(art)), panel);
        let middle = frame(&ctx, 0.1 + fade / 2.0, panel, Some(art));
        assert_ne!(middle, panel);
        assert_ne!(middle, target);
        assert_eq!(frame(&ctx, 0.1 + fade, panel, Some(art)), target);
    }

    #[test]
    fn changing_songs_mid_fade_continues_from_the_visible_colour() {
        let ctx = egui::Context::default();
        let panel = Palette::dark().panel;
        let first = Color32::from_rgb(20, 40, 60);
        let second = Color32::from_rgb(220, 140, 160);
        let third = Color32::from_rgb(40, 230, 30);
        let first_fill = super::super::blend(panel, first, TINT_STRENGTH);
        let second_fill = super::super::blend(panel, second, TINT_STRENGTH);
        let third_fill = super::super::blend(panel, third, TINT_STRENGTH);
        let fade = f64::from(TINT_FADE_SECONDS);

        assert_eq!(frame(&ctx, 0.0, panel, Some(first)), first_fill);
        assert_eq!(frame(&ctx, 0.05, panel, Some(second)), first_fill);
        let middle = frame(&ctx, 0.2, panel, Some(second));
        assert_ne!(middle, first_fill);
        assert_ne!(middle, second_fill);
        assert_eq!(frame(&ctx, 0.2, panel, Some(third)), middle);
        assert_ne!(frame(&ctx, 0.2 + fade / 2.0, panel, Some(third)), middle);
        assert_eq!(frame(&ctx, 0.2 + fade, panel, Some(third)), third_fill);
    }

    #[test]
    fn a_new_session_does_not_reuse_the_previous_tint() {
        let ctx = egui::Context::default();
        let panel = Palette::dark().panel;
        let first = Color32::from_rgb(20, 40, 60);
        let second = Color32::from_rgb(220, 140, 160);
        let next_session = Color32::from_rgb(40, 230, 30);

        frame(&ctx, 0.0, panel, Some(first));
        frame(&ctx, 0.1, panel, Some(second));
        assert_ne!(
            frame(&ctx, 0.2, panel, Some(second)),
            super::super::blend(panel, second, TINT_STRENGTH)
        );

        end_tint_session(&ctx);
        assert_eq!(
            frame(&ctx, 0.21, panel, Some(next_session)),
            super::super::blend(panel, next_session, TINT_STRENGTH)
        );

        end_tint_session(&ctx);
        assert_eq!(frame(&ctx, 0.22, panel, None), panel);
    }

    /// However light or dark the cover or the theme's accent, the
    /// visualizer's colours stay in the band the theme's text reads against,
    /// and keep their hue.
    #[test]
    fn visualizer_colours_stay_behind_the_words() {
        let luminance = |colour: Color32| {
            let linear = egui::Rgba::from(colour);
            0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
        };
        for base in [
            Color32::from_rgb(255, 240, 80),
            Color32::from_rgb(20, 30, 90),
            Color32::WHITE,
            Color32::BLACK,
            Color32::from_rgb(30, 215, 96),
        ] {
            let art = [[base.r(), base.g(), base.b()]];
            for (art, accent) in [(Some(&art[..]), Color32::RED), (None, base)] {
                for colour in vis_colours(art, accent, true) {
                    assert!(
                        luminance(colour) <= DARK_CEILING + 0.01,
                        "{base:?} on dark: {colour:?}"
                    );
                }
                for colour in vis_colours(art, accent, false) {
                    assert!(
                        (LIGHT_FLOOR - 0.01..=LIGHT_CEILING + 0.01).contains(&luminance(colour)),
                        "{base:?} on light: {colour:?}"
                    );
                }
            }
        }
        // A yellow cover stays yellow, only deeper.
        let low = vis_colours(Some(&[[255, 240, 80]]), Color32::RED, true)[0];
        assert!(low.r() > low.b() && low.g() > low.b(), "{low:?}");
    }

    /// With colour from album art the bars take the cover's own colours,
    /// its accent at the bass and its last colour at the treble, and a grey
    /// cover's bars stay grey. Without, they turn the theme's accent.
    #[test]
    fn visualizer_sweeps_across_the_covers_colours() {
        let art = [[200, 40, 40], [40, 200, 60], [40, 40, 200]];
        let colours = vis_colours(Some(&art), Color32::WHITE, true);
        assert_eq!(colours.len(), 3);
        let [red, green, blue] = [colours[0], colours[1], colours[2]];
        assert!(red.r() > red.g() && red.r() > red.b(), "{red:?}");
        assert!(green.g() > green.r() && green.g() > green.b(), "{green:?}");
        assert!(blue.b() > blue.r() && blue.b() > blue.g(), "{blue:?}");
        assert_eq!(swept(&colours, 0.0), red);
        assert_eq!(swept(&colours, 0.5), green);
        assert_eq!(swept(&colours, 1.0), blue);
        assert_eq!(swept(&colours[..1], 0.7), red);

        let spread = |c: Color32| c.r().max(c.g()).max(c.b()) - c.r().min(c.g()).min(c.b());
        for cover in [[150, 140, 140], [40, 20, 8]] {
            let grey = vis_colours(Some(&[cover]), Color32::RED, true)[0];
            assert!(spread(grey) < 4, "{cover:?} stays grey: {grey:?}");
        }
        // A grey accent gives the bass to the cover's hue.
        let colours = vis_colours(
            Some(&[[150, 140, 140], [200, 40, 40]]),
            Color32::WHITE,
            true,
        );
        assert!(colours[0].r() > colours[0].g() * 2, "{colours:?}");
        assert!(spread(colours[1]) < 24, "{colours:?}");

        let accent = Color32::from_rgb(30, 215, 96);
        assert_eq!(vis_colours(None, accent, true).len(), 2);
    }

    // Spindle: the player bar has no full screen button (Spotifast 0.17's
    // sits in the extras Spindle lays out itself), so no test for its room.
}
