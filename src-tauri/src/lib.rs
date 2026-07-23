mod app;
pub mod core;
pub mod modules;

slint::include_modules!();

pub use app::run;
