//! What every hook needs, each piece matching the JavaScript it replaces (taken over from the harness kit's
//! `kit-core`; its DESIGN.md lists the JavaScript behaviours each module keeps).

pub mod context;
pub mod guard;
pub mod input;
pub mod js;
pub mod log;
pub mod outcome;
pub mod paths;
pub mod tokens;
pub mod transcript;
