use laravel::http::client::{self, Attachment};
use serde::Deserialize;

use crate::AnydocConfig;

/// The parse options sent to Firecrawl with every PDF.
const OPTIONS: &str = r#"{"parsers":[{"type":"pdf","mode":"auto"}],"origin":"laravel-anydoc"}"#;

/// Why OCR with Firecrawl failed.
///
/// It reaches applications inside [`Error::Ocr`](crate::Error::Ocr), which responds with
/// `502 Bad Gateway`. The variants built from a Firecrawl response carry its `error` message, or
/// `HTTP {status}` when it has none.
#[derive(Debug, thiserror::Error)]
pub enum OcrError {
    /// The request did not get a response, for example because the connection failed or timed
    /// out. Carries the HTTP client's error.
    #[error("the OCR request to Firecrawl failed: {0}")]
    Connection(client::Error),
    /// Firecrawl rejected the API key, with `401 Unauthorized`.
    #[error("Firecrawl rejected the API key: {0}")]
    InvalidApiKey(String),
    /// Firecrawl answered `2xx` with missing or empty Markdown, or with a body that is not the
    /// expected JSON.
    #[error("Firecrawl returned no Markdown")]
    MissingMarkdown,
    /// The Firecrawl account is out of credits, with `402 Payment Required`.
    #[error("Firecrawl is out of credits: {0}")]
    OutOfCredits(String),
    /// Firecrawl limited the request rate, with `429 Too Many Requests`.
    #[error(
        "{}",
        if *.has_api_key {
            format!("Firecrawl rate-limited the OCR request: {error}")
        } else {
            format!(
                "Firecrawl rate-limited the OCR request, which had no API key; set \
                 ANYDOC_FIRECRAWL_API_KEY for higher limits: {error}"
            )
        }
    )]
    RateLimited {
        /// Firecrawl's message.
        error: String,
        /// Whether the request carried an API key.
        has_api_key: bool,
    },
    /// Firecrawl answered `2xx` without `"success": true`.
    #[error("Firecrawl rejected the document: {0}")]
    Rejected(String),
    /// Firecrawl answered with another non-`2xx` status.
    #[error("Firecrawl responded with status {status}: {error}")]
    Status {
        /// Firecrawl's message.
        error: String,
        /// The response's status.
        status: u16,
    },
}

#[derive(Deserialize)]
struct Body {
    data: Option<Data>,
    error: Option<String>,
    success: Option<bool>,
}

#[derive(Deserialize)]
struct Data {
    markdown: Option<String>,
}

#[derive(Deserialize)]
struct Failure {
    error: Option<String>,
}

/// Send the whole PDF to Firecrawl Parse and return its Markdown, ending with a newline.
pub(crate) async fn parse(pdf: Vec<u8>, file_name: String) -> Result<String, OcrError> {
    let config = laravel::config().section::<AnydocConfig>().clone();
    let url = format!(
        "{}/v2/parse",
        config.firecrawl_api_url.trim_end_matches('/')
    );

    let mut request = client::post(url)
        .accept_json()
        .timeout(config.firecrawl_timeout)
        .form([("options", OPTIONS)])
        .attach(
            "file",
            Attachment::from_data(pdf, file_name).mime("application/pdf"),
        );
    if let Some(key) = &config.firecrawl_api_key {
        request = request.token(key);
    }

    let response = request.await.map_err(OcrError::Connection)?;
    let status = response.status().as_u16();
    let message = |error: Option<String>| error.unwrap_or_else(|| format!("HTTP {status}"));

    if !response.successful() {
        let error = message(response.json::<Failure>().ok().and_then(|body| body.error));

        return Err(match status {
            401 => OcrError::InvalidApiKey(error),
            402 => OcrError::OutOfCredits(error),
            429 => OcrError::RateLimited {
                error,
                has_api_key: config.firecrawl_api_key.is_some(),
            },
            _ => OcrError::Status { error, status },
        });
    }

    let body = response
        .json::<Body>()
        .map_err(|_| OcrError::MissingMarkdown)?;
    if body.success != Some(true) {
        return Err(OcrError::Rejected(message(body.error)));
    }

    match body.data.and_then(|data| data.markdown) {
        Some(mut markdown) if !markdown.is_empty() => {
            if !markdown.ends_with('\n') {
                markdown.push('\n');
            }
            Ok(markdown)
        }
        _ => Err(OcrError::MissingMarkdown),
    }
}
