mod cli;
mod config;
mod docs;
mod example;

use std::{collections::{HashMap}, io::Cursor, path::Path, sync::{Mutex, OnceLock}};
use clap::Parser;
use ksni::TrayMethods;
use image::GenericImageView;

// TODO dynamic variables in text with commands that update them? use about_to_show() method

/// This is the ID provided to `command_any_action` when tray even occurs
const ROOT_ACTION_ID: &str = "@";

#[derive(Debug, Default)]
struct TrayIcon {
    pub config: config::Config,

    /// Contains state of CheckBox items
    checkbox_state: HashMap<String, bool>,

    /// Contains state of RadioGroup items
    radiogroup_state: HashMap<String, usize>,
}

// NOTE both `get_image_ksni` and `get_image_data` are inefficient but `ksni` crate requires
// owned data so it has to be cloned every single time, unless whole tray indicator support is
// rewritten from scratch i cannot get around it
impl TrayIcon {
    fn get_image(&self, path: &str) -> Option<image::DynamicImage> {
        let buf = match std::fs::read(&path) {
            Ok(x) => x,
            Err(err) => {
                log::error!("could not read image {path:?}: {err}");
                return None;
            }
        };

        let img = match image::load_from_memory(&buf) {
            Ok(x) => x,
            Err(err) => {
                log::error!("could not load image {path:?}: {err}");
                return None;
            }
        };

        Some(img)
    }

    fn get_image_ksni(&self, path: &str) -> Option<ksni::Icon> {
        static CACHE: OnceLock<Mutex<HashMap<String, ksni::Icon>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));

        // return cached image
        if let Some(img) = cache.lock().unwrap().get(path) {
            return Some(img.clone());
        }

        log::debug!("Loading image {path:?} (ksni)");

        let img = self.get_image(path)?;

        let (w, h) = img.dimensions();
        let mut data = img.into_rgba8().into_vec();

        assert_eq!(data.len() % 4, 0);

        for pixel in data.chunks_exact_mut(4) {
            pixel.rotate_right(1); // rgba to argb
        }

        let icon = ksni::Icon {
            width: w as i32,
            height: h as i32,
            data,
        };

        cache.lock().unwrap().insert(path.to_string(), icon);

        Some(cache.lock().unwrap().get(path).unwrap().clone())
    }

    fn get_image_data(&self, path: &str) -> Option<Vec<u8>> {
        static CACHE: OnceLock<Mutex<HashMap<String, Vec<u8>>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));

        // return cached image
        if let Some(img) = cache.lock().unwrap().get(path) {
            return Some(img.clone());
        }

        log::debug!("Loading image {path:?}");

        let img = self.get_image(path)?;

        let mut icon: Vec<u8> = Vec::with_capacity(320);
        img.write_to(&mut Cursor::new(&mut icon), image::ImageFormat::Png)
            .expect("could not convert image to PNG");

        cache.lock().unwrap().insert(path.to_string(), icon);

        Some(cache.lock().unwrap().get(path).unwrap().clone())
    }

    fn convert(&self, item: config::MenuItem) -> ksni::MenuItem<Self> {
        use ksni::menu::*;

        match item {
            config::MenuItem::Separator => ksni::MenuItem::<Self>::Separator,
            config::MenuItem::Standard(standard) => ksni::MenuItem::Standard(StandardItem {
                label: standard.label,
                enabled: standard.enabled,
                visible: standard.visible,
                icon_name: standard.icon_name.unwrap_or_default(),
                icon_data: standard.icon_path.as_ref().and_then(|x| self.get_image_data(x)).unwrap_or(vec![]),
                activate: Box::new(move |s| {
                    log::debug!("Item {:?} activated", standard.id);

                    if let Some(command) = &s.config.command_any_action {
                        s.execute(vec![command, &standard.id, "item"]);
                    }

                    if let Some(command) = &standard.command {
                        s.execute(vec![command]);
                    }
                }),

                ..Default::default()
            }),
            config::MenuItem::Check(check) => ksni::MenuItem::Checkmark(CheckmarkItem {
                label: check.label,
                enabled: check.enabled,
                visible: check.visible,
                icon_name: check.icon_name.unwrap_or_default(),
                icon_data: check.icon_path.as_ref().and_then(|x| self.get_image_data(x)).unwrap_or(vec![]),
                checked: *self.checkbox_state.get(&check.id).unwrap_or(&check.checked),
                activate: Box::new(move |s| {
                    let value = *s.checkbox_state.get(&check.id).unwrap_or(&check.checked);
                    log::debug!("CheckBox {:?} activated, value: {} -> {}", check.id, value, !value);

                    let value_str = format!("{}", !value);
                    if let Some(command) = &s.config.command_any_action {
                        s.execute(vec![command, &check.id, "check", &value_str]);
                    }

                    if let Some(command) = &check.command {
                        s.execute(vec![command, &value_str]);
                    }

                    if value {
                        s.checkbox_state.insert(check.id.clone(), false);

                        if let Some(command) = &check.command_off {
                            s.execute(vec![command]);
                        }
                    } else {
                        s.checkbox_state.insert(check.id.clone(), true);

                        if let Some(command) = &check.command_on {
                            s.execute(vec![command]);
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

                    // do not trigger when same index is pressed twice
                    if i == old {
                        return;
                    }

                    log::debug!("RadioGroup {:?} activated, index: {old} -> {i}", group.id);

                    let index = format!("{}", i);
                    if let Some(command) = &s.config.command_any_action {
                        s.execute(vec![command, &group.id, "radio", &index]);
                    }

                    if let Some(command) = &group.command_on_change {
                        s.execute(vec![command, &index]);
                    }
                }),
                options: group.items.into_iter().map(|item| ksni::menu::RadioItem {
                    label: item.label,
                    enabled: item.enabled,
                    visible: item.visible,
                    icon_name: item.icon_name.unwrap_or_default(),
                    icon_data: item.icon_path.as_ref().and_then(|x| self.get_image_data(x)).unwrap_or(vec![]),
                    ..Default::default()
                }).collect(),
                ..Default::default()
            }),
            config::MenuItem::SubMenu(menu) => ksni::MenuItem::SubMenu(SubMenu {
                label: menu.label,
                enabled: menu.enabled,
                visible: menu.visible,
                icon_name: menu.icon_name.unwrap_or_default(),
                icon_data: menu.icon_path.as_ref().and_then(|x| self.get_image_data(x)).unwrap_or(vec![]),

                // just convert the items
                submenu: menu.items.clone().into_iter().map(|x| self.convert(x)).collect(),
                ..Default::default()
            }),
        }
    }

    // TODO write a test for the commant quoting with nested quotes etc
    // TODO is there any way to detect if child failed with spawn?
    fn execute(&self, command: Vec<&str>) {
        // let command = command.join(" ");

        // NOTE i feel like bash is a sane default as it's pretty much available everywhere?
        let shell = self.config.shell.clone().unwrap_or(vec![
            "bash".to_string(), "-c".to_string()
        ]);

        let shell_cmd = &shell[0];
        let shell_args = &shell[1..];

        // NOTE this allows optionally using bash script args `bash -c 'echo $1' $0 $1 $2 ...`
        let cmd = std::process::Command::new(shell_cmd)
            .args(shell_args)
            .arg(&command[0])
            // TODO is this a good idea?
            // set a value for $0 otherwise things get kinda weird
            .arg(std::env::current_exe().expect("couldnt find executable path"))
            .args(&command[1..])
            .env("TRAYSCRIPT", env!("CARGO_PKG_VERSION")) // for detecting trayscript
            .spawn(); // NOTE if status is used then whole thread is blocked

        match cmd {
            Ok(x) => log::info!("Command {command:?} started (pid={})", x.id()),
            Err(err) => log::error!("Could not execute shell command: {err}"),
        }
    }
}

impl ksni::Tray for TrayIcon {
    fn id(&self) -> String {
        self.config.id.clone()
    }

    fn icon_name(&self) -> String {
        self.config.icon_name.clone().unwrap_or_default()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.config.icon_path
            .clone()
            .and_then(|x| self.get_image_ksni(&x))
            .map(|x| vec![x])
            .unwrap_or(vec![])
    }

    fn title(&self) -> String {
        self.config.title.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        // TODO idk how this works across multiple desktops, on KDE its basically hover tooltip
        ksni::ToolTip {
            title: self.config.title.clone(),
            description: self.config.description.clone().unwrap_or_default(),
            ..Default::default()
        }
    }

    fn scroll(&mut self, delta: i32, orientation: ksni::Orientation) {
        log::debug!("Scroll {delta} {orientation:?}");

        match orientation {
            ksni::Orientation::Horizontal => {}, // TODO im ignoring it for now
            ksni::Orientation::Vertical => {
                let delta_str = format!("{}", delta);
                if let Some(command) = &self.config.command_any_action {
                    self.execute(vec![command, ROOT_ACTION_ID, "vscroll", &delta_str]);
                }

                if let Some(command) = &self.config.command_scroll {
                    self.execute(vec![command, &delta_str]);
                }

                // NOTE i do not want negative sign in these arguments
                let delta_str = format!("{}", delta.abs());
                if delta > 0 {
                    if let Some(command) = &self.config.command_scroll_up {
                        self.execute(vec![command, &delta_str]);
                    }
                } else {
                    if let Some(command) = &self.config.command_scroll_down {
                        self.execute(vec![command, &delta_str]);
                    }
                }
            },
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        log::debug!("Activate");

        if let Some(command) = &self.config.command_any_action {
            self.execute(vec![command, ROOT_ACTION_ID, "activate"]);
        }

        if let Some(command) = &self.config.command_activate {
            self.execute(vec![command, ]);
        }
    }

    fn secondary_activate(&mut self, _x: i32, _y: i32) {
        log::debug!("Activate2");

        if let Some(command) = &self.config.command_any_action {
            self.execute(vec![command, ROOT_ACTION_ID, "activate2"]);
        }

        if let Some(command) = &self.config.command_activate_secondary {
            self.execute(vec![command, ]);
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
            items.push(MenuItem::Separator);
            items.push(MenuItem::Standard(StandardItem {
                label: "Exit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| {
                    log::info!("Quitting..");
                    std::process::exit(0); // TODO does this quit properly?
                }),
                ..Default::default()
            }));
        }

        items
    }
}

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

    if cli_args.docs {
        docs::print_docs();
        return;
    }

    // TODO Error checking and proper error messages
    // use example config if requested
    let config = if cli_args.example {
        // show the config to the user
        println!("{0}\n{1}{0}", "---- EXAMPLE CONFIG ----", example::CONFIG_RAW);

        config::Config::from_string(example::CONFIG_RAW).unwrap()
    } else {
        let config_path = cli_args.config.as_ref().unwrap();

        let config = match config::Config::from_file(config_path) {
            Ok(x) => x,
            Err(err) => {
                log::error!("Error reading config {config_path:?}: {err}");
                std::process::exit(1);
            },
        };

        // ensure CWD is where the config is, if it fails then its probably current directory?
        if let Some(config_dir) = Path::new(config_path).parent() {
            std::env::set_current_dir(config_dir)
                .expect(&format!("could not switch CWD to {config_dir:?}"));
        }

        config
    };

    if config.id.trim().is_empty() {
        log::error!("Config id is empty");
        return;
    }

    log::info!("Initialization");
    log::info!("id={:?}", config.id);
    log::info!("title={:?}", config.title);

    let tray = TrayIcon {
        config,
        ..Default::default()
    };

    // TODO error handling
    let _handle = tray.spawn().await.unwrap();

    std::future::pending().await
}
