use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use anydoc::Format;
use anydoc::model::Document;

/// A conversion that [`Anydoc::fake`](crate::Anydoc::fake) recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversion {
    pub(crate) format: Option<Format>,
    pub(crate) ocr: bool,
    pub(crate) output: Output,
    pub(crate) source: ConversionSource,
}

impl Conversion {
    /// The format passed to [`format`](crate::PendingConversion::format), if any. The fake
    /// detects nothing.
    pub fn format(&self) -> Option<Format> {
        self.format
    }

    /// Whether the conversion was started with [`ocr`](crate::PendingConversion::ocr).
    pub fn ocr(&self) -> bool {
        self.ocr
    }

    /// What the conversion produced.
    pub fn output(&self) -> Output {
        self.output
    }

    /// What was converted.
    pub fn source(&self) -> &ConversionSource {
        &self.source
    }
}

/// What a recorded [`Conversion`] converted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConversionSource {
    /// Bytes, with their length.
    Bytes(usize),
    /// A file on a storage disk.
    Disk {
        /// The disk's name, such as `s3`.
        disk: String,
        /// The file's path on the disk.
        path: String,
    },
    /// A local file, with the path as given to [`Anydoc::file`](crate::Anydoc::file).
    Path(PathBuf),
    /// An upload, with its [client name](laravel::http::UploadedFile::client_name).
    Upload(String),
}

/// What a recorded [`Conversion`] produced: the result of
/// [`markdown`](crate::PendingConversion::markdown) or
/// [`document`](crate::PendingConversion::document).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    /// anydoc's document model.
    Document,
    /// GitHub-Flavored Markdown.
    Markdown,
}

/// The Markdown that [`Anydoc::fake`](crate::Anydoc::fake) returns, set with
/// [`with_markdown`](crate::Anydoc::with_markdown): a `&str`, a `String`, or a
/// `Fn(&Conversion) -> String` closure.
#[derive(Clone)]
pub struct FakeMarkdown(Arc<dyn Fn(&Conversion) -> String + Send + Sync>);

impl Default for FakeMarkdown {
    /// An empty string.
    fn default() -> Self {
        Self::from("")
    }
}

impl From<&str> for FakeMarkdown {
    /// This Markdown for every conversion.
    fn from(markdown: &str) -> Self {
        Self::from(markdown.to_owned())
    }
}

impl From<String> for FakeMarkdown {
    /// This Markdown for every conversion.
    fn from(markdown: String) -> Self {
        Self(Arc::new(move |_| markdown.clone()))
    }
}

impl<F> From<F> for FakeMarkdown
where
    F: Fn(&Conversion) -> String + Send + Sync + 'static,
{
    /// The Markdown the closure builds from each conversion.
    fn from(markdown: F) -> Self {
        Self(Arc::new(markdown))
    }
}

impl fmt::Debug for FakeMarkdown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FakeMarkdown")
    }
}

/// The document that [`Anydoc::fake`](crate::Anydoc::fake) returns, set with
/// [`with_document`](crate::Anydoc::with_document): a [`Document`] or a
/// `Fn(&Conversion) -> Document` closure.
#[derive(Clone)]
pub struct FakeDocument(Arc<dyn Fn(&Conversion) -> Document + Send + Sync>);

impl From<Document> for FakeDocument {
    /// A clone of this document for every conversion.
    fn from(document: Document) -> Self {
        Self(Arc::new(move |_| document.clone()))
    }
}

impl<F> From<F> for FakeDocument
where
    F: Fn(&Conversion) -> Document + Send + Sync + 'static,
{
    /// The document the closure builds from each conversion.
    fn from(document: F) -> Self {
        Self(Arc::new(document))
    }
}

impl fmt::Debug for FakeDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FakeDocument")
    }
}

/// The state of [`Anydoc::fake`](crate::Anydoc::fake): its records and responses.
#[derive(Debug, Default)]
pub(crate) struct Fake {
    conversions: Mutex<Vec<Conversion>>,
    pub(crate) document: Option<FakeDocument>,
    pub(crate) markdown: FakeMarkdown,
}

impl Fake {
    pub(crate) fn converted(&self) -> Vec<Conversion> {
        self.conversions().clone()
    }

    /// Records the conversion and returns its document.
    #[track_caller]
    pub(crate) fn document(&self, conversion: Conversion) -> Document {
        self.conversions().push(conversion.clone());
        let Some(document) = &self.document else {
            panic!("Anydoc::fake() has no document to return; set one with `with_document`");
        };

        (document.0)(&conversion)
    }

    /// Records the conversion and returns its Markdown.
    pub(crate) fn markdown(&self, conversion: Conversion) -> String {
        self.conversions().push(conversion.clone());

        (self.markdown.0)(&conversion)
    }

    fn conversions(&self) -> MutexGuard<'_, Vec<Conversion>> {
        self.conversions.lock().unwrap()
    }
}
