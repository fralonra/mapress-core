use gpui::{App, Menu, MenuItem, OsAction};

pub fn app_menus() -> Vec<Menu> {
    vec![
        Menu {
            name: "File".into(),
            disabled: false,
            items: vec![
                // MenuItem::action("New", workspace::NewFile),
                // MenuItem::action("New Window", workspace::NewWindow),
                // MenuItem::separator(),
                // #[cfg(not(target_os = "macos"))]
                // MenuItem::action("Open File...", workspace::OpenFiles),
                // MenuItem::action(
                //     if cfg!(not(target_os = "macos")) {
                //         "Open Folder..."
                //     } else {
                //         "Open…"
                //     },
                //     workspace::Open::default(),
                // ),
                // MenuItem::action(
                //     "Open Recent...",
                //     zed_actions::OpenRecent {
                //         create_new_window: false,
                //     },
                // ),
                // MenuItem::action(
                //     "Open Remote...",
                //     zed_actions::OpenRemote {
                //         create_new_window: false,
                //         from_existing_connection: false,
                //     },
                // ),
                // MenuItem::separator(),
                // MenuItem::action("Add Folder to Project…", workspace::AddFolderToProject),
                // MenuItem::separator(),
                // MenuItem::action("Save", workspace::Save { save_intent: None }),
                // MenuItem::action("Save As…", workspace::SaveAs),
                // MenuItem::action("Save All", workspace::SaveAll { save_intent: None }),
                // MenuItem::separator(),
                // MenuItem::action(
                //     "Close Editor",
                //     workspace::CloseActiveItem {
                //         save_intent: None,
                //         close_pinned: true,
                //     },
                // ),
                // MenuItem::action("Close Project", workspace::CloseProject),
                // MenuItem::action("Close Window", workspace::CloseWindow),
            ],
        },
        Menu {
            name: "Edit".into(),
            disabled: false,
            items: vec![
                // MenuItem::os_action("Undo", editor::actions::Undo, OsAction::Undo),
                // MenuItem::os_action("Redo", editor::actions::Redo, OsAction::Redo),
                // MenuItem::separator(),
                // MenuItem::os_action("Cut", editor::actions::Cut, OsAction::Cut),
                // MenuItem::os_action("Copy", editor::actions::Copy, OsAction::Copy),
                // MenuItem::action("Copy and Trim", editor::actions::CopyAndTrim),
                // MenuItem::os_action("Paste", editor::actions::Paste, OsAction::Paste),
                // MenuItem::separator(),
                // MenuItem::action("Find", search::buffer_search::Deploy::find()),
                // MenuItem::action("Find in Project", workspace::DeploySearch::default()),
                // MenuItem::separator(),
                // MenuItem::action(
                //     "Toggle Line Comment",
                //     editor::actions::ToggleComments::default(),
                // ),
            ],
        },
        Menu {
            name: "Selection".into(),
            disabled: false,
            items: vec![
                // MenuItem::os_action(
                //     "Select All",
                //     editor::actions::SelectAll,
                //     OsAction::SelectAll,
                // ),
                // MenuItem::action("Expand Selection", editor::actions::SelectLargerSyntaxNode),
                // MenuItem::action("Shrink Selection", editor::actions::SelectSmallerSyntaxNode),
                // MenuItem::action("Select Next Sibling", editor::actions::SelectNextSyntaxNode),
                // MenuItem::action(
                //     "Select Previous Sibling",
                //     editor::actions::SelectPreviousSyntaxNode,
                // ),
                // MenuItem::separator(),
                // MenuItem::action(
                //     "Add Cursor Above",
                //     editor::actions::AddSelectionAbove {
                //         skip_soft_wrap: true,
                //     },
                // ),
                // MenuItem::action(
                //     "Add Cursor Below",
                //     editor::actions::AddSelectionBelow {
                //         skip_soft_wrap: true,
                //     },
                // ),
                // MenuItem::action(
                //     "Select Next Occurrence",
                //     editor::actions::SelectNext {
                //         replace_newest: false,
                //     },
                // ),
                // MenuItem::action(
                //     "Select Previous Occurrence",
                //     editor::actions::SelectPrevious {
                //         replace_newest: false,
                //     },
                // ),
                // MenuItem::action("Select All Occurrences", editor::actions::SelectAllMatches),
                // MenuItem::separator(),
                // MenuItem::action("Move Line Up", editor::actions::MoveLineUp),
                // MenuItem::action("Move Line Down", editor::actions::MoveLineDown),
                // MenuItem::action("Duplicate Selection", editor::actions::DuplicateLineDown),
            ],
        },
        Menu {
            name: "View".into(),
            disabled: false,
            items: vec![],
        },
        Menu {
            name: "Window".into(),
            disabled: false,
            items: vec![
                // MenuItem::action("Minimize", super::Minimize),
                // MenuItem::action("Zoom", super::Zoom),
                MenuItem::separator(),
            ],
        },
        Menu {
            name: "Help".into(),
            disabled: false,
            items: vec![
                // MenuItem::action(
                //     "Documentation",
                //     super::OpenBrowser {
                //         url: "https://zed.dev/docs".into(),
                //     },
                // ),
                // MenuItem::action("Zed Repository", feedback::OpenZedRepo),
                // MenuItem::action(
                //     "Zed Twitter",
                //     super::OpenBrowser {
                //         url: "https://twitter.com/zeddotdev".into(),
                //     },
                // ),
                // MenuItem::action(
                //     "Join the Team",
                //     super::OpenBrowser {
                //         url: "https://zed.dev/jobs".into(),
                //     },
                // ),
            ],
        },
    ]
}
