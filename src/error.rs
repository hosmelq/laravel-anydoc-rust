use laravel::errors::Status;

use crate::OcrError;

/// Why a conversion failed.
///
/// Methods return [`laravel::Result`], so reach this error with `downcast_ref`:
///
/// ```no_run
/// use laravel::prelude::*;
/// use laravel_anydoc::{Anydoc, Error};
///
/// async fn convertible(anydoc: Inject<Anydoc>) -> laravel::Result<bool> {
///     match anydoc.file("storage/app/report.docx").markdown().await {
///         Ok(_) => Ok(true),
///         Err(error) if matches!(error.downcast_ref::<Error>(), Some(Error::Convert(_))) => {
///             Ok(false)
///         }
///         Err(error) => Err(error),
///     }
/// }
/// ```
#[derive(Debug, thiserror::Error, Status)]
pub enum Error {
    /// The document cannot be converted: its format is unsupported or unknown, a PDF needs OCR,
    /// or it is malformed, encrypted, over one of anydoc's resource limits, or missing a part.
    /// Responds with `422 Unprocessable Content`.
    #[error(transparent)]
    #[status(422)]
    Convert(#[from] anydoc::ConvertError),
    /// OCR with Firecrawl failed. Responds with `502 Bad Gateway`.
    #[error(transparent)]
    #[status(502)]
    Ocr(#[from] OcrError),
    /// The document is larger than [`max_file_size`](crate::AnydocConfig::max_file_size), set
    /// with `ANYDOC_MAX_FILE_SIZE`. Responds with `413 Content Too Large`.
    #[error("the document is larger than the {limit}-byte limit")]
    #[status(413)]
    TooLarge {
        /// The limit, in bytes.
        limit: u64,
    },
}
