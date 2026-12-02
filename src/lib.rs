//! Convert documents to GitHub-Flavored Markdown, or to anydoc's document model, from Laravel
//! Rust.
//!
//! Register [`AnydocServiceProvider`], then receive [`Anydoc`] with `Inject<Anydoc>`:
//!
//! ```no_run
//! use laravel::prelude::*;
//! use laravel_anydoc::Anydoc;
//!
//! async fn show(anydoc: Inject<Anydoc>) -> laravel::Result<String> {
//!     anydoc.file("storage/app/report.docx").markdown().await
//! }
//! ```
//!
//! The wrapped crate is re-exported as [`anydoc`], so [`anydoc::Format`],
//! [`anydoc::ConvertError`], and [`anydoc::model`] need no second dependency.

pub use anydoc;

pub use crate::config::AnydocConfig;
pub use crate::error::Error;
pub use crate::provider::AnydocServiceProvider;
pub use crate::service::{Anydoc, FileSource, PendingConversion};

mod config;
mod error;
mod provider;
mod service;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/configuration.md")]
struct ConfigurationDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/converting.md")]
struct ConvertingDoctests;
