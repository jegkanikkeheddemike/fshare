use gpui_kit::{component::TitleBar, *};

use crate::file_browser::FileBrowser;

pub struct FShareApp {
    browser: Entity<FileBrowser>,
}

impl FShareApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            browser: cx.new(|cx| FileBrowser::new(cx)),
        }
    }
}

impl Render for FShareApp {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        div()
            .flex()
            .flex_col()
            .child(TitleBar::new().child(div().child("FShare")))
            .child(self.browser.clone())
    }
}
