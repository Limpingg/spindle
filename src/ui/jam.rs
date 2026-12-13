//! Spindle: the Jam this device hosts. Friends open the link to join and add
//! songs from their own Spotify; the music plays here.

use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, JamState};
use crate::theme;

use super::dialogs::buttons;

pub fn dialog(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    theme::text(ui, gettext(locale, "Jam"), theme::bold(20.0), palette.text);
    ui.add_space(4.0);
    // Spindle: wrapped, as in the other dialogs; one truncated line cut the
    // sentence off at "add s..." on the PC.
    ui.add(
        egui::Label::new(
            egui::RichText::new(gettext(
                locale,
                "Listen together from anywhere. Friends join with the link and add songs from their own Spotify.",
            ))
            .font(theme::regular(13.0))
            .color(palette.secondary),
        )
        .wrap()
        .selectable(false),
    );
    ui.add_space(16.0);
    match app.jam.clone() {
        JamState::Off | JamState::Starting => {
            ui.horizontal(|ui| {
                theme::spinner(ui, 18.0, palette.accent);
                theme::text(
                    ui,
                    gettext(locale, "Starting the Jam…"),
                    theme::regular(14.0),
                    palette.text,
                );
            });
            ui.add_space(16.0);
            buttons(ui, |ui| {
                if theme::pill_button(ui, &palette, &gettext(locale, "Close"), false).clicked() {
                    app.actions.push(Action::CloseDialog);
                }
            });
        }
        JamState::Live(session) => {
            theme::text(
                ui,
                gettext(locale, "Share this link"),
                theme::medium(13.0),
                palette.secondary,
            );
            ui.add_space(4.0);
            // Spindle: clicking the link copies it.
            let link = ui
                .add(
                    egui::Label::new(
                        egui::RichText::new(&session.join_url)
                            .font(theme::regular(14.0))
                            .color(palette.text),
                    )
                    .truncate()
                    .sense(egui::Sense::click()),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(gettext(locale, "Click to copy"));
            if link.clicked() {
                ui.ctx().copy_text(session.join_url.clone());
                app.toast(gettext(locale, "Link copied"));
            }
            ui.add_space(12.0);
            ui.vertical_centered(|ui| qr_code(ui, &session.join_url, 180.0));
            ui.add_space(4.0);
            ui.vertical_centered(|ui| {
                theme::text(
                    ui,
                    gettext(locale, "Scan with a phone camera to join"),
                    theme::regular(12.0),
                    palette.secondary,
                );
            });
            if !session.members.is_empty() {
                ui.add_space(12.0);
                theme::text(
                    ui,
                    gettext(locale, "In the Jam"),
                    theme::medium(13.0),
                    palette.secondary,
                );
                ui.add_space(4.0);
                theme::text(
                    ui,
                    session.members.join(", "),
                    theme::regular(14.0),
                    palette.text,
                );
            }
            ui.add_space(20.0);
            buttons(ui, |ui| {
                if theme::pill_button(ui, &palette, &gettext(locale, "Copy link"), true).clicked() {
                    ui.ctx().copy_text(session.join_url.clone());
                    app.toast(gettext(locale, "Link copied"));
                }
                if theme::pill_button(ui, &palette, &gettext(locale, "End Jam"), false).clicked() {
                    app.actions.push(Action::EndJam);
                }
                if theme::pill_button(ui, &palette, &gettext(locale, "Close"), false).clicked() {
                    app.actions.push(Action::CloseDialog);
                }
            });
        }
        JamState::Ending => {
            ui.horizontal(|ui| {
                theme::spinner(ui, 18.0, palette.accent);
                theme::text(
                    ui,
                    gettext(locale, "Ending the Jam…"),
                    theme::regular(14.0),
                    palette.text,
                );
            });
        }
        JamState::Failed(message) => {
            theme::text(ui, &message, theme::regular(14.0), palette.text);
            ui.add_space(20.0);
            buttons(ui, |ui| {
                if theme::pill_button(ui, &palette, &gettext(locale, "Try again"), true).clicked() {
                    app.jam = JamState::Off;
                    app.actions.push(Action::StartJam);
                }
                if theme::pill_button(ui, &palette, &gettext(locale, "Close"), false).clicked() {
                    app.actions.push(Action::CloseDialog);
                }
            });
        }
    }
}

/// Spindle: the join link as a QR code, drawn as squares on a white tile
/// with a quiet zone so phone cameras read it in light and dark themes.
fn qr_code(ui: &mut egui::Ui, text: &str, size: f32) {
    // Worked out once per link and kept: it was encoded again on every
    // frame the Jam box or the invite card showed.
    let key = ui.id().with(("jam-qr", text));
    let kept = ui.data(|data| data.get_temp::<(usize, std::sync::Arc<[bool]>)>(key));
    let (width, dark) = match kept {
        Some(kept) => kept,
        None => {
            let Ok(code) = qrcode::QrCode::new(text.as_bytes()) else {
                return;
            };
            let made: (usize, std::sync::Arc<[bool]>) = (
                code.width(),
                code.to_colors()
                    .iter()
                    .map(|colour| *colour == qrcode::Color::Dark)
                    .collect(),
            );
            ui.data_mut(|data| data.insert_temp(key, made.clone()));
            made
        }
    };
    let quiet = 4usize;
    let cells = width + quiet * 2;
    let cell = (size / cells as f32).floor().max(1.0);
    let side = cell * cells as f32;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, egui::CornerRadius::same(6), egui::Color32::WHITE);
    for y in 0..width {
        for x in 0..width {
            if dark[y * width + x] {
                let min = rect.min
                    + egui::vec2((x + quiet) as f32 * cell, (y + quiet) as f32 * cell);
                painter.rect_filled(
                    egui::Rect::from_min_size(min, egui::vec2(cell, cell)),
                    0.0,
                    egui::Color32::BLACK,
                );
            }
        }
    }
}

/// Spindle: the Jam at the top of the Queue panel, as Spotify shows it:
/// "<host>'s Jam", the people in it (a click lists them), Invite and End,
/// and an invite card with the link and its QR code. Returns true while the
/// list of people stands in for the queue.
pub fn queue_header(app: &mut App, ui: &mut egui::Ui) -> bool {
    let JamState::Live(session) = &app.jam else {
        app.jam_people_open = false;
        return false;
    };
    let session = session.clone();
    let palette = app.palette;
    let locale = app.locale;
    let host = app
        .user
        .as_ref()
        .and_then(|user| user.display_name.clone())
        .unwrap_or_else(|| gettext(locale, "You").into_owned());
    let people = people(&host, &session.members);
    if app.jam_people_open {
        if theme::link(ui, format!("‹  {}", gettext(locale, "Back to queue")), theme::medium(13.5), palette.secondary)
            .clicked()
        {
            app.jam_people_open = false;
        }
        ui.add_space(14.0);
        theme::text(ui, gettext(locale, "In this Jam"), theme::bold(22.0), palette.text);
        ui.add_space(6.0);
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(gettext(
                            locale,
                            "Listen and add songs together in real time, from anywhere.",
                        ))
                        .font(theme::regular(13.0))
                        .color(palette.secondary),
                    )
                    .wrap(),
                );
            },
            |ui| {
                if theme::pill_button(ui, &palette, &gettext(locale, "Invite"), false).clicked() {
                    app.actions.push(Action::ShowDialog(crate::model::Dialog::Jam));
                }
            },
        );
        ui.add_space(14.0);
        for (index, name) in people.iter().enumerate() {
            ui.horizontal(|ui| {
                avatar(ui, &palette, name, 40.0);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    theme::text(ui, name, theme::semibold(14.0), palette.text);
                    if index == 0 {
                        theme::text(ui, gettext(locale, "Host"), theme::regular(12.5), palette.secondary);
                    }
                });
            });
            ui.add_space(10.0);
        }
        ui.add_space(8.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(gettext(
                    locale,
                    "People in the Jam can see your username and profile picture.",
                ))
                .font(theme::regular(11.5))
                .color(palette.secondary),
            )
            .wrap(),
        );
        return true;
    }
    // Translators: {name} is the Jam host's name.
    let title = gettext(locale, "{name}'s Jam").replace("{name}", &host);
    theme::text(ui, title, theme::bold(22.0), palette.text);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        // The people, overlapping as Spotify draws them; a click lists them.
        let shown = people.len().min(4);
        let size = 30.0;
        let width = size + (shown.saturating_sub(1)) as f32 * size * 0.6;
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, size), egui::Sense::click());
        for (index, name) in people.iter().take(shown).enumerate() {
            let at = egui::Rect::from_min_size(
                rect.min + egui::vec2(index as f32 * size * 0.6, 0.0),
                egui::vec2(size, size),
            );
            paint_avatar(ui, &palette, name, at);
        }
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(gettext(locale, "Who's in the Jam"))
            .clicked()
        {
            app.jam_people_open = true;
        }
        ui.add_space(8.0);
        if theme::pill_button(ui, &palette, &gettext(locale, "Invite"), false).clicked() {
            app.jam_invite_closed = false;
            app.actions.push(Action::ShowDialog(crate::model::Dialog::Jam));
        }
        if theme::pill_button(ui, &palette, &gettext(locale, "End"), false).clicked() {
            app.actions.push(Action::EndJam);
        }
    });
    ui.add_space(12.0);
    if !app.jam_invite_closed {
        egui::Frame::new()
            .fill(palette.surface)
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        theme::text(
                            ui,
                            gettext(locale, "Invite friends to your Jam"),
                            theme::bold(14.0),
                            palette.text,
                        );
                    },
                    |ui| {
                        if theme::icon_button(
                            ui,
                            theme::Icon::X,
                            16.0,
                            palette.secondary,
                            palette.text,
                            &gettext(locale, "Close"),
                        )
                        .clicked()
                        {
                            app.jam_invite_closed = true;
                        }
                    },
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(gettext(
                            locale,
                            "Copy and share the link with your friends, or ask them to scan the QR code.",
                        ))
                        .font(theme::regular(13.0))
                        .color(palette.secondary),
                    )
                    .wrap(),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let qr = 110.0;
                    let room = (ui.available_width() - qr - 12.0).max(0.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(room, qr),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            if theme::soft_button(
                                ui,
                                &palette,
                                Some(theme::Icon::Copy),
                                &gettext(locale, "Copy link"),
                                false,
                            )
                            .clicked()
                            {
                                ui.ctx().copy_text(session.join_url.clone());
                                app.toast(gettext(locale, "Link copied"));
                            }
                        },
                    );
                    qr_code(ui, &session.join_url, qr);
                });
            });
        ui.add_space(12.0);
    }
    false
}

/// The host first, then the others the Jam names, each once.
fn people(host: &str, members: &[String]) -> Vec<String> {
    let mut people = vec![host.to_string()];
    for member in members {
        if !people.iter().any(|known| known == member) {
            people.push(member.clone());
        }
    }
    people
}

fn avatar(ui: &mut egui::Ui, palette: &theme::Palette, name: &str, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    paint_avatar(ui, palette, name, rect);
}

/// A round tile with the person's first letter: the Jam names its people
/// but gives no pictures.
pub(super) fn paint_avatar(ui: &egui::Ui, palette: &theme::Palette, name: &str, rect: egui::Rect) {
    let painter = ui.painter();
    painter.circle_filled(rect.center(), rect.width() / 2.0, palette.panel);
    painter.circle_filled(rect.center(), rect.width() / 2.0 - 1.5, palette.surface_hover);
    let letter = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        theme::semibold(rect.width() * 0.42),
        palette.text,
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_host_leads_and_nobody_shows_twice() {
        let people = super::people("nick", &["nick".into(), "Dina".into(), "Dina".into()]);
        assert_eq!(people, ["nick", "Dina"]);
    }
}
