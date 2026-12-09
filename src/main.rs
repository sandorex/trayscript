mod cli;
mod config;

use clap::Parser;
use ksni::TrayMethods;
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Deserialize)]
pub enum Action {
    // ShellCommand(String),
    // VarMath {
    //     lhs: String,
    //     rhs: String,
    //     op: String,
    // }
    // SetVar(String, Any),
    //
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub on_activate: Option<Action>,
    pub on_scroll: Option<Action>,
}

#[derive(Debug)]
struct MyTray {
    selected_option: usize,
    checked: bool,
}

impl ksni::Tray for MyTray {
    fn id(&self) -> String {
        env!("CARGO_PKG_NAME").into()
    }

    fn icon_name(&self) -> String {
        "help-about".into()
    }

    fn title(&self) -> String {
        if self.checked { "CHECKED!" } else { "MyTray" }.into()
    }

    fn scroll(&mut self, delta: i32, _orientation: ksni::Orientation) {
        println!("Scrolled by {delta}");
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            SubMenu {
                label: "a".into(),
                submenu: vec![
                    SubMenu {
                        label: "a1".into(),
                        submenu: vec![
                            StandardItem {
                                label: "a1.1".into(),
                                ..Default::default()
                            }
                            .into(),
                            StandardItem {
                                label: "a1.2".into(),
                                ..Default::default()
                            }
                            .into(),
                        ],
                        ..Default::default()
                    }
                    .into(),
                    StandardItem {
                        label: "a2".into(),
                        ..Default::default()
                    }
                    .into(),
                ],
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            RadioGroup {
                selected: self.selected_option,
                select: Box::new(|this: &mut Self, current| {
                    this.selected_option = current;
                }),
                options: vec![
                    RadioItem {
                        label: "Option 0".into(),
                        ..Default::default()
                    },
                    RadioItem {
                        label: "Option 1".into(),
                        ..Default::default()
                    },
                    RadioItem {
                        label: "Option 2".into(),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: "Checkable".into(),
                checked: self.checked,
                activate: Box::new(|this: &mut Self| {
                    this.checked = !this.checked;
                    println!("hello!");
                }),
                disposition: Disposition::Alert,
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Exit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let cli_args = cli::Cli::parse();
    dbg!(&cli_args);

    println!("{}", ron::ser::to_string_pretty(&config::MenuItem::SubMenu(
        config::MenuItemSubMenu {
            items: vec![
                config::MenuItem::Standard(Default::default()),
                config::MenuItem::Check(Default::default()),
            ],
            ..Default::default()
        }),
    ron::ser::PrettyConfig::default()).unwrap());

    return;

    let tray = MyTray {
        selected_option: 0,
        checked: false,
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

    tokio::time::sleep(std::time::Duration::from_secs(5)).await;

    handle.update(|tray: &mut MyTray| {
        tray.checked = true
    }).await;

    std::future::pending().await
}
