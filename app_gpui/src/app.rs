use gpui::{
    Point, SharedString, TitlebarOptions, Window, WindowOptions, div, point, prelude::*, px, white,
};
use gpui_platform::application;
use zed_ui::ActiveTheme;

use crate::{app, app_menu::app_menus, ui::MenuBar};

const APP_TITLE: &'static str = "Mapress";

struct MapressApp {}

impl Render for MapressApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(white())
        // div().size_full().bg(cx.theme().colors().background)
    }
}

impl MapressApp {
    fn new() -> Self {
        MapressApp {}
    }
}

pub fn run_app() {
    application().run(|cx| {
        // gpui_component::init(cx);

        let menubar = MenuBar::new(app_menus());

        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::new(APP_TITLE)),

                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|_| MapressApp::new()),
        )
        .unwrap();

        cx.activate(true);
    });
}
