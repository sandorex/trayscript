mod cli;
mod config;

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
                activate: Box::new(move |_| {
                    Self::execute_any(&standard.id, "");

                    if let Some(command) = &standard.command {
                        Self::execute(command, "");
                    }
                    // println!("activate id {:?}", standard.id);
                    // println!("command should be ran {:?}", standard.command.as_ref());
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
                    let value = format!("{}", (s.checkbox_state.contains(&check.id) != check.checked));
                    Self::execute_any(&check.id, &value);

                    if let Some(command) = &check.command {
                        // TODO this should also get the value argument
                        Self::execute(command, &value);
                    }

                    let on = || {
                        if let Some(command) = &check.command_on {
                            Self::execute(command, "");
                        }
                    };

                    let off = || {
                        if let Some(command) = &check.command_off {
                            Self::execute(command, "");
                        }
                    };
                    // println!("activate id {:?}", check.id);
                    // println!("command should be ran {:?}", check.command.as_ref());

                    if s.checkbox_state.contains(&check.id) {
                        s.checkbox_state.remove(&check.id);

                        if check.checked {
                            on();
                            // println!("command when on {:?}", check.command_on.as_ref());
                        } else {
                            off();
                            // println!("command when off {:?}", check.command_off.as_ref());
                        }
                    } else {
                        s.checkbox_state.insert(check.id.clone());

                        if check.checked {
                            off();
                            // println!("command when off {:?}", check.command_on.as_ref());
                        } else {
                            on();
                            // println!("command when on {:?}", check.command_off.as_ref());
                        }
                    }
                }),
                ..Default::default()
            }),
            config::MenuItem::RadioGroup(group) => ksni::MenuItem::RadioGroup(RadioGroup {
                // use the predefined index for first value
                selected: *self.radiogroup_state.get(&group.id).unwrap_or(&group.index),
                select: Box::new(move |s, i| {
                    s.radiogroup_state.insert(group.id.clone(), i);

                    let index = format!("{}", i);
                    Self::execute_any(&group.id, &index);

                    if let Some(command) = &group.command_on_change {
                        Self::execute(command, &index);
                    }
                    // println!("radiogroup state change {:?} -> {:?}", group.id, i);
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

    // TODO these should take any amount of args
    fn execute_any(id: &str, arg: &str) {
        println!("would execute any with args \"{id} {arg}\"");
    }

    fn execute(command: &str, arg: &str) {
        println!("would execute \"{command} {arg}\"");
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
        match orientation {
            ksni::Orientation::Horizontal => {}, // TODO im ignoring it for now
            ksni::Orientation::Vertical => {
                let delta_str = format!("{}", delta);
                Self::execute_any(&self.id(), &delta_str);

                if let Some(command) = &self.config.command_scroll {
                    Self::execute(command, &delta_str);
                }

                // NOTE i do not want negative sign in these arguments
                let delta_str = format!("{}", delta.abs());
                if delta > 0 {
                    if let Some(command) = &self.config.command_scroll_up {
                        Self::execute(command, &delta_str);
                    }
                } else {
                    if let Some(command) = &self.config.command_scroll_down {
                        Self::execute(command, &delta_str);
                    }
                }
            },
        }
        // println!("Scrolled by {delta} {orientation:?}");
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        // println!("activate");
        Self::execute_any(&self.id(), "activate");

        if let Some(command) = &self.config.command_activate {
            // TODO this should also get the value argument
            Self::execute(command, "");
        }
    }

    fn secondary_activate(&mut self, _x: i32, _y: i32) {
        // println!("secondary activate");
        Self::execute_any(&self.id(), "activate2");

        if let Some(command) = &self.config.command_activate_secondary {
            // TODO this should also get the value argument
            Self::execute(command, "");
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
    // TODO prevent starting twice with same config, prob use the id?

    let cli_args = cli::Cli::parse();
    dbg!(&cli_args);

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

    println!("{}", ron::ser::to_string_pretty(&config, ron::ser::PrettyConfig::default()).unwrap());

    let tray = TrayIcon {
        config,
        ..Default::default()
    };

    let _handle = tray.spawn().await.unwrap();

    std::future::pending().await
}
