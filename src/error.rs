use laravel::errors::Status;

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
    /// The document can't be converted: its format is unsupported or unknown, a PDF needs OCR,
    /// or it's malformed, encrypted, over one of anydoc's resource limits, or missing a part.
    /// Responds with `422 Unprocessable Content`.
    #[error(transparent)]
    #[status(422)]
    Convert(#[from] anydoc::ConvertError),
}
