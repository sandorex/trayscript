use std::path::PathBuf;
use anyhow::Context;
use code_docs::{code_docs_enum, code_docs_struct, DocumentedStruct};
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

fn default_true() -> bool { true }

code_docs_struct! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct RadioItem {
        pub label: String,

        /// @optional
        #[serde(default = "default_true")]
        pub enabled: bool,

        /// @optional
        #[serde(default = "default_true")]
        pub visible: bool,

        /// @optional
        #[serde(default)]
        pub icon_name: Option<String>,

        /// @optional
        #[serde(default)]
        pub icon_path: Option<String>,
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

// TODO rename to Generic or Item or smth??
code_docs_struct! {
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct MenuItemStandard {
        pub label: String,

        /// @optional
        #[serde(default = "next_id_str")]
        pub id: String,

        /// @optional
        #[serde(default = "default_true")]
        pub enabled: bool,

        /// @optional
        #[serde(default = "default_true")]
        pub visible: bool,

        /// @optional
        #[serde(default)]
        pub icon_name: Option<String>,

        /// @optional
        #[serde(default)]
        pub icon_path: Option<String>,

        /// @optional
        /// Command ran when item is clicked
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
    #[serde(deny_unknown_fields)]
    pub struct MenuItemCheck {
        pub label: String,

        /// @optional
        #[serde(default = "next_id_str")]
        pub id: String,

        /// @optional
        #[serde(default = "default_true")]
        pub enabled: bool,

        /// @optional
        #[serde(default = "default_true")]
        pub visible: bool,

        /// @optional
        #[serde(default)]
        pub icon_name: Option<String>,

        /// @optional
        #[serde(default)]
        pub icon_path: Option<String>,

        /// @optional
        /// Makes the checkbox start checked
        #[serde(default)]
        pub checked: bool,

        /// @optional
        /// Called each time it is pressed, first argument is state
        #[serde(default)]
        pub command: Option<String>,

        /// @optional
        /// Called only when checkmark is toggled on
        #[serde(default)]
        pub command_on: Option<String>,

        /// @optional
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
    #[serde(deny_unknown_fields)]
    pub struct MenuItemSubMenu {
        pub label: String,

        /// @optional
        #[serde(default = "default_true")]
        pub enabled: bool,

        /// @optional
        #[serde(default = "default_true")]
        pub visible: bool,

        /// @optional
        #[serde(default)]
        pub icon_name: Option<String>,

        /// @optional
        #[serde(default)]
        pub icon_path: Option<String>,

        /// Items contained in the submenu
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
    #[serde(deny_unknown_fields)]
    pub struct MenuItemRadioGroup {
        /// @optional
        #[serde(default = "next_id_str")]
        pub id: String,

        /// @optional
        #[serde(default = "default_true")]
        pub enabled: bool,

        /// @optional
        #[serde(default = "default_true")]
        pub visible: bool,

        /// @optional
        #[serde(default)]
        pub icon_name: Option<String>,

        /// @optional
        #[serde(default)]
        pub icon_path: Option<PathBuf>,

        /// Radio items contained inside the group
        pub items: Vec<RadioItem>,

        /// @optional
        /// Which item is selected in the radio group at the start
        #[serde(default)]
        pub index: usize,

        /// @optional
        /// Command called whenever the selected index changes with new index as the argument
        #[serde(default)]
        pub command_on_change: Option<String>,
    }
}

impl Default for MenuItemRadioGroup {
    fn default() -> Self {
        Self {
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
    /// Contains all the settings for the tray icon and its items
    #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Config {
        /// Tray indicator identifier, must be unique
        pub id: String,

        /// Title shown when hovering over tray icon
        pub title: String,

        /// @optional
        /// Description showed in tooltip / hover
        #[serde(default)]
        pub description: Option<String>,

        /// @optional
        /// Shell command to use, it is passed verbatim so make sure to write it properly for
        /// example bash `bash -c`
        ///
        /// Defaults to `bash -c`
        #[serde(default)]
        pub shell: Option<Vec<String>>,

        /// @optional
        /// Adds exit menu entry at the bottom
        #[serde(default)]
        pub impl_exit: bool,

        /// @optional
        /// Command ran when any action is triggered, first argument is always id of the element
        #[serde(default)]
        pub command_any_action: Option<String>,

        /// @optional
        /// Command ran when icon is pressed with left click
        #[serde(default)]
        pub command_activate: Option<String>,

        /// @optional
        /// Command ran when icon is pressed with middle click
        #[serde(default)]
        pub command_activate_secondary: Option<String>,

        /// @optional
        /// Command ran when icon is pressed with icon is scrolled
        #[serde(default)]
        pub command_scroll: Option<String>,

        /// @optional
        /// Command ran when icon is pressed with icon is scrolled up
        #[serde(default)]
        pub command_scroll_up: Option<String>,

        /// @optional
        /// Command ran when icon is pressed with icon is scrolled down
        #[serde(default)]
        pub command_scroll_down: Option<String>,

        /// @optional
        /// Icon name of the tray icon
        #[serde(default)]
        pub icon_name: Option<String>,

        /// @optional
        /// Icon path of the tray icon
        #[serde(default)]
        pub icon_path: Option<String>,

        /// The items of the menu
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

        let options = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);

        options.from_str(input)
            .with_context(|| anyhow::anyhow!("Could not parse input string"))
    }
}
