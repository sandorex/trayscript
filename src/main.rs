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
    config: config::Config,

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
            config::MenuItem::Standard(x) => ksni::MenuItem::Standard(StandardItem {
                label: x.label,
                enabled: x.enabled,
                visible: x.visible,
                icon_name: x.icon_name.unwrap_or_default(),
                activate: Box::new(move |_| {
                    println!("activate id {:?}", x.id);
                    println!("command should be ran {:?}", x.command.as_ref());
                }),

                ..Default::default()
            }),
            config::MenuItem::Check(x) => ksni::MenuItem::Checkmark(CheckmarkItem {
                label: x.label,
                enabled: x.enabled,
                visible: x.visible,
                icon_name: x.icon_name.unwrap_or_default(),
                checked: self.checkbox_state.contains(&x.id),
                activate: Box::new(move |s| {
                    println!("activate id {:?}", x.id);
                    println!("command should be ran {:?}", x.command.as_ref());

                    if s.checkbox_state.contains(&x.id) {
                        s.checkbox_state.remove(&x.id);
                        println!("command when on {:?}", x.command_on.as_ref());
                    } else {
                        s.checkbox_state.insert(x.id.clone());
                        println!("command when off {:?}", x.command_off.as_ref());
                    }
                }),
                ..Default::default()
            }),
            config::MenuItem::RadioGroup(x) => ksni::MenuItem::RadioGroup(RadioGroup {
                selected: 1,
                select: Box::new(move |s, i| {
                    s.radiogroup_state.insert(x.id.clone(), i);
                    println!("radiogroup state change {:?} -> {:?}", x.id, i);
                }),
                ..Default::default()
            }),
            _ => todo!(),
        }
    }
}

// TODO how do i make it dynamic whether i want the menu to open on left click?
// i dont even see a function to call the menu myself??
impl ksni::Tray for TrayIcon {
    fn id(&self) -> String {
        self.config.id.clone()
    }

    fn icon_name(&self) -> String {
        self.config.icon_name.clone().unwrap_or_else(|| "help-about".to_string()) // TODO what to do when missing?
    }

    fn title(&self) -> String {
        self.config.title.clone()
    }

    fn scroll(&mut self, delta: i32, orientation: ksni::Orientation) {
        println!("Scrolled by {delta} {orientation:?}");
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        println!("activate");
    }

    fn secondary_activate(&mut self, _x: i32, _y: i32) {
        println!("secondary activate");
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;

        // TODO i think these can be computed only once and cached
        let mut items: Vec<ksni::MenuItem<Self>> = Vec::new();

        for item in &self.config.items {
            items.push(self.convert(item.clone()));
        }

        if self.config.impl_exit {
            items.push(MenuItem::Standard(StandardItem {
                label: "Exit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }));
        }

        items
    }
}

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
            config::MenuItem::Check(Default::default()),
            config::MenuItem::Separator,
        ],
        ..Default::default()
    };

    println!("{}", ron::ser::to_string_pretty(&config, ron::ser::PrettyConfig::default()).unwrap());

    let tray = TrayIcon {
        config,
        ..Default::default()
    };

    let handle = tray.spawn().await.unwrap();

    // let mut ticker = tokio::time::interval(Duration::from_secs(5));
    // loop {
    //     ticker.tick().await;
    //     handle
    //         .update(|tray: &mut MyTray| {
    //             // tray.counter += 1;
    //         })
    //         .await;
    // }

    // tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    //
    // handle.update(|tray: &mut MyTray| {
    //     tray.checked = true
    // }).await;

    std::future::pending().await
}
