mod common;

use laravel::testing::prelude::*;
use laravel_anydoc::anydoc::{ConvertError, Format};
use laravel_anydoc::{Anydoc, Error};

#[laravel::test(app = common::create_with_a_size_limit)]
async fn bytes_at_the_size_limit_convert(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;
    let mut csv = common::read_fixture("table.csv");
    csv.resize(100, b'\n');

    let markdown = anydoc
        .bytes(csv)
        .format(Format::Csv)
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Ada | 10 |"), "{markdown}");
}

#[laravel::test(app = common::create_with_a_size_limit)]
async fn bytes_over_the_size_limit_fail_with_content_too_large(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .bytes(common::read_fixture("report.docx"))
        .markdown()
        .await
        .unwrap_err();

    assert_eq!(error.status(), 413);
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::TooLarge { limit: 100 })
    ));
}

#[laravel::test(app = common::create)]
async fn bytes_without_a_signature_fail_with_unprocessable_content(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .bytes(common::read_fixture("table.csv"))
        .markdown()
        .await
        .unwrap_err();

    assert_eq!(error.status(), 422);
    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::Convert(ConvertError::Unsupported(_)))
    ));
}

#[laravel::test(app = common::create)]
async fn converts_bytes_to_a_document(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let document = anydoc
        .bytes(common::read_fixture("report.docx"))
        .document()
        .await
        .unwrap();

    let debug = format!("{:?}", document.blocks);
    assert!(debug.contains("Quarterly report"), "{debug}");
}

#[laravel::test(app = common::create)]
async fn converts_bytes_to_markdown(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .bytes(common::read_fixture("report.docx"))
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("Quarterly report"), "{markdown}");
}

#[laravel::test(app = common::create)]
async fn the_format_of_bytes_can_be_named(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .bytes(common::read_fixture("table.csv"))
        .format(Format::Csv)
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Ada | 10 |"), "{markdown}");
}
