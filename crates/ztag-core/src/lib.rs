pub mod cover;
pub mod formats;
pub mod infotip;
pub mod rename;
pub mod tags;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ZTagError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Audio metadata error: {0}")]
    Lofty(#[from] lofty::error::LoftyError),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("PNG optimization error: {0}")]
    OxiPng(String),
    #[error("Base64 error: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, ZTagError>;
