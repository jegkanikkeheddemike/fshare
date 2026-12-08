use gpui_kit::{AppContext, Pixels, Size, WindowBounds, WindowOptions, application, init};
use native_theme_gpui::{apply_system_theme, icons::WidgetIcons};

use crate::{api::FShareApi, app::FShareApp};

mod api;
mod app;
mod file_browser;

#[tokio::main]
async fn main() {
    let icons = WidgetIcons::new();
    application()
        .with_assets(icons.assets(gpui_kit::assets::Assets))
        .run(move |cx| {
            init(cx);
            icons.install(cx);
            apply_system_theme(&native_theme_gpui::SystemTheme::from_system().unwrap(), cx);

            cx.set_global(FShareApi::new());

            let opened = gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::centered(
                        Size::new(Pixels::from(1920. / 2.), Pixels::from(1080. / 2.)),
                        cx,
                    )),

                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|cx| FShareApp::new(cx)),
            );
            if let Err(error) = opened {
                eprintln!("could not open the window: {error}");
            }
        });
}
