// This file should pass structural discipline checks
// This would be a mod.rs file

pub mod config;
pub mod processor;

pub(crate) mod internal;

mod private;

use crate::shared::Shared;

// In lib.rs, Error and Result types are allowed
pub type Result<T> = std::result::Result<T, Error>;

pub enum Error {
    Io(std::io::Error),
    Parse(String),
}
