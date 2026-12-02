use std::borrow::Cow;
use std::path::{Path, PathBuf};

use anydoc::model::Document;
use anydoc::{ConvertError, Format};
use laravel::task;

use crate::Error;

/// Converts documents to GitHub-Flavored Markdown or to anydoc's document model.
///
/// [`AnydocServiceProvider`](crate::AnydocServiceProvider) registers `Anydoc` as a singleton, so
/// handlers, commands, and jobs receive it with `Inject<Anydoc>`:
///
/// ```no_run
/// use laravel::prelude::*;
/// use laravel_anydoc::Anydoc;
///
/// async fn show(anydoc: Inject<Anydoc>) -> laravel::Result<String> {
///     anydoc.file("storage/app/report.docx").markdown().await
/// }
/// ```
///
/// Conversion runs on the blocking thread pool, so it doesn't block the async runtime. Because it
/// shares the application's context, call it while the application handles a request, runs a
/// command, or processes a job.
#[derive(Debug)]
pub struct Anydoc {
    base_path: PathBuf,
}

impl Anydoc {
    pub(crate) fn new(base_path: PathBuf) -> Self {
        Self { base_path }
    }

    /// Start converting a file on the local disk.
    ///
    /// A relative path, such as `storage/app/report.docx`, resolves against the application's
    /// [base path](laravel::config::app::App::base_path). An absolute path is used as it is.
    pub fn file<'a>(&'a self, file: impl Into<FileSource<'a>>) -> PendingConversion<'a> {
        PendingConversion {
            anydoc: self,
            format: None,
            source: file.into(),
        }
    }
}

/// A file that [`Anydoc::file`] converts: a path given as a `&str`, `String`, `&Path`, or
/// `PathBuf`.
#[derive(Debug)]
pub struct FileSource<'a> {
    path: Cow<'a, Path>,
}

impl<'a> From<&'a str> for FileSource<'a> {
    fn from(path: &'a str) -> Self {
        Self {
            path: Cow::Borrowed(Path::new(path)),
        }
    }
}

impl From<String> for FileSource<'_> {
    fn from(path: String) -> Self {
        Self {
            path: Cow::Owned(path.into()),
        }
    }
}

impl<'a> From<&'a Path> for FileSource<'a> {
    fn from(path: &'a Path) -> Self {
        Self {
            path: Cow::Borrowed(path),
        }
    }
}

impl From<PathBuf> for FileSource<'_> {
    fn from(path: PathBuf) -> Self {
        Self {
            path: Cow::Owned(path),
        }
    }
}

/// A conversion that runs when you await [`markdown`](Self::markdown) or
/// [`document`](Self::document).
#[derive(Debug)]
#[must_use = "a conversion does nothing until you await `markdown()` or `document()`"]
pub struct PendingConversion<'a> {
    anydoc: &'a Anydoc,
    format: Option<Format>,
    source: FileSource<'a>,
}

impl PendingConversion<'_> {
    /// Name the document's format instead of detecting it.
    ///
    /// Without a format, it's detected from the content, then from the path's extension. CSV
    /// carries no signature, so a CSV file without the `.csv` extension needs `Format::Csv`.
    pub fn format(mut self, format: Format) -> Self {
        self.format = Some(format);
        self
    }

    /// Convert the document to GitHub-Flavored Markdown.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::Convert`] (422) when the document can't be converted. Errors reading
    /// the file pass through unchanged.
    pub async fn markdown(self) -> laravel::Result<String> {
        self.convert(anydoc::to_markdown_bytes).await
    }

    /// Convert the document to anydoc's [`Document`] model.
    ///
    /// PDFs have no document model, so a PDF fails with [`Error::Convert`].
    ///
    /// # Errors
    ///
    /// Fails with [`Error::Convert`] (422) when the document can't be converted. Errors reading
    /// the file pass through unchanged.
    pub async fn document(self) -> laravel::Result<Document> {
        self.convert(anydoc::to_document).await
    }

    async fn convert<T: Send + 'static>(
        self,
        convert: fn(&[u8], Option<Format>) -> Result<T, ConvertError>,
    ) -> laravel::Result<T> {
        let path = self.anydoc.base_path.join(&self.source.path);
        let format = self.format;

        let output = task::spawn_blocking(move || -> std::io::Result<_> {
            let bytes = std::fs::read(&path)?;
            let format = format
                .or_else(|| Format::from_bytes(&bytes))
                .or_else(|| Format::from_path(&path));

            Ok(convert(&bytes, format))
        })
        .await??;

        Ok(output.map_err(Error::Convert)?)
    }
}
