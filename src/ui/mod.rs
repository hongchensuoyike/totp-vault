//! Shared drawing: chrome, cards, buttons, fields, sheets and small icons.
//!
//! Split by role — layout, controls, feedback, gestures and paint — and re-exported here
//! so screens keep their flat `ui::...` imports.

use rune::TextStyle;

pub mod codes;
pub mod icons;
pub mod scan;
pub mod session;
pub mod settings;

mod controls;
mod feedback;
mod gestures;
mod layout;
mod paint;

pub use controls::*;
pub use feedback::*;
pub use gestures::*;
pub use layout::*;
pub use paint::*;

pub const TITLE: TextStyle = TextStyle::new(22.0, 600.0);
pub const HEADING: TextStyle = TextStyle::new(16.0, 600.0);
pub const BODY: TextStyle = TextStyle::new(14.0, 450.0);
pub const LABEL: TextStyle = TextStyle::new(13.0, 550.0);
pub const CAPTION: TextStyle = TextStyle::new(12.0, 450.0);
pub const MICRO: TextStyle = TextStyle::new(10.5, 600.0);
pub const CODE: TextStyle = TextStyle::new(27.0, 620.0).mono();
pub const MONO: TextStyle = TextStyle::new(12.5, 450.0).mono();
