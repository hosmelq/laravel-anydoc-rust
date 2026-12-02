use std::borrow::Cow;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};

use anydoc::model::Document;
use anydoc::{ConvertError, Format};
use laravel::http::UploadedFile;
use laravel::storage::{self, Disk};
use laravel::task;

use crate::fake::{Conversion, ConversionSource, Fake, FakeDocument, FakeMarkdown, Output};
use crate::{AnydocConfig, Error};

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
/// Conversion runs on the blocking thread pool, so it does not block the async runtime. It uses the
/// application's context, so call it while the application handles a request, runs a command, or
/// processes a job.
#[derive(Debug)]
pub struct Anydoc {
    mode: Mode,
}

#[derive(Debug)]
enum Mode {
    Fake(Fake),
    Live { base_path: PathBuf },
}

impl Anydoc {
    pub(crate) fn new(base_path: PathBuf) -> Self {
        Self {
            mode: Mode::Live { base_path },
        }
    }

    /// A fake that records conversions instead of running them, for your application's tests.
    ///
    /// It reads no file, converts nothing, and sends no request. Swap it into the application
    /// with `app.swap`, then assert on the handle it returns:
    ///
    /// ```no_run
    /// use laravel::testing::prelude::*;
    /// use laravel_anydoc::Anydoc;
    ///
    /// async fn converts_the_report(app: Application) {
    ///     let anydoc = app.swap(Anydoc::fake().with_markdown("# Report"));
    ///
    ///     app.post("/reports").await.assert_redirect();
    ///
    ///     anydoc.assert_converted_times(1);
    /// }
    /// ```
    ///
    /// The fake keeps the checks that need no I/O: [`disk`](Self::disk) and
    /// [`default_disk`](Self::default_disk) fail for an undefined disk, and
    /// [`max_file_size`](crate::AnydocConfig::max_file_size) applies to bytes and uploads.
    pub fn fake() -> Self {
        Self {
            mode: Mode::Fake(Fake::default()),
        }
    }

    /// Set the Markdown the fake returns: a `&str`, a `String`, or a `Fn(&Conversion) -> String`
    /// closure. Without it, the fake returns `""`.
    ///
    /// # Panics
    ///
    /// Panics with "Anydoc is not faked" unless this is [`Anydoc::fake`].
    #[track_caller]
    pub fn with_markdown(mut self, markdown: impl Into<FakeMarkdown>) -> Self {
        self.faked_mut().markdown = markdown.into();
        self
    }

    /// Set the document the fake returns: a [`Document`] or a `Fn(&Conversion) -> Document`
    /// closure. Without it, [`document`](PendingConversion::document) panics.
    ///
    /// # Panics
    ///
    /// Panics with "Anydoc is not faked" unless this is [`Anydoc::fake`].
    #[track_caller]
    pub fn with_document(mut self, document: impl Into<FakeDocument>) -> Self {
        self.faked_mut().document = Some(document.into());
        self
    }

    /// Assert that the fake recorded this many conversions.
    ///
    /// # Panics
    ///
    /// Panics when the count differs, or with "Anydoc is not faked" unless this is
    /// [`Anydoc::fake`].
    #[track_caller]
    pub fn assert_converted_times(&self, count: usize) -> &Self {
        let converted = self.converted();

        assert!(
            converted.len() == count,
            "expected {count} conversion(s), but recorded {}: {converted:?}",
            converted.len()
        );

        self
    }

    /// Assert that the fake recorded a conversion matching the predicate.
    ///
    /// # Panics
    ///
    /// Panics when no recorded conversion matches, or with "Anydoc is not faked" unless this is
    /// [`Anydoc::fake`].
    #[track_caller]
    pub fn assert_converted_where(&self, predicate: impl Fn(&Conversion) -> bool) -> &Self {
        let converted = self.converted();

        assert!(
            converted.iter().any(predicate),
            "expected a conversion matching the predicate; recorded conversions: {converted:?}"
        );

        self
    }

    /// Assert that the fake recorded no conversion matching the predicate.
    ///
    /// # Panics
    ///
    /// Panics when a recorded conversion matches, or with "Anydoc is not faked" unless this is
    /// [`Anydoc::fake`].
    #[track_caller]
    pub fn assert_not_converted_where(&self, predicate: impl Fn(&Conversion) -> bool) -> &Self {
        let converted = self.converted();
        let matching = converted
            .iter()
            .filter(|conversion| predicate(conversion))
            .count();

        assert!(
            matching == 0,
            "unexpected conversion matching the predicate: {matching} of {} recorded \
             conversion(s) match: {converted:?}",
            converted.len()
        );

        self
    }

    /// Assert that the fake recorded no conversions.
    ///
    /// # Panics
    ///
    /// Panics when any conversion was recorded, or with "Anydoc is not faked" unless this is
    /// [`Anydoc::fake`].
    #[track_caller]
    pub fn assert_nothing_converted(&self) -> &Self {
        let converted = self.converted();

        assert!(
            converted.is_empty(),
            "expected no conversions; recorded conversions: {converted:?}"
        );

        self
    }

    /// The conversions the fake recorded, in order.
    ///
    /// # Panics
    ///
    /// Panics with "Anydoc is not faked" unless this is [`Anydoc::fake`].
    #[track_caller]
    pub fn converted(&self) -> Vec<Conversion> {
        self.faked().converted()
    }

    #[track_caller]
    fn faked_mut(&mut self) -> &mut Fake {
        match &mut self.mode {
            Mode::Fake(fake) => fake,
            Mode::Live { .. } => panic!("Anydoc is not faked"),
        }
    }

    #[track_caller]
    fn faked(&self) -> &Fake {
        match &self.mode {
            Mode::Fake(fake) => fake,
            Mode::Live { .. } => panic!("Anydoc is not faked"),
        }
    }

    /// Start converting a document's bytes.
    ///
    /// Without [`format`](PendingConversion::format), the format is detected from the content
    /// alone, so name it for formats without a signature, such as CSV.
    pub fn bytes(&self, bytes: impl Into<Vec<u8>>) -> PendingConversion<'_> {
        PendingConversion {
            anydoc: self,
            format: None,
            source: Source::Bytes(bytes.into()),
        }
    }

    /// Start converting a file on the local disk or an uploaded file.
    ///
    /// A relative path, such as `storage/app/report.docx`, resolves against the application's
    /// [base path](laravel::config::app::App::base_path). An absolute path is used as it is. An
    /// [`UploadedFile`] is read with [`UploadedFile::bytes`].
    pub fn file<'a>(&'a self, file: impl Into<FileSource<'a>>) -> PendingConversion<'a> {
        PendingConversion {
            anydoc: self,
            format: None,
            source: file.into().0,
        }
    }

    /// Start converting files on the filesystem disk with this name, such as `s3`.
    ///
    /// # Errors
    ///
    /// Fails at once when the disk is not defined in the filesystems configuration, or its
    /// configuration is invalid, as [`storage::disk`] does. [`Anydoc::fake`] checks only that
    /// the disk is defined, so an S3 disk needs no credentials in tests.
    #[track_caller]
    pub fn disk(&self, name: &str) -> laravel::Result<AnydocDisk<'_>> {
        let disk = match self.mode {
            Mode::Fake(_) => {
                ensure_defined(name)?;
                DiskHandle::Fake(name.to_owned())
            }
            Mode::Live { .. } => DiskHandle::Live(storage::disk(name)?),
        };

        Ok(AnydocDisk { anydoc: self, disk })
    }

    /// Start converting files on the default filesystem disk.
    ///
    /// # Errors
    ///
    /// Fails at once when the default disk is not defined, or its configuration is invalid, as
    /// [`storage::default_disk`] does. [`Anydoc::fake`] checks only that the disk is defined.
    #[track_caller]
    pub fn default_disk(&self) -> laravel::Result<AnydocDisk<'_>> {
        let name = laravel::config().filesystems.default.clone();
        let disk = match self.mode {
            Mode::Fake(_) => {
                ensure_defined(&name)?;
                DiskHandle::Fake(name)
            }
            Mode::Live { .. } => DiskHandle::Live(storage::default_disk()?),
        };

        Ok(AnydocDisk { anydoc: self, disk })
    }
}

/// A filesystem disk whose files [`Anydoc`] converts, from [`Anydoc::disk`] or
/// [`Anydoc::default_disk`].
#[derive(Debug)]
pub struct AnydocDisk<'a> {
    anydoc: &'a Anydoc,
    disk: DiskHandle,
}

/// The disk an [`AnydocDisk`] reads: the built disk for a live `Anydoc`, or only its name for the
/// fake, which builds none.
#[derive(Clone, Debug)]
enum DiskHandle {
    Fake(String),
    Live(Disk),
}

impl<'a> AnydocDisk<'a> {
    /// Start converting the file at this path on the disk.
    ///
    /// Without [`max_file_size`](crate::AnydocConfig::max_file_size), the file is read with
    /// [`Disk::get`], so it is limited to the framework's 8 MiB read limit. With it, the file is
    /// read with [`Disk::get_with_limit`] and that limit.
    pub fn file(&self, path: impl Into<String>) -> PendingConversion<'a> {
        PendingConversion {
            anydoc: self.anydoc,
            format: None,
            source: Source::Disk {
                disk: self.disk.clone(),
                path: path.into(),
            },
        }
    }
}

/// A file that [`Anydoc::file`] converts: a path given as a `&str`, `String`, `&Path`, or
/// `PathBuf`, or an `&UploadedFile`.
#[derive(Debug)]
pub struct FileSource<'a>(Source<'a>);

impl<'a> From<&'a str> for FileSource<'a> {
    fn from(path: &'a str) -> Self {
        Self(Source::Local(Cow::Borrowed(Path::new(path))))
    }
}

impl From<String> for FileSource<'_> {
    fn from(path: String) -> Self {
        Self(Source::Local(Cow::Owned(path.into())))
    }
}

impl<'a> From<&'a Path> for FileSource<'a> {
    fn from(path: &'a Path) -> Self {
        Self(Source::Local(Cow::Borrowed(path)))
    }
}

impl From<PathBuf> for FileSource<'_> {
    fn from(path: PathBuf) -> Self {
        Self(Source::Local(Cow::Owned(path)))
    }
}

impl<'a> From<&'a UploadedFile> for FileSource<'a> {
    fn from(upload: &'a UploadedFile) -> Self {
        Self(Source::Upload(upload))
    }
}

enum Source<'a> {
    Bytes(Vec<u8>),
    Disk { disk: DiskHandle, path: String },
    Local(Cow<'a, Path>),
    Upload(&'a UploadedFile),
}

impl Source<'_> {
    /// Fails with [`Error::TooLarge`] when bytes or an upload are over the limit, the size checks
    /// that need no I/O.
    fn check_size(&self, limit: Option<u64>) -> Result<(), Error> {
        match self {
            Self::Bytes(bytes) => check_size(bytes.len() as u64, limit),
            Self::Disk { .. } | Self::Local(_) => Ok(()),
            Self::Upload(upload) => check_size(upload.size(), limit),
        }
    }

    /// The name to send the document under: the path's file name, the upload's client name, or
    /// `document.pdf` for bytes.
    fn file_name(&self) -> String {
        let name = match self {
            Self::Bytes(_) => None,
            Self::Disk { path, .. } => Path::new(path).file_name(),
            Self::Local(path) => path.file_name(),
            Self::Upload(upload) => Some(upload.client_name().as_ref()),
        };

        name.map_or_else(
            || String::from("document.pdf"),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

impl fmt::Debug for Source<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bytes(bytes) => write!(f, "Bytes({} bytes)", bytes.len()),
            Self::Disk { disk, path } => f
                .debug_struct("Disk")
                .field("disk", disk)
                .field("path", path)
                .finish(),
            Self::Local(path) => f.debug_tuple("Local").field(path).finish(),
            Self::Upload(upload) => f.debug_tuple("Upload").field(upload).finish(),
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
    source: Source<'a>,
}

impl<'a> PendingConversion<'a> {
    /// Name the document's format instead of detecting it.
    ///
    /// Without a format, it is detected from the content, then from the extension: the path's for
    /// local and disk files, and [`client_extension`](UploadedFile::client_extension) for
    /// uploads. Bytes have no extension. CSV carries no signature, so CSV bytes, or a CSV file
    /// without the `.csv` extension, need [`Format::Csv`].
    pub fn format(mut self, format: Format) -> Self {
        self.format = Some(format);
        self
    }

    /// Convert the document to GitHub-Flavored Markdown.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::Convert`] (422) when the document cannot be converted, and with
    /// [`Error::TooLarge`] (413) when it is larger than
    /// [`max_file_size`](crate::AnydocConfig::max_file_size). Errors reading the file, from the
    /// local disk, a storage disk, or an upload, pass through unchanged.
    pub async fn markdown(self) -> laravel::Result<String> {
        if let Mode::Fake(fake) = &self.anydoc.mode {
            return Ok(fake.markdown(self.record(Output::Markdown, false)?));
        }

        let (output, _) = self.convert(anydoc::to_markdown_bytes).await?;

        Ok(output.map_err(Error::Convert)?)
    }

    /// Send a PDF that needs OCR to Firecrawl when you await [`markdown`](PendingOcr::markdown).
    ///
    /// The document still converts locally first. Only a PDF that fails with
    /// [`ConvertError::NeedsOcr`] goes to Firecrawl Parse, whole, pages with text included. OCR
    /// produces Markdown only, so the returned builder has no `document()`:
    ///
    /// ```compile_fail
    /// use laravel::prelude::*;
    /// use laravel_anydoc::Anydoc;
    ///
    /// async fn scan(anydoc: Inject<Anydoc>) -> laravel::Result<()> {
    ///     anydoc.file("storage/app/scan.pdf").ocr().document().await?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn ocr(self) -> PendingOcr<'a> {
        PendingOcr { conversion: self }
    }

    /// Convert the document to anydoc's [`Document`] model.
    ///
    /// PDFs have no document model, so a PDF fails with [`Error::Convert`].
    ///
    /// # Errors
    ///
    /// Fails with [`Error::Convert`] (422) when the document cannot be converted, and with
    /// [`Error::TooLarge`] (413) when it is larger than
    /// [`max_file_size`](crate::AnydocConfig::max_file_size). Errors reading the file, from the
    /// local disk, a storage disk, or an upload, pass through unchanged.
    ///
    /// # Panics
    ///
    /// On [`Anydoc::fake`], panics unless [`with_document`](Anydoc::with_document) set a
    /// document.
    pub async fn document(self) -> laravel::Result<Document> {
        if let Mode::Fake(fake) = &self.anydoc.mode {
            return Ok(fake.document(self.record(Output::Document, false)?));
        }

        let (output, _) = self.convert(anydoc::to_document).await?;

        Ok(output.map_err(Error::Convert)?)
    }

    /// The fake's record of this conversion, after the checks that need no I/O.
    fn record(self, output: Output, ocr: bool) -> Result<Conversion, Error> {
        let limit = laravel::config()
            .get::<AnydocConfig>()
            .and_then(|config| config.max_file_size);
        self.source.check_size(limit)?;
        let source = match self.source {
            Source::Bytes(bytes) => ConversionSource::Bytes(bytes.len()),
            Source::Disk {
                disk: DiskHandle::Fake(disk),
                path,
            } => ConversionSource::Disk { disk, path },
            Source::Disk {
                disk: DiskHandle::Live(_),
                ..
            } => unreachable!("a live Anydoc records nothing"),
            Source::Local(path) => ConversionSource::Path(path.into_owned()),
            Source::Upload(upload) => ConversionSource::Upload(upload.client_name().to_owned()),
        };

        Ok(Conversion {
            format: self.format,
            ocr,
            output,
            source,
        })
    }

    /// Read the document and convert it on the blocking pool, returning the conversion's result
    /// with the bytes it read.
    async fn convert<T: Send + 'static>(
        self,
        convert: fn(&[u8], Option<Format>) -> Result<T, ConvertError>,
    ) -> laravel::Result<(Result<T, ConvertError>, Vec<u8>)> {
        let limit = laravel::config().section::<AnydocConfig>().max_file_size;
        self.source.check_size(limit)?;
        let input = match self.source {
            Source::Bytes(bytes) => Input::Bytes {
                bytes,
                extension: None,
            },
            Source::Disk { disk, path } => {
                let DiskHandle::Live(disk) = disk else {
                    unreachable!("the fake converts nothing");
                };
                let bytes = match limit {
                    Some(limit) => disk.get_with_limit(&path, limit).await.map_err(too_large)?,
                    None => disk.get(&path).await?,
                };

                Input::Bytes {
                    bytes: bytes.into(),
                    extension: Format::from_path(Path::new(&path)),
                }
            }
            Source::Local(path) => {
                let Mode::Live { base_path } = &self.anydoc.mode else {
                    unreachable!("the fake converts nothing");
                };

                Input::Path(base_path.join(path))
            }
            Source::Upload(upload) => Input::Bytes {
                bytes: upload.bytes().await?,
                extension: upload.client_extension().and_then(Format::from_extension),
            },
        };
        let format = self.format;

        let output = task::spawn_blocking(move || -> laravel::Result<_> {
            let (bytes, extension) = match input {
                Input::Bytes { bytes, extension } => (bytes, extension),
                Input::Path(path) => (read_local(&path, limit)?, Format::from_path(&path)),
            };
            let format = format.or_else(|| Format::from_bytes(&bytes)).or(extension);

            Ok((convert(&bytes, format), bytes))
        })
        .await??;

        Ok(output)
    }
}

/// A conversion to Markdown that sends a PDF needing OCR to Firecrawl, from
/// [`PendingConversion::ocr`].
#[derive(Debug)]
#[must_use = "a conversion does nothing until you await `markdown()`"]
pub struct PendingOcr<'a> {
    conversion: PendingConversion<'a>,
}

impl PendingOcr<'_> {
    /// Convert the document to GitHub-Flavored Markdown, with OCR for a PDF that needs it.
    ///
    /// The PDF is sent with the source's file name, or `document.pdf` for bytes.
    ///
    /// # Errors
    ///
    /// Fails with [`Error::Ocr`] (502) when Firecrawl fails, and otherwise as
    /// [`PendingConversion::markdown`] does.
    pub async fn markdown(self) -> laravel::Result<String> {
        if let Mode::Fake(fake) = &self.conversion.anydoc.mode {
            return Ok(fake.markdown(self.conversion.record(Output::Markdown, true)?));
        }

        let file_name = self.conversion.source.file_name();

        match self.conversion.convert(anydoc::to_markdown_bytes).await? {
            (Err(ConvertError::NeedsOcr { .. }), pdf) => Ok(crate::ocr::parse(pdf, file_name)
                .await
                .map_err(Error::Ocr)?),
            (output, _) => Ok(output.map_err(Error::Convert)?),
        }
    }
}

/// Fails as [`storage::disk`] does when no disk with this name is defined, without building it.
#[track_caller]
fn ensure_defined(name: &str) -> laravel::Result<()> {
    if laravel::config().filesystems.disks.contains_key(name) {
        return Ok(());
    }

    Err(laravel::Error::msg(format!(
        "disk `{}` isn't defined",
        name.escape_debug()
    )))
}

/// Fails with [`Error::TooLarge`] when `size` is over the limit.
fn check_size(size: u64, limit: Option<u64>) -> Result<(), Error> {
    match limit {
        Some(limit) if size > limit => Err(Error::TooLarge { limit }),
        _ => Ok(()),
    }
}

/// Reads a local file, failing with [`Error::TooLarge`] when it is over the limit, even if it
/// grows after its size is checked.
fn read_local(path: &Path, limit: Option<u64>) -> laravel::Result<Vec<u8>> {
    let Some(limit) = limit else {
        return Ok(std::fs::read(path)?);
    };

    let file = std::fs::File::open(path)?;
    check_size(file.metadata()?.len(), Some(limit))?;

    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    check_size(bytes.len() as u64, Some(limit))?;

    Ok(bytes)
}

/// Turns the framework's `storage::TooLarge` (500) into [`Error::TooLarge`] (413).
fn too_large(error: laravel::Error) -> laravel::Error {
    match error.downcast_ref::<storage::TooLarge>() {
        Some(too_large) => Error::TooLarge {
            limit: too_large.limit(),
        }
        .into(),
        None => error,
    }
}

/// What the blocking pool reads and converts, with the format its extension names.
enum Input {
    Bytes {
        bytes: Vec<u8>,
        extension: Option<Format>,
    },
    Path(PathBuf),
}
