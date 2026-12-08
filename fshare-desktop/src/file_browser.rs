use std::collections::HashMap;

use gpui_kit::{
    base::Disableable,
    component::{Sizable, button::Button, spinner::Spinner},
    *,
};

use crate::api::{EntryInfo, FShareApi};

pub struct FileBrowser {
    current_path: String,
    cache: HashMap<String, Vec<EntryInfo>>,
}

impl FileBrowser {
    pub fn new(cx: &Context<Self>) -> Self {
        let current_path = "/".to_string();

        let s = Self {
            current_path,
            cache: HashMap::new(),
        };
        s.load_path(cx);
        s
    }

    fn load_path(&self, cx: &Context<Self>) {
        let path = self.current_path.clone();
        cx.spawn(async move |this, cx: &mut AsyncApp| {
            let api = cx.read_global(|api: &FShareApi, _| api.clone());
            let dir = api.get_dir(&path).await;
            if let Some(dir) = dir {
                let _ = this.update(cx, |this, cx| {
                    this.cache.insert(path, dir);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

impl Render for FileBrowser {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        match self.cache.get(&self.current_path) {
            Some(entries) => div()
                .m_2()
                .flex()
                .flex_col()
                .child(
                    div()
                        .py_2()
                        .flex()
                        .flex_row()
                        .child(
                            Button::new("<-")
                                .label("<-")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let mut parts: Vec<_> =
                                        this.current_path.split_inclusive('/').collect();
                                    println!("PARTS:{parts:#?}");
                                    parts.pop();
                                    this.current_path = parts.into_iter().collect();
                                    this.load_path(cx);
                                }))
                                .disabled(self.current_path == "/"),
                        )
                        .child(self.current_path.clone()),
                )
                .child("Directories")
                .child(
                    div()
                        .px_3()
                        .children(entries.iter().filter(|e| e.is_dir).map(|e| {
                            let relative_name_clone = e.relative_name.clone();
                            return div()
                                .id(e.relative_name.clone())
                                .p_2()
                                .hover(|style| style.bg(rgb(0xaaaaaa)))
                                .child(e.relative_name.clone())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.current_path =
                                        format!("{}{}/", &this.current_path, &relative_name_clone);
                                    this.load_path(cx);
                                }));
                        })),
                )
                .child("Files")
                .child(
                    div().px_3().children(
                        entries
                            .iter()
                            .filter(|e| !e.is_dir)
                            .map(|e| e.relative_name.clone()),
                    ),
                ),

            None => div()
                .flex()
                .h_full()
                .justify_center()
                .items_center()
                .child(Spinner::new().with_size(Pixels::from(100.))),
        }
    }
}
