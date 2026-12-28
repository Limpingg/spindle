//! The playback queue, as a page or as a side panel.

use std::sync::Arc;

use egui::{Align, Layout, Rect, UiBuilder};

use crate::api::models::PlayableItem;
use crate::app::App;
use crate::i18n::{Locale, gettext};
use crate::model::{Action, DragTrack, Loadable, QueueTab, RowContext};
use crate::theme::{self, Icon};

use super::widgets::{self, TrackRow};

/// Spindle: headings start where the rows' covers do.
const ROW_INSET: f32 = 10.0;
pub fn page(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    ui.add_space(8.0);
    // The queue refreshes on track changes, additions, and while visible.
    // Spindle: a yes or no, without a list of every queued song made on
    // each frame to count it.
    let offer_save = !queue_is_empty(app) || app.now_playing().is_some();
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(app.locale, "Queue"),
            theme::bold(28.0),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if save_button(ui, &palette, offer_save, app.locale) {
                app.actions.push(Action::SaveQueueAsPlaylist);
            }
        });
    });
    ui.add_space(12.0);
    contents(app, ui, false);
}

pub fn side_panel(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let fit = super::yielding_panel(
        ui,
        "queue-panel",
        theme::SIDE_PANEL_MIN_WIDTH..=560.0,
        app.settings.queue_width,
        ui.available_width() - super::topbar::least_width(ui.ctx()),
    );
    let panel = egui::Panel::right("queue-panel")
        .resizable(true)
        .default_size(app.settings.queue_width)
        .size_range(fit.range.clone())
        .show_separator_line(false)
        .frame(theme::side_panel_frame(&palette));
    let response = panel.show(ui, |ui| {
        let window_controls = super::window_controls_reservation(
            ui.ctx(),
            app.show_queue_panel,
            app.show_lyrics_panel,
            ui.available_width(),
        );
        ui.add_space(window_controls.queue_top);
        // Measure buttons first and give the remaining width to the chips.
        // Without `shrink_left`, wrapped chips can overlap the close button.
        let tab = app.queue_tab;
        let offer_save = tab == QueueTab::Queue && (!queue_is_empty(app) || app.now_playing().is_some());
        let mut close = false;
        let mut save = false;
        let mut picked_tab = None;
        let title = gettext(app.locale, "Queue");
        let close_label = gettext(app.locale, "Close");
        let locale = app.locale;
        // Spindle: in a narrow panel the second tab goes by its short name
        // and the buttons move together, or its last letters ran under them.
        let tabs = [gettext(locale, "Queue"), gettext(locale, "Recently played")];
        let tabs_width: f32 = tabs
            .iter()
            .map(|label| {
                ui.painter()
                    .layout_no_wrap(label.to_string(), theme::bold(16.0), palette.text)
                    .size()
                    .x
            })
            .sum();
        let button = theme::icon_button_side(ui.ctx(), 18.0);
        let narrow = tabs_width + 24.0 + 3.0 * (button + 8.0) > ui.available_width();
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                // Spindle: Spotify's two tabs in the header, the chosen one
                // white and underlined in green.
                let _ = &title;
                ui.spacing_mut().item_spacing.x = if narrow { 12.0 } else { 24.0 };
                for (choice, label) in [
                    (QueueTab::Queue, gettext(locale, "Queue")),
                    (QueueTab::Recents, gettext(locale, "Recently played")),
                ] {
                    let chosen = tab == choice;
                    let shown = if narrow && choice == QueueTab::Recents {
                        gettext(locale, "Recent")
                    } else {
                        label.clone()
                    };
                    let response = ui
                        .add(
                            egui::Label::new(
                                egui::RichText::new(shown.as_ref())
                                    .font(theme::bold(16.0))
                                    .color(if chosen { palette.text } else { palette.secondary }),
                            )
                            .truncate()
                            .selectable(false)
                            .sense(egui::Sense::click()),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    // A tab reads as a button that is selected or not.
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::Button,
                            true,
                            chosen,
                            label.as_ref(),
                        )
                    });
                    if chosen {
                        let rect = response.rect;
                        ui.painter().line_segment(
                            [
                                egui::pos2(rect.left(), rect.bottom() + 6.0),
                                egui::pos2(rect.right(), rect.bottom() + 6.0),
                            ],
                            egui::Stroke::new(2.0, palette.accent),
                        );
                    }
                    if response.clicked() && !chosen {
                        picked_tab = Some(choice);
                    }
                }
            },
            |ui| {
                if narrow {
                    ui.spacing_mut().item_spacing.x = 0.0;
                }
                close = theme::icon_button(
                    ui,
                    Icon::X,
                    18.0,
                    palette.secondary,
                    palette.text,
                    &close_label,
                )
                .clicked();
                save = save_button(ui, &palette, offer_save, locale);
                sleep_button(app, ui);
            },
        );
        ui.add_space(12.0);
        if let Some(tab) = picked_tab {
            app.actions.push(Action::SetQueueTab(tab));
        }
        if close {
            app.actions.push(Action::ToggleQueuePanel);
        }
        if save {
            app.actions.push(Action::SaveQueueAsPlaylist);
        }
        ui.add_space(8.0);
        // Lazy load recents when tab becomes visible.
        if app.queue_tab == QueueTab::Recents
            && !app.recents.loading
            && !app.recents.complete
            && app.recents.items.is_empty()
            && app.recents.error.is_none()
        {
            app.actions.push(Action::LoadMoreRecents);
        }
        // Spindle: the list reaches ROW_INSET into the panel's margin, so
        // the covers and headings sit on the title's and chips' edge and
        // only the hover fill steps out past it.
        let mut list = ui.available_rect_before_wrap();
        list.min.x -= ROW_INSET;
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(list));
        let ui = &mut ui;
        // Spindle: rows fade at the panel's foot, like the library list.
        ui.spacing_mut().scroll.fade.strength = 1.0;
        ui.spacing_mut().scroll.fade.size = 48.0;
        crate::autoscroll::show(
            ui,
            "queue-panel-scroll",
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                // Keep rows and headings clear of the scroll bar.
                .content_margin(egui::Margin {
                    left: 0,
                    right: 4,
                    top: 0,
                    bottom: 0,
                }),
            egui::Vec2b::new(false, true),
            |ui| {
                // Spindle: a Jam leads the queue, as in Spotify.
                if app.queue_tab == QueueTab::Queue && super::jam::queue_header(app, ui) {
                    return;
                }
                match app.queue_tab {
                    QueueTab::Queue => contents(app, ui, true),
                    QueueTab::Recents => recents_contents(app, ui),
                }
            },
        );
    });
    let width = response.response.rect.width();
    // Adopt the drawn width only from the person's own drag. The panel
    // also draws clamped copies of widths chosen elsewhere (the
    // fullscreen column shares this setting below the panel minimum),
    // and those must never overwrite the remembered width.
    if (width - app.settings.queue_width).abs() > 1.0 && super::panel_dragged(ui, "queue-panel") {
        app.settings.queue_width = width;
        app.actions.push(Action::SettingsChanged);
    }
}

/// Fullscreen queue column width bounds, shared with the lyrics layout
/// so both agree without duplicating numbers.
pub(crate) const FULLSCREEN_COLUMN_MIN: f32 = 240.0;
pub(crate) const FULLSCREEN_COLUMN_MAX: f32 = 380.0;

/// The column width a drag gesture works from: the drawn width, not the
/// saved one. The saved side-panel width can sit outside this column's
/// range, and starting there would swallow the first movement back
/// inside it.
pub(crate) fn fullscreen_column_drag_width(saved: f32, delta_x: f32) -> f32 {
    let drawn = saved.clamp(FULLSCREEN_COLUMN_MIN, FULLSCREEN_COLUMN_MAX);
    (drawn - delta_x).clamp(FULLSCREEN_COLUMN_MIN, FULLSCREEN_COLUMN_MAX)
}

/// The queue as the right column of lyrics fullscreen: the same rows as
/// the side panel, without the resizable panel chrome. The caller provides
/// the rect; everything here draws inside it.
pub fn fullscreen_column(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    // Drag strip on the column's left edge: same persisted width the side
    // panel uses, so both follow each resize. Explicit id, stable across
    // frames for the whole drag gesture.
    let strip = egui::Rect::from_min_size(
        egui::pos2(ui.max_rect().left() - 4.0, ui.max_rect().top()),
        egui::vec2(8.0, ui.max_rect().height()),
    );
    let grip = ui.interact(
        strip,
        egui::Id::unique("queue-column-resize"),
        egui::Sense::drag(),
    );
    if grip.hovered() || grip.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn);
    }
    // Gutter between the divider and the content, mirroring the side
    // panel's frame margin, so headings never touch the edge.
    let mut inner = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(
        egui::pos2(ui.max_rect().left() + 12.0, ui.max_rect().top()),
        ui.max_rect().max,
    )));
    let ui = &mut inner;
    // The handle stays invisible until hovered, then fades a slim edge in:
    // the theme text color, so it reads white on dark and black on bright.
    let show = ui.ctx().animate_value_with_time(
        egui::Id::unique("queue-column-edge"),
        if grip.hovered() || grip.dragged() {
            1.0
        } else {
            0.0
        },
        0.15,
    );
    if show > 0.0 {
        ui.painter().vline(
            strip.center().x,
            strip.y_range(),
            egui::Stroke::new(1.0, palette.text.linear_multiply(show)),
        );
    }
    if grip.dragged() {
        let width = fullscreen_column_drag_width(app.settings.queue_width, grip.drag_delta().x);
        if (width - app.settings.queue_width).abs() > 0.5 {
            app.settings.queue_width = width;
            app.actions.push(Action::SettingsChanged);
        }
    }
    let tab = app.queue_tab;
    let offer_save = tab == QueueTab::Queue && (!queue_is_empty(app) || app.now_playing().is_some());
    let mut picked = None;
    let mut close = false;
    let mut save = false;
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            ui.add_space(4.0);
            picked = widgets::chips(
                ui,
                &palette,
                &[
                    (QueueTab::Queue, &gettext(app.locale, "Queue")),
                    (QueueTab::Recents, &gettext(app.locale, "Recent")),
                ],
                tab,
            );
        },
        |ui| {
            close = theme::icon_button(
                ui,
                Icon::X,
                18.0,
                palette.secondary,
                palette.text,
                &gettext(app.locale, "Close"),
            )
            .clicked();
            save = save_button(ui, &palette, offer_save, app.locale);
        },
    );
    if let Some(tab) = picked {
        app.actions.push(Action::SetQueueTab(tab));
    }
    if close {
        app.actions.push(Action::ToggleQueuePanel);
    }
    if save {
        app.actions.push(Action::SaveQueueAsPlaylist);
    }
    ui.add_space(8.0);
    // Lazy load recents when tab becomes visible.
    if app.queue_tab == QueueTab::Recents
        && !app.recents.loading
        && !app.recents.complete
        && app.recents.items.is_empty()
        && app.recents.error.is_none()
    {
        app.actions.push(Action::LoadMoreRecents);
    }
    crate::autoscroll::show(
        ui,
        "queue-fullscreen-scroll",
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            // Keep rows and headings clear of the scroll bar.
            .content_margin(egui::Margin {
                left: 0,
                right: 12,
                top: 0,
                bottom: 0,
            }),
        egui::Vec2b::new(false, true),
        |ui| match app.queue_tab {
            QueueTab::Queue => contents(app, ui, true),
            QueueTab::Recents => recents_contents(app, ui),
        },
    );
}

/// Saves the current and upcoming queue as a playlist.
fn save_button(
    ui: &mut egui::Ui,
    palette: &crate::theme::Palette,
    offer: bool,
    locale: Locale,
) -> bool {
    offer
        && theme::icon_button(
            ui,
            Icon::ListPlus,
            18.0,
            palette.secondary,
            palette.text,
            &gettext(locale, "Save as a playlist"),
        )
        .clicked()
}

/// Spindle: the sleep timer's moon. Green while a timer runs; its menu
/// sets one or turns it off.
fn sleep_button(app: &mut App, ui: &mut egui::Ui) {
    use crate::sleep::{CHOICES, SleepTimer};
    let palette = app.palette;
    let locale = app.locale;
    // A timer set from the playing song's menu shows here too.
    let tooltip = match &app.sleep {
        None => match &app.sleep_timer {
            None => gettext(locale, "Sleep timer").to_string(),
            Some(crate::app::SleepTimer::Track { .. }) => {
                gettext(locale, "Pauses when this song ends").to_string()
            }
            Some(crate::app::SleepTimer::Deadline(end)) => {
                gettext(locale, "Pauses in {minutes} min").replace(
                    "{minutes}",
                    &SleepTimer::At(*end).minutes_left().unwrap_or(0).to_string(),
                )
            }
        },
        Some(SleepTimer::AfterSong { .. }) => gettext(locale, "Pauses when this song ends").to_string(),
        Some(timer) => gettext(locale, "Pauses in {minutes} min").replace(
            "{minutes}",
            &timer.minutes_left().unwrap_or(0).to_string(),
        ),
    };
    let running = app.sleep.is_some() || app.sleep_timer.is_some();
    let color = if running {
        palette.accent
    } else {
        palette.secondary
    };
    let response = theme::icon_button(ui, Icon::Moon, 17.0, color, palette.text, &tooltip);
    fastframe_ui::Menu::new().show(&response, |ui| {
        for minutes in CHOICES {
            let label = gettext(locale, "{minutes} minutes").replace("{minutes}", &minutes.to_string());
            if super::widgets::menu_item(ui, &palette, None, &label) {
                app.sleep = Some(SleepTimer::in_minutes(minutes));
                app.sleep_timer = None;
            }
        }
        if let Some(now) = app.now_playing()
            && super::widgets::menu_item(ui, &palette, None, &gettext(locale, "End of this song"))
        {
            app.sleep = Some(SleepTimer::after_song(now.uri, now.position_ms));
            app.sleep_timer = None;
        }
        if running
            && super::widgets::menu_item(ui, &palette, Some(Icon::X), &gettext(locale, "Turn off timer"))
        {
            app.sleep = None;
            app.sleep_timer = None;
        }
    });
}

/// Clears manual rows from the active local queue.
fn clear_button(app: &mut App, ui: &mut egui::Ui) {
    if !app.can_clear_queue() {
        return;
    }
    let palette = app.palette;
    if theme::icon_button(
        ui,
        Icon::Trash,
        18.0,
        palette.secondary,
        palette.text,
        &gettext(app.locale, "Clear queue"),
    )
    .clicked()
    {
        app.actions.push(Action::ClearQueue);
    }
}

/// A song was dropped on the queue this frame: the primary button was
/// released while a drag was over the given rect.
fn queue_drop(ui: &egui::Ui, rect: egui::Rect) -> Option<Arc<DragTrack>> {
    if ui.rect_contains_pointer(rect)
        && ui.input(|input| input.pointer.button_released(egui::PointerButton::Primary))
    {
        egui::DragAndDrop::take_payload::<DragTrack>(ui.ctx())
    } else {
        None
    }
}

/// Space below the now-playing row and below Playing next, before the next
/// section's heading.
const SECTION_GAP: f32 = 14.0;

fn contents(app: &mut App, ui: &mut egui::Ui, compact: bool) {
    let palette = app.palette;
    // Neither the Web API nor librespot can reorder or insert into a live
    // remote queue, so without local playback active a song dropped from
    // elsewhere just appends, same as the "Add to queue" menu item.
    let reorderable = app.queue_locally_reorderable();
    if !reorderable
        && let Some(track) = queue_drop(ui, ui.clip_rect())
        // A row of the queue itself is queued already and cannot move
        // here, so appending it would only queue the song a second time.
        && !track.from_queue
    {
        app.actions.push(Action::QueueMany {
            songs: track
                .items
                .iter()
                .map(|item| (item.uri().to_string(), item.name().to_string()))
                .collect(),
        });
    }
    match &app.queue {
        Loadable::Loaded(_) => {}
        Loadable::Loading | Loadable::NotLoaded => {
            widgets::loading_row(ui, &palette, app.locale);
            return;
        }
        Loadable::Failed(error) => {
            let error = error.clone();
            widgets::error_row(ui, app, &error, Some(crate::model::Page::Queue));
            return;
        }
    };
    let now = app.now_playing();
    // Prefer the player's current track because the Web API can lag after a
    // skip.
    let current: Option<PlayableItem> = match &now {
        Some(now) => app
            .queue
            .get()
            .and_then(|queue| queue.currently_playing.clone())
            .filter(|item| item.uri() == now.uri)
            .or_else(|| app.now_playing_item()),
        None => app
            .queue
            .get()
            .and_then(|queue| queue.currently_playing.clone()),
    };
    // Where the songs come from, above the song itself. A radio has no
    // page, so its name is plain text.
    if let Some(from) = app.playing_from().filter(|_| current.is_some()) {
        ui.horizontal(|ui| {
            ui.add_space(ROW_INSET);
            // Spindle: one word space between the label and the name.
            ui.spacing_mut().item_spacing.x = 4.0;
            theme::text(
                ui,
                gettext(app.locale, "Playing from"),
                theme::regular(13.0),
                palette.secondary,
            );
            match from.page {
                Some(page) => {
                    if theme::link(ui, from.name, theme::semibold(13.0), palette.text).clicked() {
                        app.actions.push(Action::Open(page));
                    }
                }
                None => {
                    theme::text(ui, from.name, theme::semibold(13.0), palette.text);
                }
            }
        });
        ui.add_space(8.0);
    }
    if let Some(current) = current.as_ref() {
        ui.horizontal(|ui| {
            ui.add_space(ROW_INSET);
            theme::text(
                ui,
                gettext(app.locale, "Now playing"),
                theme::semibold(14.0),
                palette.text,
            );
        });
        ui.add_space(4.0);
        let context = RowContext::Uris(Arc::from([current.uri().to_string()]));
        widgets::track_row(
            ui,
            app,
            TrackRow {
                index: 0,
                number: Some(1),
                item: current,
                context: &context,
                show_cover: true,
                show_album: !compact,
                added_at: None,
                added_by: None,
                added_by_id: None,
                show_added_by: false,
                show_plays: false,
                compact,
                thin: false,
                shift: 0.0,
                picked: false,
                picked_songs: &[],
                picked_positions: &[],
                position: None,
            },
        );
        ui.add_space(SECTION_GAP);
    }
    if queue_is_empty(app) {
        // Nothing queued at all yet: the only slot a drop could land on is
        // the first one.
        if reorderable
            && let Some(track) = queue_drop(ui, ui.clip_rect())
            // A queue row still held once the queue has emptied is the
            // song that just started, not a song to queue again.
            && !track.from_queue
        {
            app.actions.push(Action::InsertInQueue {
                items: track.items.clone(),
                position: 0,
            });
        }
        widgets::empty_state(
            ui,
            &palette,
            Icon::ListVideo,
            &gettext(app.locale, "Nothing queued"),
            &gettext(app.locale, "Queued songs appear here."),
        );
        return;
    }
    let row_height = if compact {
        theme::COMPACT_ROW_HEIGHT
    } else {
        theme::ROW_HEIGHT
    };
    let queue_len = app.queue.get().map(|queue| queue.queue.len()).unwrap_or(0);
    // The user's own songs get their own section on top; the playing
    // context's rows follow under the usual heading. One numbering runs
    // through both, because that is the order things play.
    let queued_len = app.queued_rows_len().min(queue_len);
    if queued_len > 0 {
        // The trash sits with the songs it removes: only this section is
        // the user's to clear, the context below plays itself.
        ui.horizontal(|ui| {
            ui.add_space(ROW_INSET);
            theme::text(
                ui,
                gettext(
                    app.locale,
                    // Translators: Songs added manually, before the current playlist or album continues.
                    "Playing next",
                ),
                theme::semibold(14.0),
                palette.text,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                clear_button(app, ui);
            });
        });
        ui.add_space(4.0);
        if reorderable && egui::DragAndDrop::has_payload_of_type::<DragTrack>(ui.ctx()) {
            widgets::scroll_during_drag(ui);
        }
        let gap = ui.spacing().item_spacing.y;
        // Calculate the nearest drop slot from fixed row height because
        // virtualized rows are not all available during drawing.
        let list_top = ui.cursor().top();
        // Bound the hit test to Playing next's own rows and the space below
        // them, where the append-at-the-end slot sits. The scroll area's
        // clip rect also covers Next up below, which is never a drop target.
        let section_rect = egui::Rect::from_min_max(
            egui::pos2(ui.clip_rect().left(), list_top),
            egui::pos2(
                ui.clip_rect().right(),
                list_top + queued_len as f32 * (row_height + gap) + SECTION_GAP,
            ),
        );
        let move_slot = reorderable
            .then(|| {
                let held = egui::DragAndDrop::payload::<DragTrack>(ui.ctx())?;
                // A queue row that carries no place to move from is a
                // Next up row, or one picked up while another device was
                // playing. It cannot move, and inserting it would queue a
                // second copy of its song, so it gets no slot.
                if held.from_queue && held.from.is_none() {
                    return None;
                }
                if !ui.rect_contains_pointer(section_rect) {
                    return None;
                }
                let pos = ui
                    .ctx()
                    .pointer_latest_pos()
                    .filter(|pos| section_rect.contains(*pos))?;
                let row = (pos.y - list_top) / (row_height + gap);
                (row >= 0.0).then(|| (row.round() as usize).min(queued_len))
            })
            .flatten();
        warm_queue_covers(ui, app, 0, queued_len, row_height + gap, compact);
        widgets::virtual_rows(ui, queued_len, row_height + gap, |ui, index| {
            let width = ui.available_width();
            let shift = ui.ctx().animate_value_with_time(
                ui.scope_id().with(("queue-move-shift", index)),
                match move_slot {
                    Some(slot) if index < slot => -4.0,
                    Some(_) => 4.0,
                    None => 0.0,
                },
                crate::motion::seconds(ui.ctx(), 0.12),
            );
            queue_row(app, ui, index, compact, shift);
            ui.allocate_space(egui::vec2(width, gap));
        });
        if let Some(slot) = move_slot {
            let y = list_top + slot as f32 * (row_height + gap);
            ui.painter().hline(
                ui.max_rect().x_range().shrink(8.0),
                y,
                egui::Stroke::new(2.0, palette.accent),
            );
            if ui.input(|input| input.pointer.button_released(egui::PointerButton::Primary))
                && let Some(track) = egui::DragAndDrop::take_payload::<DragTrack>(ui.ctx())
            {
                match track.from.as_ref() {
                    // Spindle: a Next up row dropped into Playing next.
                    Some((origin, from))
                        if origin == "queue" && (*from as usize) >= queued_len =>
                    {
                        app.actions.push(Action::ArrangeNextUp {
                            from: *from as usize,
                            uri: track.items[0].uri().to_string(),
                            to: slot,
                        });
                    }
                    Some((origin, from)) if origin == "queue" => {
                        let from = *from as usize;
                        let uri = track.items[0].uri();
                        // Playback can advance mid-drag and shift queue
                        // indices; trust the recorded one only if it still
                        // names the dragged song, otherwise find where that
                        // song actually sits now. Not there at all means it
                        // left the queue, so there is nothing left to move.
                        let from = if app.manual_queue.get(from).map(String::as_str) == Some(uri) {
                            Some(from)
                        } else {
                            app.manual_queue.iter().position(|queued| queued == uri)
                        };
                        // A row dropped back on its own edges moves nothing.
                        if let Some(from) = from
                            && slot != from
                            && slot != from + 1
                        {
                            app.actions.push(Action::MoveInQueue { from, to: slot });
                        }
                    }
                    _ => {
                        app.actions.push(Action::InsertInQueue {
                            items: track.items.clone(),
                            position: slot,
                        });
                    }
                }
            }
        }
        ui.add_space(SECTION_GAP);
    }
    // With Playing next empty, the panel holds no drop target at all: every
    // row on it belongs to Next up, which plays from the context and is never
    // rewritten. The player bar's Queue button still takes the drop.
    if queue_len > queued_len {
        ui.horizontal(|ui| {
            ui.add_space(ROW_INSET);
            theme::text(
                ui,
                gettext(
                    app.locale,
                    // Translators: Upcoming songs from the current playlist or album, after manually queued songs.
                    "Next up",
                ),
                theme::semibold(14.0),
                palette.text,
            );
        });
        ui.add_space(4.0);
        // Spindle: a Next up row can be dragged within Next up too; see
        // `Action::ArrangeNextUp`. Other drops do not land here.
        let next_len = queue_len - queued_len;
        let arranging = reorderable
            && egui::DragAndDrop::payload::<DragTrack>(ui.ctx()).is_some_and(|track| {
                matches!(&track.from, Some((origin, from))
                    if origin == "queue" && (*from as usize) >= queued_len)
            });
        if arranging {
            widgets::scroll_during_drag(ui);
        }
        let list_top = ui.cursor().top();
        let section_rect = egui::Rect::from_min_max(
            egui::pos2(ui.clip_rect().left(), list_top),
            egui::pos2(
                ui.clip_rect().right(),
                list_top + next_len as f32 * row_height,
            ),
        );
        let arrange_slot = arranging
            .then(|| {
                let pos = ui
                    .ctx()
                    .pointer_latest_pos()
                    .filter(|pos| section_rect.contains(*pos))?;
                let row = (pos.y - list_top) / row_height;
                (row >= 0.0).then(|| (row.round() as usize).min(next_len))
            })
            .flatten();
        warm_queue_covers(ui, app, queued_len, next_len, row_height, compact);
        widgets::virtual_rows(ui, next_len, row_height, |ui, index| {
            let shift = ui.ctx().animate_value_with_time(
                ui.id().with(("queue-arrange-shift", index)),
                match arrange_slot {
                    Some(slot) if index < slot => -4.0,
                    Some(_) => 4.0,
                    None => 0.0,
                },
                crate::motion::seconds(ui.ctx(), 0.12),
            );
            queue_row(app, ui, queued_len + index, compact, shift);
        });
        if let Some(slot) = arrange_slot {
            let y = list_top + slot as f32 * row_height;
            ui.painter().hline(
                ui.max_rect().x_range().shrink(8.0),
                y,
                egui::Stroke::new(2.0, palette.accent),
            );
            if ui.input(|input| input.pointer.button_released(egui::PointerButton::Primary))
                && let Some(track) = egui::DragAndDrop::take_payload::<DragTrack>(ui.ctx())
                && let Some((_, from)) = track.from.as_ref()
            {
                app.actions.push(Action::ArrangeNextUp {
                    from: *from as usize,
                    uri: track.items[0].uri().to_string(),
                    to: queued_len + slot,
                });
            }
        }
    }
}

fn queue_is_empty(app: &App) -> bool {
    app.queue.get().is_none_or(|queue| queue.queue.is_empty())
}

fn recents_contents(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    // Share the rows to avoid borrow issues while drawing. The rows are both
    // histories as one: what was played here, which Spotify is never told
    // about, and what Spotify knows of every other device.
    let items = Arc::clone(&app.recents_view);
    let loading = app.recents.loading;
    let error = app.recents.error.clone();
    let complete = app.recents.complete;
    let loaded_once = app.recents.loaded_once;

    if items.is_empty() {
        if loading {
            widgets::loading_row(ui, &palette, app.locale);
            return;
        }
        if let Some(err) = error {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                theme::icon(ui, Icon::CircleAlert, 16.0, palette.danger);
                theme::text(ui, &err, theme::regular(13.0), palette.secondary);
                if theme::soft_button(
                    ui,
                    &palette,
                    Some(Icon::Refresh),
                    &gettext(app.locale, "Retry"),
                    false,
                )
                .clicked()
                {
                    app.actions.push(Action::ReloadRecents);
                }
            });
            return;
        }
        if loaded_once {
            widgets::empty_state(
                ui,
                &palette,
                Icon::Clock,
                &gettext(app.locale, "No recent plays"),
                &gettext(app.locale, "Played songs appear here."),
            );
        } else {
            widgets::loading_row(ui, &palette, app.locale);
        }
        return;
    }

    // Show error inline if we have items but also an error on next page.
    if let Some(err) = error {
        ui.horizontal(|ui| {
            theme::icon(ui, Icon::CircleAlert, 14.0, palette.danger);
            theme::text(ui, &err, theme::regular(12.0), palette.secondary);
            if theme::soft_button(
                ui,
                &palette,
                Some(Icon::Refresh),
                &gettext(app.locale, "Retry"),
                false,
            )
            .clicked()
            {
                app.actions.push(Action::LoadMoreRecents);
            }
        });
        ui.add_space(4.0);
    }

    let row_height = theme::COMPACT_ROW_HEIGHT;
    // Build PlayableItems on the fly; virtual_rows needs stable index.
    widgets::virtual_rows(ui, items.len(), row_height, |ui, index| {
        let entry = &items[index];
        // Need owned PlayableItem for track_row; clone track.
        let item = PlayableItem::Track(entry.track.clone());
        let context = RowContext::Uris(Arc::from([entry.track.uri.clone()]));
        widgets::track_row(
            ui,
            app,
            TrackRow {
                index,
                number: None,
                item: &item,
                context: &context,
                show_cover: true,
                show_album: false,
                added_at: entry.played_at.as_deref(),
                added_by: None,
                added_by_id: None,
                show_added_by: false,
                show_plays: false,
                compact: true,
                thin: false,
                shift: 0.0,
                picked: false,
                picked_songs: &[],
                picked_positions: &[],
                position: None,
            },
        );
    });

    // Footer: loading more or load more trigger
    if loading {
        ui.add_space(8.0);
        widgets::loading_row(ui, &palette, app.locale);
    } else if !complete {
        ui.add_space(8.0);
        // Auto-load when near end, plus manual button as fallback.
        let can_load = app.recents.can_load_more();
        // Check if scroll is near end (same heuristic as widgets::load_more_when_near_end)
        let clip = ui.clip_rect();
        let cursor = ui.cursor().top();
        if can_load && cursor - clip.bottom() < 900.0 {
            app.actions.push(Action::LoadMoreRecents);
        }
        if theme::soft_button(
            ui,
            &palette,
            Some(Icon::Refresh),
            &gettext(app.locale, "Load more"),
            false,
        )
        .clicked()
        {
            app.actions.push(Action::LoadMoreRecents);
        }
    }
}

/// Fetches the covers of the queue's songs a little past those on screen,
/// for the `count` rows from `first` on that one `virtual_rows` call lays out.
fn warm_queue_covers(
    ui: &egui::Ui,
    app: &App,
    first: usize,
    count: usize,
    row_height: f32,
    compact: bool,
) {
    let songs = app.queue.get().map(|queue| queue.queue.as_slice());
    widgets::warm_row_covers(ui, app, count, row_height, compact, |index| {
        songs?.get(first + index)
    });
}

/// One row of the queue, numbered and indexed by its place in the whole
/// queue, whichever section it sits in. `shift` parts rows around the slot
/// a dragged row would land in, in the "Playing next" section only.
fn queue_row(app: &mut App, ui: &mut egui::Ui, index: usize, compact: bool, shift: f32) {
    let Some(item) = app
        .queue
        .get()
        .and_then(|queue| queue.queue.get(index))
        .cloned()
    else {
        return;
    };
    widgets::track_row(
        ui,
        app,
        TrackRow {
            index,
            number: Some(index + 1),
            item: &item,
            context: &RowContext::Queue,
            show_cover: true,
            show_album: !compact,
            added_at: None,
            added_by: None,
            added_by_id: None,
            show_added_by: false,
            show_plays: false,
            compact,
            thin: false,
            shift,
            picked: false,
            picked_songs: &[],
            picked_positions: &[],
            position: None,
        },
    );
}
