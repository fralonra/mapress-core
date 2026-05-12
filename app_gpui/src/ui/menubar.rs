use gpui::{App, Menu, Window, div, prelude::*};
use zed_ui::{ContextMenu, DropdownMenu};

// use zed_ui::DropdownMenu;

#[derive(IntoElement)]
pub struct MenuBar {
    menus: Vec<Menu>,
}

impl RenderOnce for MenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // div().children([
        //     DropdownMenu::new("menu_file", "File", menu)
        // ])
        div().children(self.menus.iter().map(|menu| {
            DropdownMenu::new(
                menu.name.clone(),
                format!("menu-{}", menu.name),
                ContextMenu::build(window, cx, |menu, _, cx| menu),
            )
        }))
    }
}

impl MenuBar {
    pub fn new(menus: Vec<Menu>) -> Self {
        MenuBar { menus }
    }
}
