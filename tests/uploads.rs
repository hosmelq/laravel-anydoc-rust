mod common;

use laravel::foundation::ApplicationBuilder;
use laravel::http::UploadedFile;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel_anydoc::Anydoc;
use laravel_anydoc::Error;

#[laravel::input]
#[validate(anyone)]
struct Upload {
    #[validate(required)]
    document: UploadedFile,
}

async fn markdown(anydoc: Inject<Anydoc>, Valid(form): Valid<Upload>) -> laravel::Result<String> {
    anydoc.file(&form.document).markdown().await
}

async fn blocks(anydoc: Inject<Anydoc>, Valid(form): Valid<Upload>) -> laravel::Result<String> {
    let document = anydoc.file(&form.document).document().await?;

    Ok(format!("{:?}", document.blocks))
}

async fn too_large_limit(
    anydoc: Inject<Anydoc>,
    Valid(form): Valid<Upload>,
) -> laravel::Result<String> {
    match anydoc.file(&form.document).markdown().await {
        Err(error) => match error.downcast_ref::<Error>() {
            Some(Error::TooLarge { limit }) => Ok(limit.to_string()),
            _ => Err(error),
        },
        Ok(markdown) => Ok(markdown),
    }
}

fn configure() -> ApplicationBuilder {
    common::configure().with_routing(|routing, _| {
        routing.routes(|route| {
            route.post("/blocks", blocks);
            route.post("/markdown", markdown);
            route.post("/too-large-limit", too_large_limit);
        });
    })
}

fn create() -> Application {
    configure().create()
}

fn create_with_a_size_limit() -> Application {
    configure().with_env("ANYDOC_MAX_FILE_SIZE", "100").create()
}

#[laravel::test(app = create_with_a_size_limit)]
async fn an_upload_over_the_size_limit_fails_with_content_too_large(app: Application) {
    app.post("/markdown")
        .attach(
            "document",
            Attachment::from_path(common::fixture("report.docx")),
        )
        .await
        .assert_status(413);
}

#[laravel::test(app = create_with_a_size_limit)]
async fn an_upload_over_the_size_limit_reports_the_limit(app: Application) {
    let response = app
        .post("/too-large-limit")
        .attach(
            "document",
            Attachment::from_path(common::fixture("report.docx")),
        )
        .await;

    response.assert_ok();
    assert_eq!(response.text(), "100");
}

#[laravel::test(app = create_with_a_size_limit)]
async fn an_upload_under_the_size_limit_converts(app: Application) {
    let response = app
        .post("/markdown")
        .attach(
            "document",
            Attachment::from_path(common::fixture("table.csv")),
        )
        .await;

    response.assert_ok();
    let markdown = response.text();
    assert!(markdown.contains("| Ada | 10 |"), "{markdown}");
}

#[laravel::test(app = create)]
async fn an_upload_without_a_known_format_fails_with_unprocessable_content(app: Application) {
    let csv = common::read_fixture("export.txt");

    app.post("/markdown")
        .attach("document", Attachment::from_data(csv, "export.txt"))
        .await
        .assert_status(422);
}

#[laravel::test(app = create)]
async fn converts_an_upload_to_a_document(app: Application) {
    let response = app
        .post("/blocks")
        .attach(
            "document",
            Attachment::from_path(common::fixture("report.docx")),
        )
        .await;

    response.assert_ok();
    let blocks = response.text();
    assert!(blocks.contains("Quarterly report"), "{blocks}");
}

#[laravel::test(app = create)]
async fn converts_an_upload_to_markdown(app: Application) {
    let response = app
        .post("/markdown")
        .attach(
            "document",
            Attachment::from_path(common::fixture("report.docx")),
        )
        .await;

    response.assert_ok();
    let markdown = response.text();
    assert!(markdown.contains("Quarterly report"), "{markdown}");
}

#[laravel::test(app = create)]
async fn falls_back_to_the_client_extension_when_the_content_names_no_format(app: Application) {
    let csv = common::read_fixture("export.txt");

    let response = app
        .post("/markdown")
        .attach("document", Attachment::from_data(csv, "export.csv"))
        .await;

    response.assert_ok();
    let markdown = response.text();
    assert!(markdown.contains("| Grace | 20 |"), "{markdown}");
}
