mod common;

use laravel::storage;
use laravel::testing::prelude::*;
use laravel_anydoc::anydoc::Format;
use laravel_anydoc::{Anydoc, Error};

#[laravel::test(app = common::create_with_a_size_limit)]
async fn a_disk_file_over_the_size_limit_fails_with_content_too_large(app: Application) {
    let disk = storage::fake("s3").unwrap();
    disk.put("reports/report.docx", common::read_fixture("report.docx"))
        .await
        .unwrap();
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .disk("s3")
        .unwrap()
        .file("reports/report.docx")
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
async fn a_disk_file_under_the_size_limit_converts(app: Application) {
    let disk = storage::fake("s3").unwrap();
    disk.put("table.csv", common::read_fixture("table.csv"))
        .await
        .unwrap();
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .disk("s3")
        .unwrap()
        .file("table.csv")
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Ada | 10 |"), "{markdown}");
}

#[laravel::test(app = common::create)]
async fn a_missing_disk_file_fails_with_the_storage_error(app: Application) {
    let _disk = storage::fake("s3").unwrap();
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc
        .disk("s3")
        .unwrap()
        .file("missing.docx")
        .markdown()
        .await
        .unwrap_err();

    assert!(error.downcast_ref::<Error>().is_none());
    assert!(error.is::<storage::NotFound>(), "{error}");
}

fn create_with_an_undefined_default_disk() -> Application {
    common::configure()
        .with_env("FILESYSTEM_DISK", "dropbox")
        .create()
}

#[laravel::test(app = create_with_an_undefined_default_disk)]
async fn an_undefined_default_disk_fails_at_once(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc.default_disk().unwrap_err();

    assert_eq!(error.status(), 500);
    assert!(error.to_string().contains("isn't defined"), "{error}");
}

#[laravel::test(app = common::create)]
async fn an_undefined_disk_fails_at_once(app: Application) {
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc.disk("dropbox").unwrap_err();

    assert_eq!(error.status(), 500);
    assert!(error.to_string().contains("isn't defined"), "{error}");
}

#[laravel::test(app = common::create)]
async fn converts_a_disk_file_to_markdown(app: Application) {
    let disk = storage::fake("s3").unwrap();
    disk.put("reports/report.docx", common::read_fixture("report.docx"))
        .await
        .unwrap();
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .disk("s3")
        .unwrap()
        .file("reports/report.docx")
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("Quarterly report"), "{markdown}");
}

#[laravel::test(app = common::create)]
async fn converts_a_file_on_the_default_disk_to_a_document(app: Application) {
    let disk = storage::fake("local").unwrap();
    disk.put("report.docx", common::read_fixture("report.docx"))
        .await
        .unwrap();
    let anydoc = app.resolve::<Anydoc>().await;

    let document = anydoc
        .default_disk()
        .unwrap()
        .file("report.docx")
        .document()
        .await
        .unwrap();

    let debug = format!("{:?}", document.blocks);
    assert!(debug.contains("Quarterly report"), "{debug}");
}

#[laravel::test(app = common::create)]
async fn falls_back_to_the_extension_when_the_content_names_no_format(app: Application) {
    let disk = storage::fake("s3").unwrap();
    disk.put("table.csv", common::read_fixture("table.csv"))
        .await
        .unwrap();
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .disk("s3")
        .unwrap()
        .file("table.csv")
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Ada | 10 |"), "{markdown}");
}

#[laravel::test(app = common::create)]
async fn the_format_of_a_disk_file_can_be_named(app: Application) {
    let disk = storage::fake("s3").unwrap();
    disk.put("export.txt", common::read_fixture("export.txt"))
        .await
        .unwrap();
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .disk("s3")
        .unwrap()
        .file("export.txt")
        .format(Format::Csv)
        .markdown()
        .await
        .unwrap();

    assert!(markdown.contains("| Grace | 20 |"), "{markdown}");
}
