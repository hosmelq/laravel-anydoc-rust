use std::fmt;

use laravel::config::Section;
use laravel::time::ExactDuration;

/// The package's configuration, read from the environment.
///
/// | Field | Variable | Default |
/// | --- | --- | --- |
/// | `firecrawl_api_key` | `ANYDOC_FIRECRAWL_API_KEY` | None |
/// | `firecrawl_api_url` | `ANYDOC_FIRECRAWL_API_URL` | `https://api.firecrawl.dev` |
/// | `firecrawl_timeout` | `ANYDOC_FIRECRAWL_TIMEOUT`, in seconds | 300 seconds |
/// | `max_file_size` | `ANYDOC_MAX_FILE_SIZE`, in bytes | None |
///
/// The Firecrawl fields apply to [OCR](crate::PendingConversion::ocr).
///
/// Override a field in your application's `with_config`:
///
/// ```no_run
/// use laravel::Application;
/// use laravel::foundation::ApplicationBuilder;
/// use laravel_anydoc::AnydocConfig;
///
/// fn configure() -> ApplicationBuilder {
///     Application::configure()
///         .with_providers(|providers| {
///             providers.add(laravel_anydoc::AnydocServiceProvider);
///         })
///         .with_config(|config, _| {
///             config.section_mut::<AnydocConfig>().max_file_size = Some(20 * 1024 * 1024);
///         })
/// }
/// ```
///
/// The `Debug` output redacts `firecrawl_api_key`.
#[derive(Clone, Section)]
pub struct AnydocConfig {
    /// The Firecrawl API key. Firecrawl also accepts requests without one, at lower limits.
    #[env("ANYDOC_FIRECRAWL_API_KEY")]
    pub firecrawl_api_key: Option<String>,
    /// The Firecrawl API's base URL.
    #[env("ANYDOC_FIRECRAWL_API_URL", default = "https://api.firecrawl.dev")]
    pub firecrawl_api_url: String,
    /// How long one request to Firecrawl may take.
    #[env("ANYDOC_FIRECRAWL_TIMEOUT", seconds, default = 300)]
    pub firecrawl_timeout: ExactDuration,
    /// The largest document to convert, in bytes, whatever its source. A larger one fails with
    /// [`Error::TooLarge`](crate::Error::TooLarge). Unset, storage disks keep the framework's
    /// 8 MiB read limit, and other sources have no package limit.
    #[env("ANYDOC_MAX_FILE_SIZE")]
    pub max_file_size: Option<u64>,
}

impl fmt::Debug for AnydocConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AnydocConfig")
            .field(
                "firecrawl_api_key",
                &self.firecrawl_api_key.as_ref().map(|_| "[redacted]"),
            )
            .field("firecrawl_api_url", &self.firecrawl_api_url)
            .field("firecrawl_timeout", &self.firecrawl_timeout)
            .field("max_file_size", &self.max_file_size)
            .finish()
    }
}
