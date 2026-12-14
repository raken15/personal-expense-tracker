pub mod account;
pub mod api;
pub mod auth;
pub mod category;
pub mod config;
pub mod domain;
pub mod problem;
pub mod rate_limit;
pub mod summary;
pub mod transaction;

pub use sqlx::migrate::Migrator;

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
