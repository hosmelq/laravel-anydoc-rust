mod common;

use laravel::testing::prelude::*;
use laravel_anydoc::anydoc::{ConvertError, Format};
use laravel_anydoc::{Anydoc, Error};

#[laravel::test(app = common::create)]
async fn a_file_without_a_known_format_fails_with_unprocessable_content(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .file(common::fixture("export.txt"))
        .markdown()
        .await
        .unwrap_err();

    assert_eq!(error.status(), 422);
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Convert(ConvertError::Unsupported(_)))
    ));
}

#[laravel::test(app = common::create_with_a_size_limit)]
async fn a_local_file_over_the_size_limit_fails_with_content_too_large(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .file(common::fixture("report.docx"))
        .markdown()
        .await
        .unwrap_err();

    assert_eq!(error.status(), 413);
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::TooLarge { limit: 100 })
    ));
}

#[laravel::test(app = common::create_with_a_size_limit)]
async fn a_local_file_under_the_size_limit_converts(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .file(common::fixture("table.csv"))
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Ada | 10 |"), "{markdown}");
}

#[laravel::test(app = common::create)]
async fn a_malformed_document_fails_with_unprocessable_content(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .file(common::fixture("broken.docx"))
        .document()
        .await
        .unwrap_err();

    assert_eq!(error.status(), 422);
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Convert(_))
    ));
}

#[laravel::test(app = common::create)]
async fn a_missing_file_fails_with_the_read_error(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .file(common::fixture("missing.docx"))
        .markdown()
        .await
        .unwrap_err();

    assert!(error.downcast_ref::<Error>().is_none());
    assert_eq!(
        error
            .downcast_ref::<std::io::Error>()
            .map(std::io::Error::kind),
        Some(std::io::ErrorKind::NotFound)
    );
}

#[laravel::test(app = common::create)]
async fn converts_a_local_file_to_a_document(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let document = anydoc
        .file(common::fixture("report.docx"))
        .document()
        .await
        .unwrap();

    let debug = format!("{:?}", document.blocks);
    assert!(debug.contains("Quarterly report"), "{debug}");
}

#[laravel::test(app = common::create)]
async fn converts_a_local_file_to_markdown(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .file(common::fixture("report.docx"))
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("Quarterly report"), "{markdown}");
    assert!(
        markdown.contains("Revenue grew 12% this quarter."),
        "{markdown}"
    );
}

#[laravel::test(app = common::create)]
async fn falls_back_to_the_extension_when_the_content_names_no_format(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .file(common::fixture("table.csv"))
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Ada | 10 |"), "{markdown}");
}

fn create_in_the_fixtures_directory() -> Application {
    common::configure()
        .with_config(|config, _| {
            config.app.base_path = common::fixture("");
        })
        .create()
}

#[laravel::test(app = create_in_the_fixtures_directory)]
async fn resolves_a_relative_path_against_the_base_path(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc.file("report.docx").markdown().await.unwrap();

    assert!(markdown.contains("Quarterly report"), "{markdown}");
}

#[laravel::test(app = common::create)]
async fn the_format_can_be_named(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .file(common::fixture("export.txt"))
        .format(Format::Csv)
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Grace | 20 |"), "{markdown}");
}
