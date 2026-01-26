#![allow(unused)]
use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub enum Sherror {
    #[error("Usage: sherlock <target.com> ")]
    CliUsage,
    #[error("Reqwest: {0}")]
    Reqwest(String),
}

impl std::convert::From<reqwest::Error> for Sherror {
    fn from(error: reqwest::Error) -> Self {
        Sherror::Reqwest(error.to_string())
    }
}
