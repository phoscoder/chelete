mod ui;

use chelete_lib::database::{self, DbState};
use chelete_lib::prefs::Prefs;
use gpui_kit::{px, size, AppContext as _, Bounds, SharedString, TitlebarOptions, WindowBounds, WindowOptions};
use std::sync::Arc;

fn main() {
    let db = Arc::new(DbState(
        database::init_database().expect("failed to open database"),
    ));

    let prefs = Prefs::load();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            ui::init_theme(&prefs, cx);
            ui::install(cx);
            cx.on_action(|_: &ui::Quit, cx| cx.quit());
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1100.), px(700.)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("Chelete")),
                    ..Default::default()
                }),
                // Lets window rules and the desktop entry find the app (class "chelete").
                app_id: Some("chelete".into()),
                window_min_size: Some(size(px(760.), px(520.))),
                // See-through and blurred for the glass style.
                window_background: ui::window_background(cx),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| ui::Shell::new(db, prefs, true, window, cx))
            })
            .expect("open window");
            cx.activate(true);
        });
}
