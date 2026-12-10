//! Contains code for internal documentation

use code_docs::{DocumentedStruct};
use crate::config::{Config, MenuItemCheck, MenuItemRadioGroup, MenuItemStandard, MenuItemSubMenu, RadioItem};

fn filter_types(input: &str) -> String {
    input
        .strip_circumfix("Option<", ">")
        .unwrap_or(input)
        .replace("PathBuf", "String")
        .replace("Vec", "List")
}

// NOTE this function contains description for properties that repeat across multiple structs
fn common_docs(name: &str) -> Option<Vec<&'static str>> {
    match name {
        "label" => Some(vec![" Text shown in context menu"]),
        "id" => Some(vec![" Identifier of the item, used to track the state and in command_any_action"]),
        "visible" => Some(vec![" Is the item visible"]),
        "enabled" => Some(vec![" Is the enabled clickable"]),
        "icon_name" => Some(vec![" Name of the icon on the system (ex. application-exit)"]),
        "icon_path" => Some(vec![" Path to image to use as icon (TODO formats)"]), // TODO
        _ => None,
    }
}

fn print_struct_docs<T: DocumentedStruct>(name: &'static str) {
    for line in T::struct_docs() {
        println!("///{line}");
    }
    println!("struct {name} {{");

    let (optional, required): (Vec<_>, Vec<_>) = T::field_names()
        .into_iter()
        .zip(T::field_types())
        .zip(T::field_docs())
        .map(|((a, b), c)| (a, filter_types(b), c))
        .partition(|(_, _, docs)| docs.iter().any(|x| x.contains("@optional")));

    // TODO there is an extra newline at the end of struct
    let print_fields = |fields: Vec<(&str, String, Vec<_>)>| {
        for (name, ftype, docs) in fields {
            for line in common_docs(name).unwrap_or(docs) {
                if line.ends_with("@optional") {
                    continue;
                }

                println!("  ///{line}");
            }

            println!("  {name}: {ftype}");
            println!();
        }
    };

    print_fields(required);

    if !optional.is_empty() {
        println!("  // OPTIONAL //\n");
        print_fields(optional);
    }

    println!("}}");
}

pub fn print_docs() {
    // NOTE the names have to match enum MenuItem!
    print_struct_docs::<Config>("Config");
    println!();
    println!("/// Horizontal separator, does not have any properties");
    println!("struct Separator;");
    println!();
    print_struct_docs::<MenuItemStandard>("Standard");
    println!();
    print_struct_docs::<MenuItemCheck>("Check");
    println!();
    print_struct_docs::<MenuItemSubMenu>("SubMenu");
    println!();
    print_struct_docs::<MenuItemRadioGroup>("RadioGroup");
    println!();
    print_struct_docs::<RadioItem>("RadioItem");
}
