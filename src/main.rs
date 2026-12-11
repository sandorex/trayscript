mod cli;
mod config;
mod docs;
mod example;

use std::{collections::{HashMap, HashSet}, io::Cursor, sync::{Mutex, OnceLock}};
use clap::Parser;
use ksni::TrayMethods;
use image::GenericImageView;

// TODO add option to hardcode icons in base64(?) format in the config, so they are in the config file

#[derive(Debug, Default)]
struct TrayIcon {
    pub config: config::Config,

    /// Contains state of CheckBox items
    checkbox_state: HashSet<String>,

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

    pub fn convert(&self, item: config::MenuItem) -> ksni::MenuItem<Self> {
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
                icon_data: check.icon_path.as_ref().and_then(|x| self.get_image_data(x)).unwrap_or(vec![]),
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

    // TODO is there any way to detect if child failed with spawn?
    fn execute(command: &str, args: Vec<&str>) {
        // TODO the quoting may bite me in the arse
        let command = format!("{command} {}", args.join(" "));

        // TODO use $SHELL instead?
        let cmd = std::process::Command::new("bash")
            .arg("-c")
            .arg(&command)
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
        if let Some(icon_path) = &self.config.icon_path && let Some(image) = self.get_image_ksni(icon_path) {
            vec![image]
        } else {
            vec![]
        }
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
        config::Config::from_file(&cli_args.config.unwrap()).unwrap()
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
