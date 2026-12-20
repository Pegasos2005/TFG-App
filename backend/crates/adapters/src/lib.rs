//! Adapters: implementations of the ports for real technologies.
//!
//! One module per technology (HTTP with Axum, PostgreSQL with SQLx, file storage,
//! push notifications, PDF). Nothing outside this crate depends on those libraries.

pub mod http;
pub mod postgres;
