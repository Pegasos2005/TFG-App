//! Domain layer: entities, business rules and ports (traits).
//!
//! No I/O here: this crate knows nothing about HTTP, databases or files.
//! Its `Cargo.toml` has no framework dependencies, so the compiler enforces that.
