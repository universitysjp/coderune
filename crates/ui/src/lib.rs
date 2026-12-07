//! Coderune's Rune design system.
//!
//! Tokens and reusable primitives live here. Screens and application state stay in
//! `apps/desktop`; this crate never imports a Coderune service.

pub mod components;
pub mod icons;
pub mod theme;

pub use components::{
    alert, badge, card, code_well_tall, empty_state, field, mono_line, page_header, pill_tab,
    pill_tabs, section_title, subtle, tiny, WhenExt,
};
