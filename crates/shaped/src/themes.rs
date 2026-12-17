//! The client's themes as parts: those that ship, each a file of the
//! application project's `themes/`, and what the factory offers everybody
//! of them where a file there says other than what ships, or is a theme
//! that ships none.
//!
//! What ships is the client's (the classic client's `src/themes.ts`, `STARTS`, `LIGHTS` and
//! `THEMES`, and its lists in `themes.css`): this says it again, and the
//! suite holds the two together.

use serde_json::{Map, Value, json};

/// A theme that ships, as the client has it.
pub struct Shipped {
    pub id: &'static str,
    pub name: &'static str,
    pub says: &'static str,
    /// Its eight colours, dark, in the order the client asks them.
    pub colours: [&'static str; 8],
    /// And its light version.
    pub light: [&'static str; 8],
}

/// The eight colours a theme is made of, in the order the client asks them.
pub const COLOURS: [&str; 8] = ["ground", "text", "accent", "ok", "bad", "info", "agent", "card"];

pub const SHIPPED: &[Shipped] = &[
    Shipped {
        id: "grid-iron",
        name: "Grid Iron",
        says: "Greys and blacks, with orange for what is live.",
        colours: ["#0c0c0c", "#e9e9e9", "#dc7b32", "#58c08a", "#f0585c", "#6aaaf0", "#8fa8c4", "#f2c230"],
        light: ["#f1f1f1", "#161616", "#c4540a", "#1f8f5f", "#d0343a", "#1f6fd0", "#4a637d", "#e0a800"],
    },
    Shipped {
        id: "rose-pine",
        name: "Rosé Pine",
        says: "Muted plum, with rose and gold.",
        colours: ["#191724", "#e0def4", "#ebbcba", "#9ccfd8", "#eb6f92", "#c4a7e7", "#31748f", "#f6c177"],
        light: ["#faf4ed", "#575279", "#b4637a", "#286983", "#a8324a", "#56949f", "#907aa9", "#ea9d34"],
    },
    Shipped {
        id: "tokyo-midnight",
        name: "Tokyo Midnight",
        says: "Blue-black, with cool blue and violet.",
        colours: ["#16161e", "#c0caf5", "#7aa2f7", "#9ece6a", "#f7768e", "#7dcfff", "#bb9af7", "#e0af68"],
        light: ["#e1e2e7", "#343b58", "#2e7de9", "#587539", "#d6365f", "#007197", "#7847bd", "#c98f00"],
    },
];

fn named(colours: &[&str; 8]) -> Value {
    Value::Object(
        COLOURS.iter().zip(colours).map(|(name, colour)| (name.to_string(), json!(colour))).collect(),
    )
}

impl Shipped {
    /// What its file says: its name, a sentence, and its colours dark and light.
    pub fn text(&self) -> String {
        let mut text = String::from("{\n");
        text.push_str(&format!("  \"name\": {},\n", json!(self.name)));
        text.push_str(&format!("  \"says\": {},\n", json!(self.says)));
        for (key, colours, last) in [("colours", &self.colours, false), ("light", &self.light, true)] {
            text.push_str(&format!("  \"{key}\": {{\n"));
            for (at, (name, colour)) in COLOURS.iter().zip(colours.iter()).enumerate() {
                let comma = if at + 1 == COLOURS.len() { "" } else { "," };
                text.push_str(&format!("    \"{name}\": \"{colour}\"{comma}\n"));
            }
            text.push_str(if last { "  }\n" } else { "  },\n" });
        }
        text.push_str("}\n");
        text
    }

    /// Its colours as the client is handed a theme's.
    pub fn colours(&self) -> Value {
        named(&self.colours)
    }
}

/// A theme file read: its id, and what the client is handed of a theme
/// offered to everybody; or why it cannot be read, a sentence.
pub fn read(id: &str, text: &str) -> Result<Value, String> {
    let said: Value = serde_json::from_str(text).map_err(|why| format!("it is not JSON: {why}"))?;
    let name = said["name"].as_str().filter(|name| !name.trim().is_empty()).unwrap_or(id).to_string();
    let colours = colours_of(&said["colours"]).map_err(|why| format!("`colours`: {why}"))?;
    let light = match &said["light"] {
        Value::Null => Value::Null,
        light => colours_of(light).map_err(|why| format!("`light`: {why}"))?,
    };
    Ok(json!({
        "id": format!("{}{id}", PREFIX),
        "owner": "system",
        "owner_name": brand::DISPLAY,
        "name": name,
        "colours": colours,
        "light": light,
        "look": said.get("look").cloned().unwrap_or_else(|| json!({})),
        "made": 0,
        "changed": 0,
        "offered": { "by": "system", "name": brand::DISPLAY, "at": 0 },
        "stands_for": SHIPPED.iter().find(|one| one.id == id).map(|one| one.id),
    }))
}

/// What the id of a theme the factory offers from its parts begins with.
pub const PREFIX: &str = "part-";

fn colours_of(said: &Value) -> Result<Value, String> {
    let said = said.as_object().ok_or("eight colours are needed, each `#rrggbb`")?;
    let mut colours = Map::new();
    for name in COLOURS {
        let colour = said.get(name).and_then(Value::as_str).unwrap_or_default();
        let fits = colour.len() == 7
            && colour.starts_with('#')
            && colour[1..].chars().all(|c| c.is_ascii_hexdigit());
        if !fits {
            return Err(format!("`{name}` is to be a colour written `#rrggbb`"));
        }
        colours.insert(name.to_string(), json!(colour.to_ascii_lowercase()));
    }
    Ok(Value::Object(colours))
}
