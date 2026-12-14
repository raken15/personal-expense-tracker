pub mod auth;
pub mod config;
pub mod domain;

pub use sqlx::migrate::Migrator;

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
