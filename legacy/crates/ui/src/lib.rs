//! First-party UI layer for the IntuitionLab workspace.
//!
//! This crate renders the application UI and consumes the `intuitionlab-api`
//! contract. It should not directly depend on backend business logic in core.

mod app;
mod components;
mod features;
mod layout;
mod pages;
mod route;
mod server;

pub use app::App;
pub use route::Route;
pub use server::{build_app_router, build_app_router_with_backend, build_app_router_with_state};
