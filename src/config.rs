use std::path::PathBuf;
use anyhow::Context;
use code_docs::{code_docs_enum, code_docs_struct, DocumentedEnum, DocumentedStruct};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicUsize;

// NOTE this id is used to number actions automatically so the user does not have to but the code
// can still use the ids for state management
static ITEM_ID: AtomicUsize = AtomicUsize::new(1);

fn reset_id() {
    ITEM_ID.store(1, std::sync::atomic::Ordering::Relaxed);
}

fn next_id() -> usize {
    ITEM_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

fn next_id_str() -> String {
    format!("item#{}", next_id())
}

code_docs_struct! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct RadioItem {
        pub label: String,

        #[serde(default)]
        pub enabled: bool,

        #[serde(default)]
        pub visible: bool,

        #[serde(default)]
        pub icon_name: Option<String>,

        #[serde(default)]
        pub icon_path: Option<PathBuf>,
    }
}

impl Default for RadioItem {
    fn default() -> Self {
        Self {
            label: "Unnamed".to_string(),
            enabled: true,
            visible: true,
            icon_name: None,
            icon_path: None,
        }
    }
}

code_docs_struct! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MenuItemStandard {
        pub label: String,

        #[serde(default)]
        pub id: String,

        #[serde(default)]
        pub enabled: bool,

        #[serde(default)]
        pub visible: bool,

        #[serde(default)]
        pub icon_name: Option<String>,

        #[serde(default)]
        pub icon_path: Option<PathBuf>,

        #[serde(default)]
        pub command: Option<String>,
    }
}

impl Default for MenuItemStandard {
    fn default() -> Self {
        Self {
            label: "Unnamed".to_string(),
            id: next_id_str(),
            enabled: true,
            visible: true,
            icon_name: None,
            icon_path: None,
            command: None,
        }
    }
}

code_docs_struct! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MenuItemCheck {
        pub label: String,

        #[serde(default)]
        pub id: String,

        #[serde(default)]
        pub enabled: bool,

        #[serde(default)]
        pub visible: bool,

        #[serde(default)]
        pub icon_name: Option<String>,

        #[serde(default)]
        pub icon_path: Option<PathBuf>,

        /// Makes the checkbox start checked
        #[serde(default)]
        pub checked: bool,

        /// Called each time it is pressed, first argument is state
        #[serde(default)]
        pub command: Option<String>,

        /// Called only when checkmark is toggled on
        #[serde(default)]
        pub command_on: Option<String>,

        /// Called only when checkmark is toggled off
        #[serde(default)]
        pub command_off: Option<String>,
    }
}

impl Default for MenuItemCheck {
    fn default() -> Self {
        Self {
            label: "Unnamed".to_string(),
            id: next_id_str(),
            enabled: true,
            visible: true,
            icon_name: None,
            icon_path: None,
            checked: false,
            command: None,
            command_on: None,
            command_off: None,
        }
    }
}

code_docs_struct! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MenuItemSubMenu {
        pub label: String,

        #[serde(default)]
        pub enabled: bool,

        #[serde(default)]
        pub visible: bool,

        #[serde(default)]
        pub icon_name: Option<String>,

        #[serde(default)]
        pub icon_path: Option<PathBuf>,

        #[serde(default)]
        pub items: Vec<MenuItem>,
    }
}

impl Default for MenuItemSubMenu {
    fn default() -> Self {
        Self {
            label: "Unnamed".to_string(),
            enabled: true,
            visible: true,
            icon_name: None,
            icon_path: None,
            items: vec![],
        }
    }
}

code_docs_struct! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MenuItemRadioGroup {
        pub label: String,

        #[serde(default = "next_id_str")]
        pub id: String,

        #[serde(default)]
        pub enabled: bool,

        #[serde(default)]
        pub visible: bool,

        #[serde(default)]
        pub icon_name: Option<String>,

        #[serde(default)]
        pub icon_path: Option<PathBuf>,

        #[serde(default)]
        pub items: Vec<RadioItem>,

        /// Which item is selected in the radio group
        #[serde(default)]
        pub index: usize,

        #[serde(default)]
        pub command_on_change: Option<String>,
    }
}

impl Default for MenuItemRadioGroup {
    fn default() -> Self {
        Self {
            label: "Unnamed".to_string(),
            id: next_id_str(),
            enabled: true,
            visible: true,
            icon_name: None,
            icon_path: None,
            items: vec![],
            index: 0,
            command_on_change: None,
        }
    }
}

code_docs_enum! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub enum MenuItem {
        Separator,
        Standard(MenuItemStandard),
        Check(MenuItemCheck),
        SubMenu(MenuItemSubMenu),
        RadioGroup(MenuItemRadioGroup),
    }
}

code_docs_struct! {
    #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
    pub struct Config {
        /// Tray indicator identifier, must be unique
        pub id: String,

        /// Title shown when hovering over tray icon
        pub title: String,

        /// Adds exit menu entry at the bottom
        #[serde(default)]
        pub impl_exit: bool,

        // NOTE this is meant for one script to do everything so you dont have to write too much
        // configuration in the RON format
        // TODO in detail what arguments are passed
        /// Command ran when any action is triggered
        #[serde(default)]
        pub command_any_action: Option<String>,

        /// Should left click open the menu automatically
        #[serde(default)]
        pub open_menu_on_activate: bool,

        /// Command ran when icon is pressed with left click
        #[serde(default)]
        pub command_activate: Option<String>,

        /// Command ran when icon is pressed with middle click
        #[serde(default)]
        pub command_activate_secondary: Option<String>,

        /// Command ran when icon is pressed with icon is scrolled
        #[serde(default)]
        pub command_scroll: Option<String>,

        /// Command ran when icon is pressed with icon is scrolled up
        #[serde(default)]
        pub command_scroll_up: Option<String>,

        /// Command ran when icon is pressed with icon is scrolled down
        #[serde(default)]
        pub command_scroll_down: Option<String>,

        /// Icon name of the tray icon
        #[serde(default)]
        pub icon_name: Option<String>,

        /// Icon path of the tray icon
        #[serde(default)]
        pub icon_path: Option<String>,

        /// The items of the menu
        #[serde(default)]
        pub items: Vec<MenuItem>,
    }
}

impl Config {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let contents = std::fs::read_to_string(path)
            .with_context(|| anyhow::anyhow!("could not read {path:?}"))?;

        Self::from_string(&contents)
    }

    pub fn from_string(input: &str) -> anyhow::Result<Self> {
        // reset id always
        reset_id();

        ron::from_str(input)
            .with_context(|| anyhow::anyhow!("Could not parse input string"))
    }
}
