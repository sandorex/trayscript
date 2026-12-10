mod cli;
mod config;
mod docs;

use std::collections::{HashMap, HashSet};
use clap::Parser;
use ksni::TrayMethods;

// TODO make an option where you can update the icon dynamically, maybe even from text?

// TODO allow inputting data in RON or JSON format like update on newline? something like proycon-wayout
// the point is to allow building complex interface with simple script

// TODO a pipe or smth that allows script to store state?
// TODO this could allow state in the tray icon? i could do shell command and then deserialize
// output for variables etc?
//
// but the point is if you keep the state you could write a shell script that can run depending on
// the state like 'brightness.sh {brightness}' so you scroll and it triggers with brightness?
// very similar to how waybar/eww work

#[derive(Debug, Default)]
struct TrayIcon {
    pub config: config::Config,

    /// Contains state of CheckBox items
    checkbox_state: HashSet<String>,

    /// Contains state of RadioGroup items
    radiogroup_state: HashMap<String, usize>,
}

impl TrayIcon {
    pub fn convert(&self, item: config::MenuItem) -> ksni::MenuItem<Self> {
        use ksni::menu::*;

        // TODO icon_data loading
        match item {
            config::MenuItem::Separator => ksni::MenuItem::<Self>::Separator,
            config::MenuItem::Standard(standard) => ksni::MenuItem::Standard(StandardItem {
                label: standard.label,
                enabled: standard.enabled,
                visible: standard.visible,
                icon_name: standard.icon_name.unwrap_or_default(),
                activate: Box::new(move |s| {
                    log::debug!("Item {:?} activated", standard.id);

                    if let Some(command) = &s.config.command_any_action {
                        Self::execute(command, vec![&standard.id, "item"]);
                    }

                    if let Some(command) = &standard.command {
                        Self::execute(command, vec![]);
                    }
                }),

                ..Default::default()
            }),
            config::MenuItem::Check(check) => ksni::MenuItem::Checkmark(CheckmarkItem {
                label: check.label,
                enabled: check.enabled,
                visible: check.visible,
                icon_name: check.icon_name.unwrap_or_default(),
                checked: self.checkbox_state.contains(&check.id) != check.checked, // NOTE: XOR
                activate: Box::new(move |s| {
                    let value = s.checkbox_state.contains(&check.id) != check.checked;
                    log::debug!("CheckBox {:?} activated, value: {value} -> {}", check.id, !value);

                    let value_str = format!("{}", value);
                    if let Some(command) = &s.config.command_any_action {
                        Self::execute(command, vec![&check.id, "check", &value_str]);
                    }

                    if let Some(command) = &check.command {
                        Self::execute(command, vec![&value_str]);
                    }

                    let on = || {
                        if let Some(command) = &check.command_on {
                            Self::execute(command, vec![]);
                        }
                    };

                    let off = || {
                        if let Some(command) = &check.command_off {
                            Self::execute(command, vec![]);
                        }
                    };

                    if s.checkbox_state.contains(&check.id) {
                        s.checkbox_state.remove(&check.id);

                        if check.checked {
                            on();
                        } else {
                            off();
                        }
                    } else {
                        s.checkbox_state.insert(check.id.clone());

                        if check.checked {
                            off();
                        } else {
                            on();
                        }
                    }
                }),
                ..Default::default()
            }),
            config::MenuItem::RadioGroup(group) => ksni::MenuItem::RadioGroup(RadioGroup {
                // use the predefined index for first value
                selected: *self.radiogroup_state.get(&group.id).unwrap_or(&group.index),
                select: Box::new(move |s, i| {
                    let old = s.radiogroup_state.insert(group.id.clone(), i).unwrap_or(group.index);
                    log::debug!("RadioGroup {:?} activated, index: {old} -> {i}", group.id);

                    let index = format!("{}", i);
                    if let Some(command) = &s.config.command_any_action {
                        Self::execute(command, vec![&group.id, "radio", &index]);
                    }

                    if let Some(command) = &group.command_on_change {
                        Self::execute(command, vec![&index]);
                    }
                }),
                options: group.items.into_iter().map(|x| ksni::menu::RadioItem {
                    label: x.label,
                    enabled: x.enabled,
                    visible: x.visible,
                    icon_name: x.icon_name.unwrap_or_default(),
                    ..Default::default()
                }).collect(),
                ..Default::default()
            }),
            config::MenuItem::SubMenu(menu) => ksni::MenuItem::SubMenu(SubMenu {
                label: menu.label,
                enabled: menu.enabled,
                visible: menu.visible,
                icon_name: menu.icon_name.unwrap_or_default(),
                // just convert the items
                submenu: menu.items.clone().into_iter().map(|x| self.convert(x)).collect(),
                ..Default::default()
            }),
        }
    }

    // TODO make command an option?
    fn execute(command: &str, args: Vec<&str>) {
        println!("would execute \"{command} {}\"", args.join(" "));
    }
}

// TODO how do i make it dynamic whether i want the menu to open on left click?
// i dont even see a function to call the menu myself??
impl ksni::Tray for TrayIcon {
    fn id(&self) -> String {
        self.config.id.clone()
    }

    fn icon_name(&self) -> String {
        self.config.icon_name.clone().unwrap_or_default()
    }

    fn title(&self) -> String {
        self.config.title.clone()
    }

    fn scroll(&mut self, delta: i32, orientation: ksni::Orientation) {
        log::debug!("Scroll {delta} {orientation:?}");

        match orientation {
            ksni::Orientation::Horizontal => {}, // TODO im ignoring it for now
            ksni::Orientation::Vertical => {
                let delta_str = format!("{}", delta);
                if let Some(command) = &self.config.command_any_action {
                    Self::execute(command, vec![&self.id(), "vscroll", &delta_str]);
                }

                if let Some(command) = &self.config.command_scroll {
                    Self::execute(command, vec![&delta_str]);
                }

                // NOTE i do not want negative sign in these arguments
                let delta_str = format!("{}", delta.abs());
                if delta > 0 {
                    if let Some(command) = &self.config.command_scroll_up {
                        Self::execute(command, vec![&delta_str]);
                    }
                } else {
                    if let Some(command) = &self.config.command_scroll_down {
                        Self::execute(command, vec![&delta_str]);
                    }
                }
            },
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        log::debug!("Activate");

        if let Some(command) = &self.config.command_any_action {
            Self::execute(command, vec![&self.id(), "activate"]);
        }

        if let Some(command) = &self.config.command_activate {
            Self::execute(command, vec![]);
        }
    }

    fn secondary_activate(&mut self, _x: i32, _y: i32) {
        log::debug!("Activate2");

        if let Some(command) = &self.config.command_any_action {
            Self::execute(command, vec![&self.id(), "activate2"]);
        }

        if let Some(command) = &self.config.command_activate_secondary {
            Self::execute(command, vec![]);
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;

        // NOTE these cannot be cached due to the state of RadioGroup and CheckBox
        let mut items: Vec<ksni::MenuItem<Self>> = Vec::new();

        for item in &self.config.items {
            items.push(self.convert(item.clone()));
        }

        if self.config.impl_exit {
            items.push(MenuItem::Standard(StandardItem {
                label: "Exit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| std::process::exit(0)), // TODO does this quit properly?
                ..Default::default()
            }));
        }

        items
    }
}

// TODO read the actual config file from cli args
#[tokio::main(flavor = "current_thread")]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(
        if cfg!(debug_assertions) {
            // more verbose output for debug builds
            "debug"
        } else {
            // NOTE as the utility is not meant to be ran manually a little verbosity is ok
            "info"
        }
    )).init();

    // TODO prevent starting twice with same config, prob use the id?

    let cli_args = cli::Cli::parse();
    dbg!(&cli_args);

    if cli_args.docs {
        docs::print_docs();
        return;
    }

    // TODO
    if cli_args.example {
        todo!("example not implemented yet");
    }

    let config = config::Config {
        id: "io.github.sandorex.trayscript".to_string(),
        impl_exit: true,
        items: vec![
            config::MenuItem::Standard(config::MenuItemStandard {
                ..Default::default()
            }),
            config::MenuItem::Standard(config::MenuItemStandard {
                ..Default::default()
            }),
            config::MenuItem::Check(config::MenuItemCheck {
                ..Default::default()
            }),
            config::MenuItem::Check(config::MenuItemCheck {
                id: "my_checkbox".to_string(),
                label: "inverted".to_string(),
                checked: true,
                ..Default::default()
            }),
            config::MenuItem::Separator,
            config::MenuItem::RadioGroup(config::MenuItemRadioGroup {
                index: 2,
                items: vec![
                    config::RadioItem {
                        ..Default::default()
                    },
                    config::RadioItem {
                        ..Default::default()
                    },
                    config::RadioItem {
                        ..Default::default()
                    }
                ],
                ..Default::default()
            }),
            config::MenuItem::SubMenu(config::MenuItemSubMenu {
                items: vec![
                    config::MenuItem::Standard(config::MenuItemStandard {
                        label: "Hello!".to_string(),
                        ..Default::default()
                    }),
                    config::MenuItem::Standard(config::MenuItemStandard {
                        label: "World!".to_string(),
                        ..Default::default()
                    }),
                    config::MenuItem::SubMenu(config::MenuItemSubMenu {
                        items: vec![
                            config::MenuItem::Standard(config::MenuItemStandard {
                                label: "World!".to_string(),
                                ..Default::default()
                            }),
                            config::MenuItem::Standard(config::MenuItemStandard {
                                label: "Hello!".to_string(),
                                ..Default::default()
                            }),
                        ],
                        ..Default::default()
                    }),
                ],
                ..Default::default()
            }),
            config::MenuItem::Separator,
        ],
        ..Default::default()
    };

    if config.id.trim().is_empty() {
        log::error!("Config id is empty");
        return;
    }

    log::info!("Initialization id={:?} title={:?}", config.id, config.title);

    println!("{}", ron::ser::to_string_pretty(&config, ron::ser::PrettyConfig::default()).unwrap());

    let tray = TrayIcon {
        config,
        ..Default::default()
    };

    let _handle = tray.spawn().await.unwrap();

    std::future::pending().await
}
