//! Spindle: what one frame of the interface costs, on a library the size
//! of a real one. Not part of the ordinary tests: timings depend on the
//! machine, so it prints them and nothing fails.
//!
//! ```text
//! cargo +1.98.0 test --release --no-default-features --lib frame_costs -- \
//!     --ignored --nocapture --test-threads 1
//! ```

use std::time::{Duration, Instant};

use crate::api::models::{Page as ApiPage, PlayableItem, PlaylistItem};
use crate::app::App;
use crate::model::{Loadable, Page};

const PLAYLISTS: usize = 300;
const SONGS: usize = 3000;

/// The demo's app with a long sidebar and one long playlist.
fn big_library() -> (egui::Context, App) {
    let (ctx, mut app) = crate::demo::tests::frame_cost_app();
    let playlists: Vec<_> = (0..PLAYLISTS).map(crate::demo::playlist).collect();
    for playlist in &playlists {
        app.saved.insert(playlist.uri.clone(), true);
    }
    app.library.playlists = Loadable::Loaded(playlists);
    let rows = (0..SONGS)
        .map(|index| PlaylistItem {
            added_at: Some("2026-10-21T10:00:00Z".into()),
            item: Some(PlayableItem::Track(crate::demo::track(index))),
            ..PlaylistItem::default()
        })
        .collect::<Vec<_>>();
    if let Some(page) = app.playlist_pages.get_mut("pl1") {
        page.items = Default::default();
        page.items.absorb(
            0,
            ApiPage {
                total: SONGS as u32,
                items: rows,
                ..ApiPage::default()
            },
        );
    }
    (ctx, app)
}

struct Cost {
    draw: Duration,
    tessellate: Duration,
}

fn frame(ctx: &egui::Context, app: &mut App, time: f64, events: Vec<egui::Event>) -> Cost {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1389.0, 868.0),
        )),
        time: Some(time),
        events,
        focused: true,
        ..Default::default()
    };
    let started = Instant::now();
    let mut output = ctx.run_ui(input, |ui| app.frame_ui(ui));
    let draw = started.elapsed();
    let started = Instant::now();
    let shapes = std::mem::take(&mut output.shapes);
    let primitives = ctx.tessellate(shapes, output.pixels_per_point);
    let tessellate = started.elapsed();
    std::hint::black_box(primitives.len());
    output.textures_delta.clear();
    Cost { draw, tessellate }
}

fn median(mut values: Vec<Duration>) -> f64 {
    values.sort();
    values[values.len() / 2].as_secs_f64() * 1e6
}

#[test]
#[ignore = "prints timings; run it by hand"]
fn frame_costs() {
    let pages = [
        ("home", Page::Home),
        ("playlist", Page::Playlist("pl1".into())),
        ("liked", Page::LikedSongs),
        ("settings", Page::Settings),
    ];
    let only = std::env::var("FRAME_PAGE").ok();
    let frames: usize = std::env::var("FRAME_COUNT")
        .ok()
        .and_then(|count| count.parse().ok())
        .unwrap_or(400);
    for (name, page) in pages {
        if only.as_deref().is_some_and(|only| only != name) {
            continue;
        }
        let (ctx, mut app) = big_library();
        app.open(page);
        let mut time = 0.0;
        for _ in 0..60 {
            time += 1.0 / 60.0;
            frame(&ctx, &mut app, time, Vec::new());
        }
        for (what, scroll) in [("still", false), ("scrolling", true)] {
            let (mut draw, mut tessellate) = (Vec::new(), Vec::new());
            for index in 0..frames {
                time += 1.0 / 60.0;
                let events = if scroll {
                    let up = index % 200 >= 100;
                    vec![
                        egui::Event::PointerMoved(egui::pos2(800.0, 500.0)),
                        egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(0.0, if up { 60.0 } else { -60.0 }),
                            phase: egui::TouchPhase::Move,
                            modifiers: egui::Modifiers::NONE,
                            source: egui::MouseWheelSource::Unknown,
                        },
                    ]
                } else {
                    Vec::new()
                };
                let cost = frame(&ctx, &mut app, time, events);
                draw.push(cost.draw);
                tessellate.push(cost.tessellate);
            }
            println!(
                "{name:<10} {what:<10} draw {:>7.0} us   tessellate {:>7.0} us",
                median(draw),
                median(tessellate)
            );
        }
    }
}

/// The logic alone, which is all that runs behind a fullscreen game (one
/// pass each two seconds) and in the tray.
#[test]
#[ignore = "prints timings; run it by hand"]
fn logic_costs() {
    let (ctx, mut app) = big_library();
    let mut costs = Vec::new();
    for index in 0..1000 {
        let input = egui::RawInput {
            time: Some(index as f64),
            focused: false,
            ..Default::default()
        };
        let mut started = Instant::now();
        let mut output = ctx.run_ui(input, |ui| {
            started = Instant::now();
            app.background_frame(ui.ctx());
            costs.push(started.elapsed());
        });
        output.textures_delta.clear();
    }
    println!("logic pass {:>7.1} us", median(costs));
}
