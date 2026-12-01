//! What travels on a wire.

use serde::{Deserialize, Serialize};

/// The type of a port. Wires only join ports whose types fit
/// ([`Type::fits`]). Gabe Engine's words are read too: `flow` is
/// [`Type::Event`], `flag` is [`Type::Bool`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    /// A pulse: "then do this". The white wire.
    Event,
    Number,
    /// True or false.
    Bool,
    Text,
    /// Three numbers (x, y, z), a Luau table `{ x = , y = , z = }`.
    Vector,
    /// Red, green, blue from 0 to 1, a Luau table `{ r = , g = , b = }`.
    Colour,
    /// A thing on the stage, held by its id (`"#15"`), so renaming it
    /// never breaks a patch.
    Thing,
    /// Anything but an event.
    Any,
    /// Several values in order, a Luau table `{ "apple", "pear", 3 }`;
    /// typed as "apple, pear, 3".
    List,
}

pub const ALL: [Type; 9] = [Type::Event, Type::Number, Type::Bool, Type::Text, Type::Vector, Type::Colour, Type::Thing, Type::Any, Type::List];

impl Type {
    pub fn word(self) -> &'static str {
        match self {
            Type::Event => "event",
            Type::Number => "number",
            Type::Bool => "bool",
            Type::Text => "text",
            Type::Vector => "vector",
            Type::Colour => "colour",
            Type::Thing => "thing",
            Type::Any => "any",
            Type::List => "list",
        }
    }

    pub fn from_word(w: &str) -> Option<Type> {
        Some(match w.trim().to_lowercase().as_str() {
            "event" | "flow" | "pulse" => Type::Event,
            "number" => Type::Number,
            "bool" | "boolean" | "flag" => Type::Bool,
            "text" | "string" => Type::Text,
            "vector" => Type::Vector,
            "colour" | "color" => Type::Colour,
            "thing" => Type::Thing,
            "any" => Type::Any,
            "list" | "array" => Type::List,
            _ => return None,
        })
    }

    /// The Luau type written on a box's `local` line.
    pub fn luau(self) -> &'static str {
        match self {
            Type::Number => "number",
            Type::Bool => "boolean",
            Type::Text | Type::Thing => "string",
            _ => "any",
        }
    }

    /// The colour of its wires and dots (red, green, blue).
    pub fn colour(self) -> [u8; 3] {
        match self {
            Type::Event => [235, 235, 240],
            Type::Number => [110, 190, 255],
            Type::Bool => [235, 90, 90],
            Type::Text => [240, 120, 200],
            Type::Vector => [130, 220, 140],
            Type::Colour => [250, 220, 90],
            Type::Thing => [250, 175, 70],
            Type::Any => [180, 180, 190],
            Type::List => [190, 140, 250],
        }
    }

    /// Whether a wire may go from an output of type `self` into an input of
    /// type `to`. A number or true/false into text is turned into text
    /// (`tostring`) on the way.
    pub fn fits(self, to: Type) -> bool {
        if self == to {
            return true;
        }
        match (self, to) {
            (Type::Event, _) | (_, Type::Event) => false,
            (_, Type::Any) | (Type::Any, _) => true,
            (Type::Number | Type::Bool, Type::Text) => true,
            _ => false,
        }
    }
}
