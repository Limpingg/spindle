//! What friends are listening to, in the right panel.

use egui::{Frame, Margin, Sense, Vec2};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, Loadable, Page};
use crate::session_reads::FriendActivity;
use crate::theme::{self, Icon, Palette};

use super::widgets;

const AVATAR: f32 = 40.0;
const ROW_GAP: f32 = 18.0;
/// The header's title starts this far in, and the close button's glyph
/// ends this far from the right (`theme::icon_button` pads it by half of
/// `ICON_BUTTON_PAD`).
const TITLE_INSET: i8 = 4;
const CLOSE_GLYPH_INSET: i8 = 6;

pub fn side_panel(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let fit = super::yielding_panel(
        ui,
        "friends-panel",
        theme::SIDE_PANEL_MIN_WIDTH..=560.0,
        app.settings.queue_width,
        ui.available_width() - super::topbar::least_width(ui.ctx()),
    );
    let panel = egui::Panel::right("friends-panel")
        .resizable(true)
        .default_size(app.settings.queue_width)
        .size_range(fit.range.clone())
        .show_separator_line(false)
        .frame(theme::pane_frame(&palette, true, true).inner_margin(Margin::symmetric(16, 12)));
    let response = panel.show(ui, |ui| {
        // The panel sits where the Queue would, under the same controls.
        let window_controls =
            super::window_controls_reservation(ui.ctx(), true, false, ui.available_width());
        ui.add_space(window_controls.queue_top);
        let mut close = false;
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.add_space(4.0);
                theme::text(
                    ui,
                    gettext(locale, "Listening activity"),
                    theme::bold(16.0),
                    palette.text,
                );
            },
            |ui| {
                close = theme::icon_button(
                    ui,
                    Icon::X,
                    18.0,
                    palette.secondary,
                    palette.text,
                    &gettext(locale, "Close"),
                )
                .clicked();
            },
        );
        if close {
            app.actions.push(Action::ToggleFriendsPanel);
        }
        ui.add_space(12.0);
        egui::ScrollArea::vertical()
            .id_salt("friends-panel-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| contents(app, ui));
    });
    // The Listening activity panel shares the Queue panel's width, so switching
    // between the two never moves the page.
    let width = response.response.rect.width();
    if (width - app.settings.queue_width).abs() > 1.0
        && super::panel_width_chosen(ui, "friends-panel", &fit)
    {
        app.settings.queue_width = width;
        app.actions.push(Action::SettingsChanged);
    }
}

fn contents(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    if app.settings.soloist_enabled
        && !app.local_ready
        && app.friends.get().is_none_or(Vec::is_empty)
    {
        let galley = crate::bidi::layout(
            ui.painter(),
            &gettext(locale, "Connect Spotify to see listening activity."),
            theme::regular(13.0),
            palette.secondary,
            ui.available_width(),
            usize::MAX,
            None,
        );
        ui.add(egui::Label::new(galley));
        ui.add_space(8.0);
        super::settings::spotify_access_control(app, ui);
        return;
    }
    // Spindle: the list is taken out for the drawing and put back after,
    // so the menus can change the app with no copy of every friend made
    // on each frame.
    let held = std::mem::replace(&mut app.friends, Loadable::Loading);
    match &held {
        Loadable::NotLoaded | Loadable::Loading => widgets::loading_row(ui, &palette, locale),
        Loadable::Failed(error) => {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(8.0);
                theme::icon(ui, Icon::CircleAlert, 16.0, palette.danger);
                theme::text(
                    ui,
                    widgets::sanitize_error_message(error, locale),
                    theme::regular(13.0),
                    palette.secondary,
                );
            });
        }
        Loadable::Loaded(friends) if friends.is_empty() => widgets::empty_state(
            ui,
            &palette,
            Icon::Users,
            &gettext(locale, "No listening activity"),
            &gettext(
                locale,
                "What the people you follow play on Spotify shows here.",
            ),
        ),
        Loadable::Loaded(friends) => {
            let now = jiff::Timestamp::now();
            let mut picked = None;
            for friend in friends {
                // Lined up with the header: the title's left edge and the
                // close button's glyph on the right.
                let inset = Frame::new().inner_margin(Margin {
                    left: TITLE_INSET,
                    right: CLOSE_GLYPH_INSET,
                    top: 0,
                    bottom: 0,
                });
                let (action, parts) = inset
                    .show(ui, |ui| row(app, ui, &palette, friend, now))
                    .inner;
                picked = picked.or(action);
                menus(app, friend, &parts);
                ui.add_space(ROW_GAP);
            }
            app.actions.extend(picked);
        }
    }
    app.friends = held;
}

/// A friend's avatar beside their name, the song, and where it plays from.
/// Hovering the avatar offers to play the song, or to pause it when it is
/// the song playing here; the song, its artist and where it plays from open
/// their pages. Someone listening right now has a dot on their avatar and
/// bars in place of the time.
fn row(
    app: &App,
    ui: &mut egui::Ui,
    palette: &Palette,
    friend: &FriendActivity,
    now: jiff::Timestamp,
) -> (Option<Action>, RowParts) {
    let mut action = None;
    let mut parts = RowParts::default();
    // Whether this song is the one here, and if so whether it plays.
    let playing_here = app
        .now_playing()
        .filter(|now| now.uri == friend.track_uri)
        .map(|now| now.playing);
    ui.horizontal_top(|ui| {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(AVATAR), Sense::click());
        parts.person.push(response.clone());
        if ui.is_rect_visible(rect) {
            widgets::paint_cover(
                ui,
                palette,
                friend.image_url.as_deref(),
                rect,
                AVATAR / 2.0,
                Icon::User,
                Some(app.backend.art()),
            );
            if response.hovered() {
                ui.painter().circle_filled(
                    rect.center(),
                    AVATAR / 2.0,
                    egui::Color32::from_black_alpha(140),
                );
                let icon = if playing_here == Some(true) {
                    Icon::PauseFilled
                } else {
                    Icon::PlayFilled
                };
                theme::paint_icon(ui, icon, rect, 16.0, egui::Color32::WHITE);
            }
            if friend.playing {
                // Inside the avatar's box, so the list's edge never cuts it.
                let center = rect.right_top() + egui::vec2(-6.0, 6.0);
                ui.painter().circle_filled(center, 6.0, palette.panel);
                ui.painter().circle_filled(center, 4.5, LISTENING_DOT);
            }
        }
        let hint = if playing_here == Some(true) {
            gettext(app.locale, "Pause").to_string()
        } else {
            gettext(app.locale, "Play {song}").replace("{song}", &friend.track_name)
        };
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(hint)
            .clicked()
        {
            // The song already here pauses or resumes; any other starts.
            action = Some(match playing_here {
                Some(_) => Action::TogglePlay,
                None => Action::PlayUris {
                    uris: vec![friend.track_uri.clone()],
                    index: 0,
                },
            });
        }
        ui.add_space(4.0);
        ui.vertical(|ui| {
            // Lines as tall as their text, not as a button.
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.spacing_mut().interact_size.y = 0.0;
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    let name =
                        theme::text(ui, &friend.user_name, theme::semibold(13.5), palette.text)
                            .interact(Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                    // Spindle: the name opens their profile, as in Spotify.
                    if name.clicked()
                        && let Some(id) = crate::util::uri_id(&friend.user_uri)
                    {
                        action = Some(Action::Open(Page::Profile(id.to_string())));
                    }
                    parts.person.push(name);
                },
                |ui| {
                    if friend.playing {
                        listening_bars(ui, palette.accent)
                            .on_hover_text(gettext(app.locale, "Listening now"));
                    } else {
                        let when = when(app.locale, friend.timestamp_ms, now);
                        theme::text(ui, &when, theme::regular(11.5), palette.secondary);
                    }
                },
            );
            let line = ui.fonts_mut(|fonts| fonts.row_height(&line_font()));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                // The song gives way to its artist only as far as half the
                // line, so both stay readable and neither widens the panel.
                let width = ui.available_width();
                let dot = ui.fonts_mut(|fonts| {
                    fonts
                        .layout_no_wrap("•".into(), line_font(), palette.secondary)
                        .size()
                        .x
                });
                let artist = if friend.artist_name.is_empty() {
                    0.0
                } else {
                    let natural = ui.fonts_mut(|fonts| {
                        fonts
                            .layout_no_wrap(
                                friend.artist_name.clone(),
                                line_font(),
                                palette.secondary,
                            )
                            .size()
                            .x
                    });
                    natural.min(width / 2.0)
                };
                let song_width = if artist > 0.0 {
                    (width - artist - dot - 8.0).max(0.0)
                } else {
                    width
                };
                ui.allocate_ui(egui::vec2(song_width, line), |ui| {
                    let (song, response) = link(
                        ui,
                        &friend.track_name,
                        friend.album_uri.as_deref(),
                        palette.secondary,
                    );
                    parts.song.push(response);
                    action = action.take().or(song);
                });
                if artist > 0.0 {
                    theme::text(ui, "•", line_font(), palette.secondary);
                    ui.allocate_ui(egui::vec2(ui.available_width(), line), |ui| {
                        let (artist, response) = link(
                            ui,
                            &friend.artist_name,
                            friend.artist_uri.as_deref(),
                            palette.secondary,
                        );
                        parts.song.push(response);
                        action = action.take().or(artist);
                    });
                }
            });
            let uri = friend.context_uri.as_deref();
            // A friend's Liked Songs has no page here: ours is not theirs.
            let liked = uri.is_some_and(|uri| uri.ends_with(":collection"));
            let name = if liked {
                Some(gettext(app.locale, "Liked Songs").to_string())
            } else {
                friend.context_name.clone()
            };
            if let Some(name) = name {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let icon = match uri.and_then(crate::util::uri_kind) {
                        Some("album") => Icon::Disc,
                        Some("artist") => Icon::User,
                        Some("track") => Icon::Music,
                        _ => Icon::ListMusic,
                    };
                    // Centred on the text's line, not on the icon's own box.
                    let (cell, _) =
                        ui.allocate_exact_size(egui::vec2(CONTEXT_ICON, line), Sense::hover());
                    theme::paint_icon(ui, icon, cell, CONTEXT_ICON, palette.secondary);
                    // A song played on its own opens its album, as its title does.
                    let target = if uri.and_then(crate::util::uri_kind) == Some("track") {
                        friend.album_uri.as_deref()
                    } else {
                        uri
                    };
                    let (context, response) = link(ui, &name, target, palette.secondary);
                    if !liked {
                        parts.context.push(response);
                    }
                    action = action.take().or(context);
                });
            }
        });
    });
    (action, parts)
}

/// Spindle: what a row's right-click menus attach to.
#[derive(Default)]
struct RowParts {
    /// The avatar and the name: the person's menu.
    person: Vec<egui::Response>,
    /// The song and its artist: the song's menu.
    song: Vec<egui::Response>,
    /// Where it plays from: that album's or playlist's menu.
    context: Vec<egui::Response>,
}

/// Spindle: Spotify's right-click menus on a friend's row. The person:
/// Unfollow, Copy link to profile, Open profile in Spotify. The song: the
/// menu every song row has, and Start a Jam. Where it plays from: that
/// album's or playlist's menu.
fn menus(app: &mut App, friend: &FriendActivity, parts: &RowParts) {
    let palette = app.palette;
    let locale = app.locale;
    let profile = crate::util::uri_id(&friend.user_uri)
        .map(|id| format!("https://open.spotify.com/user/{}", urlencoding::encode(id)));
    for response in &parts.person {
        fastframe_ui::Menu::new().show_context(response, |ui| {
            if let Some(id) = crate::util::uri_id(&friend.user_uri)
                && widgets::menu_item(ui, &palette, Some(Icon::User), &gettext(locale, "Unfollow"))
            {
                app.actions.push(Action::FollowUser {
                    id: id.to_string(),
                    name: friend.user_name.clone(),
                    follow: false,
                });
            }
            if let Some(id) = crate::util::uri_id(&friend.user_uri)
                && widgets::menu_item(ui, &palette, Some(Icon::User), &gettext(locale, "Open profile"))
            {
                app.actions.push(Action::Open(Page::Profile(id.to_string())));
            }
            if let Some(url) = &profile {
                if widgets::menu_item(
                    ui,
                    &palette,
                    Some(Icon::Copy),
                    &gettext(locale, "Copy link to profile"),
                ) {
                    ui.ui().ctx().copy_text(url.clone());
                    app.toast(gettext(locale, "Link copied"));
                }
                // Block and Report have no API: Spotify's profile page has them.
                if widgets::menu_item(
                    ui,
                    &palette,
                    Some(Icon::ExternalLink),
                    &gettext(locale, "Block or report on Spotify's website"),
                ) {
                    ui.ui().ctx().open_url(egui::OpenUrl::new_tab(url));
                }
            }
        });
    }
    let song = song_of(friend);
    for response in &parts.song {
        fastframe_ui::Menu::new().show_context(response, |ui| {
            widgets::item_menu(ui, app, &song, None, None);
            widgets::menu_separator(ui, &palette);
            if widgets::menu_item(ui, &palette, Some(Icon::Users), &gettext(locale, "Start a Jam")) {
                app.actions.push(Action::StartJam);
            }
        });
    }
    if let Some(uri) = friend.context_uri.as_deref() {
        let name = friend.context_name.clone().unwrap_or_default();
        for response in &parts.context {
            fastframe_ui::Menu::new().show_context(response, |ui| {
                widgets::context_menu_items(ui, app, uri, &name, None);
            });
        }
    }
}

/// The friend's song as a song row holds it, for its menu.
fn song_of(friend: &FriendActivity) -> crate::api::models::PlayableItem {
    use crate::api::models::{Album, ArtistRef, PlayableItem, Track};
    let id = |uri: &str| crate::util::uri_id(uri).map(str::to_string);
    PlayableItem::Track(Track {
        id: id(&friend.track_uri),
        name: friend.track_name.clone(),
        uri: friend.track_uri.clone(),
        artists: vec![ArtistRef {
            id: friend.artist_uri.as_deref().and_then(id),
            name: friend.artist_name.clone(),
            uri: friend.artist_uri.clone(),
        }],
        album: friend.album_uri.as_ref().map(|uri| Album {
            id: id(uri).unwrap_or_default(),
            uri: uri.clone(),
            images: friend
                .cover_url
                .iter()
                .map(|url| crate::api::models::Image {
                    url: url.clone(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    })
}

/// The blue Spotify puts on someone listening right now.
const LISTENING_DOT: egui::Color32 = egui::Color32::from_rgb(66, 133, 244);
/// The song, its artist and where it plays from share one style.
fn line_font() -> egui::FontId {
    theme::regular(12.5)
}
const CONTEXT_ICON: f32 = 13.0;

/// Four bars of uneven height while a friend listens. They hold still: a
/// moving picture would redraw the window every frame for as long as anyone
/// listens, and the panel stays open for hours.
fn listening_bars(ui: &mut egui::Ui, color: egui::Color32) -> egui::Response {
    const LEVELS: [f32; 4] = [0.6, 1.0, 0.45, 0.8];
    const BAR: f32 = 2.5;
    const GAP: f32 = 2.0;
    const HEIGHT: f32 = 13.0;
    let bars = LEVELS.len() as f32;
    let size = egui::vec2(bars * BAR + (bars - 1.0) * GAP, HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    for (bar, level) in LEVELS.iter().enumerate() {
        let x = rect.left() + bar as f32 * (BAR + GAP);
        let bar_rect = egui::Rect::from_min_max(
            egui::pos2(x, rect.bottom() - HEIGHT * level),
            egui::pos2(x + BAR, rect.bottom()),
        );
        ui.painter().rect_filled(bar_rect, BAR / 2.0, color);
    }
    response
}

/// Text that opens the page behind `uri` when it has one, plain text
/// otherwise.
fn link(
    ui: &mut egui::Ui,
    text: &str,
    uri: Option<&str>,
    color: egui::Color32,
) -> (Option<Action>, egui::Response) {
    match uri.and_then(page_of) {
        Some(page) => {
            let response = theme::link(ui, text, line_font(), color);
            (response.clicked().then_some(Action::Open(page)), response)
        }
        None => {
            let response = theme::text(ui, text, line_font(), color).interact(Sense::click());
            (None, response)
        }
    }
}

/// The page a buddy list URI opens: an album, an artist or a playlist,
/// including the older `spotify:user:…:playlist:…` form.
fn page_of(uri: &str) -> Option<Page> {
    let id = crate::util::uri_id(uri)?.to_string();
    if uri.contains(":playlist:") {
        return Some(Page::Playlist(id));
    }
    match crate::util::uri_kind(uri)? {
        "album" => Some(Page::Album(id)),
        "artist" => Some(Page::Artist(id)),
        _ => None,
    }
}

/// How long ago a friend played their song.
fn when(locale: crate::i18n::Locale, timestamp_ms: i64, now: jiff::Timestamp) -> String {
    match jiff::Timestamp::from_millisecond(timestamp_ms) {
        Ok(at) => crate::util::format_relative_date(locale, &at.to_string(), now),
        Err(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buddy_list_uris_open_their_pages() {
        assert_eq!(page_of("spotify:album:1"), Some(Page::Album("1".into())));
        assert_eq!(page_of("spotify:artist:2"), Some(Page::Artist("2".into())));
        assert_eq!(
            page_of("spotify:playlist:3"),
            Some(Page::Playlist("3".into()))
        );
        assert_eq!(
            page_of("spotify:user:spotify:playlist:4"),
            Some(Page::Playlist("4".into()))
        );
        assert_eq!(page_of("spotify:track:5"), None);
    }
}
