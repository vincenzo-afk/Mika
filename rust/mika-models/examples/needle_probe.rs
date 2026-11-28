//! Prompt-format probe for Needle 3: `cargo run --example needle_probe --features cactus -- needle3.cact`.
use cactus_rs::needle::{Needle, Tool, Weights};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: needle_probe <needle3.cact>")?;
    let tools = vec![
        Tool::new(
            "open_app",
            "Launch an installed app by its name",
            json!({"type":"object","properties":{"name":{"type":"string"}},"required":["name"]}),
        ),
        Tool::new(
            "tap_element",
            "Tap a screen element by its visible text",
            json!({"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}),
        ),
        Tool::new(
            "type_text",
            "Type text into the input field",
            json!({"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}),
        ),
        Tool::new(
            "scroll",
            "Scroll the screen",
            json!({"type":"object","properties":{"direction":{"type":"string","enum":["up","down","left","right"]}},"required":["direction"]}),
        ),
        Tool::new(
            "back",
            "Press the Back button",
            json!({"type":"object","properties":{}}),
        ),
        Tool::new(
            "set_toggle",
            "Turn a setting on or off",
            json!({"type":"object","properties":{"setting":{"type":"string","enum":["wifi","bluetooth","flashlight"]},"on":{"type":"boolean"}},"required":["setting","on"]}),
        ),
    ];
    let mut needle = Needle::builder(Weights::from_file(&path)?)
        .system("You operate an Android phone for the user.")
        .tools(tools)
        .build()?;
    for input in [
        "open youtube",
        "go back",
        "turn on the flashlight",
        "tap Wi-Fi",
        "search for cats",
        "open whatsapp and message mom hello",
        "Goal: tap the wifi option\nScreen: Network & internet, Wi-Fi, Bluetooth",
        "Screen shows: Network & internet, Wi-Fi, Bluetooth. Tap the wifi option.",
    ] {
        needle.reset();
        let c = needle.complete(input)?;
        let calls: Vec<String> = c
            .calls()
            .iter()
            .map(|x| format!("{} {}", x.name(), x.arguments_json()))
            .collect();
        let sup: Vec<String> = c
            .suppressed_calls()
            .iter()
            .map(|x| format!("{} {}", x.name(), x.arguments_json()))
            .collect();
        println!(
            "{input:?}\n   calls={calls:?}\n   suppressed={sup:?} ungrounded={:?}",
            c.validation().ungrounded()
        );
    }
    Ok(())
}
