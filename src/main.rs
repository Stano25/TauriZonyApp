#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod errors;
pub mod excel;
mod jobs;
pub mod measurements;
mod settings;
mod ui;
pub mod utm;

use gpui_kit::{self as kit, *};

fn main() {
    kit::application()
        .with_assets(kit::assets::Assets)
        .run(|cx| {
            kit::init(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(800.), px(600.)),
                    cx,
                ))),
                window_min_size: Some(size(px(680.), px(420.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Zóny App".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let open = kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| ui::Zony::new(window, cx))
            });
            cx.spawn(async move |cx| {
                if open.await.is_err() {
                    rfd::MessageDialog::new()
                        .set_title("Zóny App")
                        .set_description("Nepodarilo sa otvoriť hlavné okno aplikácie.")
                        .set_level(rfd::MessageLevel::Error)
                        .show();
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
}
