//! GabeLogic patches.
//!
//! A **patch** is boxes joined by wires, like a Quartz Composer patch. Each
//! box is a small piece of Luau with holes in it (a [`boxes::BoxDef`], read
//! from a `.luau` box file anyone can edit); wires fill the holes. A patch
//! becomes ordinary, readable Luau ([`luau_out`]) and Luau text reads back
//! into a patch ([`luau_in`]), so the boxes and the code are two views of
//! the same thing.
//!
//! - [`types`]: what travels on a wire (event, number, bool, text, vector,
//!   colour, thing, any).
//! - [`boxes`]: box definitions and the box library.
//! - [`patch`]: the boxes and wires of one patch.
//! - [`luau_out`] / [`luau_in`]: patch → Luau → patch.
//! - [`stage`]: the things a patch acts on (a small scene).
//! - [`engine`]: import from Gabe Engine (its graphs, cards and `.gabe` scenes).
//! - [`project`]: a folder holding a stage and its patches, saved as files.

pub mod boxes;
pub mod engine;
pub mod lex;
pub mod luau_in;
pub mod luau_out;
pub mod patch;
pub mod project;
pub mod stage;
pub mod types;

pub use boxes::{BoxDef, Library, PortDef, Role};
pub use patch::{EdgePort, Group, Node, Patch, Wire};
pub use stage::{Stage, Thing};
pub use types::Type;
