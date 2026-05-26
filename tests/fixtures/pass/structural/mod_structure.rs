// This file should pass structural discipline checks
// This would be a mod.rs file

pub mod config;
pub mod processor;

pub(crate) mod internal;

mod private;

use crate::shared::Shared;
