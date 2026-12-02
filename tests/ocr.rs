mod common;

use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_anydoc::anydoc::ConvertError;
use laravel_anydoc::{Anydoc, Error, OcrError};
use serde_json::json;

const OPTIONS: &str = r#"{"parsers":[{"type":"pdf","mode":"auto"}],"origin":"laravel-anydoc"}"#;

fn with_key() -> Application {
    common::configure()
        .with_envs([
            ("ANYDOC_FIRECRAWL_API_KEY", "fc-secret"),
            ("ANYDOC_FIRECRAWL_API_URL", "https://firecrawl.test/"),
        ])
        .create()
}

fn without_key() -> Application {
    common::configure()
        .with_env("ANYDOC_FIRECRAWL_API_URL", "https://firecrawl.test")
        .create()
}

fn parsed(markdown: &str) -> serde_json::Value {
    json!({"data": {"markdown": markdown}, "success": true})
}

async fn ocr_error(app: &Application) -> (laravel::Error, String) {
    let error = app
        .resolve::<Anydoc>()
        .await
        .file(common::fixture("scan.pdf"))
        .ocr()
        .markdown()
        .await
        .unwrap_err();
    let message = error.to_string();

    assert_eq!(error.status(), 502, "{message}");

    (error, message)
}

fn failure(status: u16, error: &str) -> client::FakeResponse {
    client::response()
        .status(status)
        .json(json!({"error": error, "success": false}))
}

#[laravel::test(app = with_key)]
async fn a_body_that_isnt_the_expected_json_counts_as_missing_markdown(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", "<html>Bad gateway</html>");

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::MissingMarkdown))
    ));
}

#[laravel::test(app = with_key)]
async fn a_document_that_converts_locally_sends_no_request(app: Application) {
    let http = client::fake();
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .file(common::fixture("report.docx"))
        .ocr()
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("Quarterly report"), "{markdown}");
    http.assert_nothing_sent();
}

#[laravel::test(app = with_key)]
async fn a_failed_connection_fails_with_bad_gateway(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", client::failed_connection());

    let (error, message) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::Connection(_)))
    ));
    assert!(
        message.contains("the connection failed (faked)"),
        "{message}"
    );
}

#[laravel::test(app = common::create)]
async fn a_pdf_that_needs_ocr_fails_without_a_request_when_ocr_isnt_requested(app: Application) {
    let http = client::fake();
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .file(common::fixture("scan.pdf"))
        .markdown()
        .await
        .unwrap_err();

    assert_eq!(error.status(), 422);
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Convert(ConvertError::NeedsOcr { .. }))
    ));
    http.assert_nothing_sent();
}

#[laravel::test(app = with_key)]
async fn a_rate_limit_fails_with_bad_gateway(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", failure(429, "Rate limit exceeded"));

    let (error, message) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::RateLimited { error, has_api_key: true })) if error == "Rate limit exceeded"
    ));
    assert!(!message.contains("ANYDOC_FIRECRAWL_API_KEY"), "{message}");
}

#[laravel::test(app = without_key)]
async fn a_rate_limit_without_a_key_suggests_setting_one(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", failure(429, "Rate limit exceeded"));

    let (error, message) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::RateLimited {
            has_api_key: false,
            ..
        }))
    ));
    assert!(message.contains("ANYDOC_FIRECRAWL_API_KEY"), "{message}");
}

#[laravel::test(app = with_key)]
async fn a_status_without_an_error_message_names_the_status(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", 503);

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::Status { error, status: 503 })) if error == "HTTP 503"
    ));
}

#[laravel::test(app = with_key)]
async fn an_invalid_api_key_fails_with_bad_gateway(app: Application) {
    let _http = client::fake().with(
        "firecrawl.test/*",
        failure(401, "Unauthorized: Invalid token"),
    );

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::InvalidApiKey(message))) if message == "Unauthorized: Invalid token"
    ));
}

#[laravel::test(app = with_key)]
async fn an_unsuccessful_parse_fails_with_bad_gateway(app: Application) {
    let _http = client::fake().with(
        "firecrawl.test/*",
        json!({"error": "Parse failed", "success": false}),
    );

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::Rejected(message))) if message == "Parse failed"
    ));
}

#[laravel::test(app = with_key)]
async fn an_unsuccessful_parse_without_an_error_message_names_the_status(app: Application) {
    let _http = client::fake().with(
        "firecrawl.test/*",
        json!({"data": {"markdown": "# Scanned"}}),
    );

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::Rejected(message))) if message == "HTTP 200"
    ));
}

#[laravel::test(app = with_key)]
async fn another_status_fails_with_bad_gateway(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", failure(500, "Internal error"));

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::Status { error, status: 500 })) if error == "Internal error"
    ));
}

#[laravel::test(app = with_key)]
async fn empty_markdown_fails_with_bad_gateway(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", parsed(""));

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::MissingMarkdown))
    ));
}

#[laravel::test(app = with_key)]
async fn running_out_of_credits_fails_with_bad_gateway(app: Application) {
    let _http = client::fake().with("firecrawl.test/*", failure(402, "Insufficient credits"));

    let (error, _) = ocr_error(&app).await;

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Ocr(OcrError::OutOfCredits(message))) if message == "Insufficient credits"
    ));
}

#[laravel::test(app = with_key)]
async fn sends_a_pdf_that_needs_ocr_to_firecrawl(app: Application) {
    let http = client::fake().with("firecrawl.test/v2/parse", parsed("# Scanned"));
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .file(common::fixture("scan.pdf"))
        .ocr()
        .markdown()
        .await
        .unwrap();

    assert_eq!(markdown, "# Scanned\n");
    let pdf = common::read_fixture("scan.pdf");
    http.assert_sent_count(1).assert_sent(|request| {
        let file = &request.files()[0];

        request.method() == "POST"
            && request.url() == "https://firecrawl.test/v2/parse"
            && request.header("accept") == Some("application/json")
            && request.header("authorization") == Some("Bearer fc-secret")
            && request.files().len() == 1
            && file.name() == "file"
            && file.file_name() == "scan.pdf"
            && file.content_type() == "application/pdf"
            && file.contents() == pdf.as_slice()
            && request.data() == json!({"options": OPTIONS})
    });
}

#[laravel::test(app = without_key)]
async fn sends_bytes_as_document_pdf_without_a_token_when_no_key_is_set(app: Application) {
    let http = client::fake().with("firecrawl.test/v2/parse", parsed("# Scanned\n"));
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .bytes(common::read_fixture("scan.pdf"))
        .ocr()
        .markdown()
        .await
        .unwrap();

    assert_eq!(markdown, "# Scanned\n");
    http.assert_sent(|request| {
        request.url() == "https://firecrawl.test/v2/parse"
            && request.header("authorization").is_none()
            && request.has_file("file", "document.pdf")
    });
}
