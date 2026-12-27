//! Spindle: a person's profile, as Spotify shows it: their picture and name,
//! public playlists, recently played artists, followers and who they follow,
//! with Follow. Read from the profile view Spotify's own apps use
//! (`session_reads::profile_view`).

use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, Loadable, Page};
use crate::session_reads::{ProfileItem, ProfileView};
use crate::theme;

use super::collection::{Hero, HeroImages, hero};
use super::widgets;

pub fn show(app: &mut App, ui: &mut egui::Ui, id: &str) {
    if !app.profiles.contains_key(id) {
        app.load_profile(id, false);
    }
    let palette = app.palette;
    let locale = app.locale;
    let view = match app.profiles.get(id) {
        Some(Loadable::Loaded(view)) => view.clone(),
        Some(Loadable::Failed(error)) => {
            let error = error.clone();
            widgets::empty_state(
                ui,
                &palette,
                theme::Icon::User,
                &gettext(locale, "Couldn't load this profile"),
                &widgets::sanitize_error_message(&error, locale),
            );
            ui.add_space(12.0);
            if theme::pill_button(ui, &palette, &gettext(locale, "Try again"), true).clicked() {
                app.load_profile(id, true);
            }
            return;
        }
        _ => {
            widgets::loading_row(ui, &palette, locale);
            return;
        }
    };
    let mut byline = Vec::new();
    let count = |number: Option<u64>, one: &'static str, many: &'static str| {
        number.map(|number| {
            if number == 1 {
                gettext(locale, one).into_owned()
            } else {
                gettext(locale, many).replace("{count}", &crate::listening::thousands(number))
            }
        })
    };
    // Translators: {count} is a number.
    if let Some(text) = count(view.public_playlists, "1 Public Playlist", "{count} Public Playlists") {
        byline.push((text, None));
    }
    // Translators: {count} is a number.
    if let Some(text) = count(view.followers, "1 Follower", "{count} Followers") {
        byline.push((text, None));
    }
    // Translators: {count} is a number.
    if let Some(text) = count(view.following, "1 Following", "{count} Following") {
        byline.push((text, None));
    }
    hero(
        app,
        ui,
        Hero {
            images: HeroImages {
                image: view.image_url.as_deref(),
                enlarged: view.image_url.as_deref(),
                ..HeroImages::default()
            },
            album_uri: None,
            liked: false,
            kind: gettext(locale, "Profile"),
            title: &view.name,
            description: None,
            byline,
            byline_tooltip: None,
            shared_with: None,
            avatar: None,
            round: true,
            edit: None,
        },
    );
    actions(app, ui, id, &view);
    shelf(app, ui, "profile-playlists", &gettext(locale, "Public Playlists"), &view.playlists);
    shelf(app, ui, "profile-artists", &gettext(locale, "Recently played artists"), &view.artists);
    shelf(app, ui, "profile-followers", &gettext(locale, "Followers"), &view.follower_people);
    shelf(app, ui, "profile-following", &gettext(locale, "Following"), &view.following_people);
    if view.playlists.is_empty()
        && view.artists.is_empty()
        && view.follower_people.is_empty()
        && view.following_people.is_empty()
    {
        ui.add_space(16.0);
        theme::subtle(ui, &palette, &gettext(locale, "Nothing public on this profile yet."));
    }
}

/// Follow or Following (not on your own profile) and Copy link.
fn actions(app: &mut App, ui: &mut egui::Ui, id: &str, view: &ProfileView) {
    let palette = app.palette;
    let locale = app.locale;
    let own = app.user_id() == Some(id);
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        if !own {
            let followed = view.followed.unwrap_or(false);
            let label = if followed {
                gettext(locale, "Following")
            } else {
                gettext(locale, "Follow")
            };
            if theme::pill_button(ui, &palette, &label, false).clicked() {
                app.actions.push(Action::FollowUser {
                    id: id.to_string(),
                    name: view.name.clone(),
                    follow: !followed,
                });
                // Shown at once; the answer rereads the page.
                if let Some(Loadable::Loaded(view)) = app.profiles.get_mut(id) {
                    std::sync::Arc::make_mut(view).followed = Some(!followed);
                }
            }
        }
        if theme::soft_button(
            ui,
            &palette,
            Some(theme::Icon::Copy),
            &gettext(locale, "Copy link to profile"),
            false,
        )
        .clicked()
        {
            ui.ctx()
                .copy_text(format!(
                    "https://open.spotify.com/user/{}",
                    urlencoding::encode(id)
                ));
            app.toast(gettext(locale, "Link copied"));
        }
    });
    ui.add_space(8.0);
}

/// One shelf of cards: playlists open their pages and play, artists open
/// theirs and play, people open their profiles.
fn shelf(app: &mut App, ui: &mut egui::Ui, id: &str, title: &str, items: &[ProfileItem]) {
    if items.is_empty() {
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    widgets::shelf(ui, &palette, app.locale, id, title, |ui| {
        for item in items {
            let kind = crate::util::uri_kind(&item.uri).unwrap_or("");
            let person = kind == "user";
            let (subtitle, cover) = match kind {
                "playlist" => (
                    item.owner
                        .as_ref()
                        .map(|owner| gettext(locale, "By {name}").replace("{name}", owner))
                        .unwrap_or_default(),
                    widgets::CardCover::square(false),
                ),
                "artist" => (
                    gettext(locale, "Artist").into_owned(),
                    widgets::CardCover::portrait(false),
                ),
                _ => (
                    gettext(locale, "Profile").into_owned(),
                    widgets::CardCover {
                        circular: true,
                        ..widgets::CardCover::default()
                    },
                ),
            };
            let card = ui
                .push_id(&item.uri, |ui| {
                    widgets::card(ui, app, item.image_url.as_deref(), &item.name, &subtitle, cover)
                })
                .inner;
            if card.play && !person {
                app.actions.push(Action::PlayContext {
                    uri: item.uri.clone(),
                    offset_uri: None,
                    offset_index: None,
                });
            }
            if card.clicked
                && let Some(page) = Page::from_uri(&item.uri)
            {
                app.actions.push(Action::Open(page));
            }
            if !person {
                fastframe_ui::Menu::new()
                    .id(ui.make_persistent_id(("profile-card-menu", &item.uri)))
                    .show_context(&card.response, |ui| {
                        widgets::context_menu_items(ui, app, &item.uri, &item.name, None);
                    });
            }
        }
    });
}
