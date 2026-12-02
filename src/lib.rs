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
//! The wrapped crate is re-exported as [`anydoc`], so [`anydoc::ConvertError`],
//! [`anydoc::Format`], and [`anydoc::model`] need no second dependency.

pub use anydoc;

pub use crate::config::AnydocConfig;
pub use crate::error::Error;
pub use crate::fake::{Conversion, ConversionSource, FakeDocument, FakeMarkdown, Output};
pub use crate::ocr::OcrError;
pub use crate::provider::AnydocServiceProvider;
pub use crate::service::{Anydoc, AnydocDisk, FileSource, PendingConversion, PendingOcr};

mod config;
mod error;
mod fake;
mod ocr;
mod provider;
mod service;

#[cfg(doctest)]
#[doc = include_str!("../docs/configuration.md")]
struct ConfigurationDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/basic-usage/converting-documents.md")]
struct ConvertingDocumentsDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/basic-usage/formats-and-output.md")]
struct FormatsAndOutputDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/basic-usage/handling-errors.md")]
struct HandlingErrorsDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/installation.md")]
struct InstallationDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/introduction.md")]
struct IntroductionDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/advanced-usage/ocr.md")]
struct OcrDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/basic-usage/storage-disks.md")]
struct StorageDisksDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/basic-usage/testing.md")]
struct TestingDoctests;
