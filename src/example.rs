//! Contains the example tray icon

pub const CONFIG_RAW: &str = r#"(
    id: "io.github.sandorex.trayscript.example",
    title: "Trayscript Example",
    impl_exit: true,
    icon_name: Some("dialog-information"),
    items: [
        Standard((
            label: "First Item",
            command: "notify-send 'hello' 'there'",
        )),
        Separator,
        Check((
            label: "Checkbox",
        )),
        Check((
            label: "Checkbox (on by default)",
            checked: true,
        )),
        Separator,
        RadioGroup((
            index: 1,
            items: [
                (
                    label: "First",
                ),
                (
                    label: "Second",
                ),
                (
                    label: "Third",
                ),
            ],
        )),
        Separator,
        SubMenu((
            label: "Submenu",
            items: [
                Standard((
                    label: "Nested Entry 1",
                )),
                Standard((
                    label: "Nested Entry 2",
                )),
            ],
        )),
    ],
)
"#;

#[cfg(test)]
mod tests {
    use crate::example::CONFIG_RAW;

    #[test]
    fn test_example_config() {
        crate::config::Config::from_string(CONFIG_RAW).unwrap();
    }
}
