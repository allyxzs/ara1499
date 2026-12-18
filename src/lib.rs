//! ARA 1499 Central Space Hub: catalog, search and entry point for the
//! 99 agents of family 14xx (Space, Sky & Frontiers). Local-first,
//! standard library only, trilingual EN/PT/ES interface.

pub mod catalogo;
pub mod web;
pub mod servidor;

pub const PORT: u16 = 14990;
pub const VERSION: &str = "1.0.0";
