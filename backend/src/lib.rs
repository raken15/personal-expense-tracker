pub mod account;
pub mod api;
pub mod auth;
pub mod config;
pub mod domain;
pub mod problem;
pub mod rate_limit;

pub use sqlx::migrate::Migrator;

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
