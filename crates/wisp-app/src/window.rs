use std::cell::Cell;
use std::process::ExitCode;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, Pixels, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

const SURFACE: u32 = 0x191b20;
const PRIMARY_TEXT: u32 = 0xf3f4f6;
const SECONDARY_TEXT: u32 = 0xb9bec9;

struct WispWindow;

impl Render for WispWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .bg(rgb(SURFACE))
            .font_family("Segoe UI Variable")
            .text_color(rgb(PRIMARY_TEXT))
            .text_size(px(32.0))
            .child("Wisp")
            .child(
                div()
                    .text_size(px(16.0))
                    .text_color(rgb(SECONDARY_TEXT))
                    .child("Development build"),
            )
    }
}

fn initial_bounds(cx: &App) -> Bounds<Pixels> {
    let mut desired = size(px(1500.0), px(950.0));
    let Some(display) = cx.primary_display() else {
        return Bounds::centered(None, desired, cx);
    };

    let area = display.visible_bounds();
    desired.width = desired.width.min(area.size.width * 0.9);
    desired.height = desired.height.min(area.size.height * 0.9);
    let mut origin = area.origin;
    origin.x += (area.size.width - desired.width) * 0.5;
    origin.y += (area.size.height - desired.height) * 0.5;
    Bounds::new(origin, desired)
}

pub(crate) fn run() -> ExitCode {
    let status = Rc::new(Cell::new(ExitCode::FAILURE));
    let startup_status = Rc::clone(&status);

    gpui_platform::application().run(move |cx: &mut App| {
        // Until tray support exists, the last window owns the session lifetime.
        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(initial_bounds(cx))),
            titlebar: Some(TitlebarOptions {
                title: Some("Wisp".into()),
                ..Default::default()
            }),
            ..Default::default()
        };

        let opening = cx.open_window(options, |_, cx| cx.new(|_| WispWindow));
        cx.spawn(async move |cx| {
            let result = opening.await;
            // The application may already be shutting down when the task completes.
            cx.update(|cx| match result {
                Ok(_) => {
                    startup_status.set(ExitCode::SUCCESS);
                    cx.activate(true);
                }
                Err(error) => {
                    eprintln!("Could not open the Wisp window: {error}");
                    cx.quit();
                }
            });
        })
        .detach();
    });

    status.get()
}
