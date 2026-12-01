//! Gamepads, read with gilrs (MIT/Apache), as Gabe Engine reads them
//! (its src/gamepad.rs, kept the same): the first one connected gives
//! its buttons as key names (`PadA`, `PadStart`, `PadUp`...) and its sticks
//! and triggers as numbers, for the game's logic (`gabe.key`, `gabe.pad`).
//! No gamepad, or none can be opened: nothing is held and every axis is 0.

use gilrs::{Axis, Button, Gilrs};

pub struct Pads {
    gilrs: Option<Gilrs>,
}

/// What a gamepad is doing this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadState {
    /// The buttons held, by the names the logic uses.
    pub held: Vec<&'static str>,
    /// left x, left y, right x, right y (-1..1, right and up positive),
    /// left trigger, right trigger (0..1): `gabe_patch_run::PAD_AXES`.
    pub axes: [f32; 6],
    /// The gamepad's name, if one is connected.
    pub name: Option<String>,
}

const BUTTONS: [(Button, &str); 16] = [
    (Button::South, "PadA"),
    (Button::East, "PadB"),
    (Button::West, "PadX"),
    (Button::North, "PadY"),
    (Button::LeftTrigger, "PadLB"),
    (Button::RightTrigger, "PadRB"),
    (Button::LeftTrigger2, "PadLT"),
    (Button::RightTrigger2, "PadRT"),
    (Button::Start, "PadStart"),
    (Button::Select, "PadSelect"),
    (Button::DPadUp, "PadUp"),
    (Button::DPadDown, "PadDown"),
    (Button::DPadLeft, "PadLeft"),
    (Button::DPadRight, "PadRight"),
    (Button::LeftThumb, "PadStick"),
    (Button::RightThumb, "PadStick"),
];

/// Sticks rest a little off the middle: under this they count as 0.
const DEAD: f32 = 0.12;

impl Pads {
    pub fn new() -> Pads {
        Pads { gilrs: Gilrs::new().ok() }
    }

    /// Read every gamepad event since last time; the first connected pad.
    pub fn poll(&mut self) -> PadState {
        let Some(g) = self.gilrs.as_mut() else { return PadState::default() };
        while g.next_event().is_some() {}
        let Some((_, pad)) = g.gamepads().find(|(_, p)| p.is_connected()) else { return PadState::default() };
        let mut held: Vec<&'static str> = BUTTONS.iter().filter(|(b, _)| pad.is_pressed(*b)).map(|(_, n)| *n).collect();
        held.dedup();
        let dead = |v: f32| if v.abs() < DEAD { 0.0 } else { v.clamp(-1.0, 1.0) };
        let trigger = |b: Button| pad.button_data(b).map(|d| d.value()).unwrap_or(0.0).clamp(0.0, 1.0);
        PadState {
            held,
            axes: [
                dead(pad.value(Axis::LeftStickX)),
                dead(pad.value(Axis::LeftStickY)),
                dead(pad.value(Axis::RightStickX)),
                dead(pad.value(Axis::RightStickY)),
                trigger(Button::LeftTrigger2),
                trigger(Button::RightTrigger2),
            ],
            name: Some(pad.name().to_string()),
        }
    }
}
