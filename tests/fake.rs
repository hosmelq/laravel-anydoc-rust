mod common;

use std::path::PathBuf;

use laravel::foundation::ApplicationBuilder;
use laravel::http::UploadedFile;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel_anydoc::anydoc::Format;
use laravel_anydoc::anydoc::model::{Document, Note, NoteKind};
use laravel_anydoc::{Anydoc, Conversion, ConversionSource, Error, Output};

fn document_with_note(id: &str) -> Document {
    Document {
        notes: vec![Note {
            blocks: Vec::new(),
            id: id.to_owned(),
            kind: NoteKind::Footnote,
        }],
        ..Document::default()
    }
}

#[laravel::input]
#[validate(anyone)]
struct Upload {
    #[validate(required)]
    document: UploadedFile,
}

async fn convert(anydoc: Inject<Anydoc>, Valid(form): Valid<Upload>) -> laravel::Result<String> {
    anydoc.file(&form.document).markdown().await
}

fn configure_routes() -> ApplicationBuilder {
    common::configure().with_routing(|routing, _| {
        routing.routes(|route| {
            route.post("/convert", convert);
        });
    })
}

/// A fake that recorded `report.docx` to Markdown, then CSV bytes to a document.
async fn fake_with_two_conversions(app: &Application) -> Inject<Anydoc> {
    app.swap(Anydoc::fake().with_document(Document::default()));
    let anydoc = app.resolve::<Anydoc>().await;
    anydoc.file("report.docx").markdown().await.unwrap();
    anydoc
        .bytes(b"a,b".to_vec())
        .format(Format::Csv)
        .document()
        .await
        .unwrap();

    anydoc
}

fn is_csv(conversion: &Conversion) -> bool {
    conversion.format() == Some(Format::Csv)
}

fn is_ocr(conversion: &Conversion) -> bool {
    conversion.ocr()
}

#[laravel::test(app = common::create)]
async fn a_document_without_a_response_is_recorded_before_it_panics(app: Application) {
    let anydoc = app.swap(Anydoc::fake());

    let converting = laravel::task::spawn({
        let anydoc = anydoc.clone();
        async move { anydoc.file("slides.pptx").document().await }
    });

    assert!(converting.await.unwrap_err().is_panic());
    anydoc.assert_converted_where(|conversion| {
        conversion.source() == &ConversionSource::Path(PathBuf::from("slides.pptx"))
            && conversion.output() == Output::Document
    });
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "with_document")]
async fn a_document_without_a_response_panics_naming_with_document(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    let _ = anydoc.file("slides.pptx").document().await;
}

fn create_with_an_undefined_default_disk() -> Application {
    common::configure()
        .with_env("FILESYSTEM_DISK", "missing")
        .create()
}

#[laravel::test(app = create_with_an_undefined_default_disk)]
async fn an_undefined_default_disk_fails(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc.default_disk().unwrap_err();

    assert_eq!(error.status(), 500);
    assert_eq!(error.to_string(), "disk `missing` isn't defined");
}

#[laravel::test(app = common::create)]
async fn an_undefined_disk_fails(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc.disk("missing").unwrap_err();

    assert_eq!(error.status(), 500);
    assert_eq!(error.to_string(), "disk `missing` isn't defined");
}

fn create_with_routes_and_a_size_limit() -> Application {
    configure_routes()
        .with_env("ANYDOC_MAX_FILE_SIZE", "100")
        .create()
}

#[laravel::test(app = create_with_routes_and_a_size_limit)]
async fn an_upload_over_the_size_limit_fails_without_a_record(app: Application) {
    let anydoc = app.swap(Anydoc::fake());

    app.post("/convert")
        .attach(
            "document",
            Attachment::from_data(vec![0; 101], "report.docx"),
        )
        .await
        .assert_status(413);

    anydoc.assert_nothing_converted();
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "expected 1 conversion(s), but recorded 2")]
async fn assert_converted_times_fails_for_another_count(app: Application) {
    let anydoc = fake_with_two_conversions(&app).await;

    anydoc.assert_converted_times(1);
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "Anydoc is not faked")]
async fn assert_converted_times_panics_on_a_real_anydoc(app: Application) {
    app.resolve::<Anydoc>().await.assert_converted_times(0);
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "expected a conversion matching the predicate")]
async fn assert_converted_where_fails_without_a_match(app: Application) {
    let anydoc = fake_with_two_conversions(&app).await;

    anydoc.assert_converted_where(is_ocr);
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "Anydoc is not faked")]
async fn assert_converted_where_panics_on_a_real_anydoc(app: Application) {
    app.resolve::<Anydoc>().await.assert_converted_where(is_csv);
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "unexpected conversion matching the predicate: 1 of 2")]
async fn assert_not_converted_where_fails_with_a_match(app: Application) {
    let anydoc = fake_with_two_conversions(&app).await;

    anydoc.assert_not_converted_where(is_csv);
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "Anydoc is not faked")]
async fn assert_not_converted_where_panics_on_a_real_anydoc(app: Application) {
    app.resolve::<Anydoc>()
        .await
        .assert_not_converted_where(is_csv);
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "expected no conversions")]
async fn assert_nothing_converted_fails_with_a_conversion(app: Application) {
    let anydoc = fake_with_two_conversions(&app).await;

    anydoc.assert_nothing_converted();
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "Anydoc is not faked")]
async fn assert_nothing_converted_panics_on_a_real_anydoc(app: Application) {
    app.resolve::<Anydoc>().await.assert_nothing_converted();
}

#[laravel::test(app = common::create)]
async fn assert_nothing_converted_passes_without_conversions(app: Application) {
    let anydoc = app.swap(Anydoc::fake());

    anydoc.assert_nothing_converted().assert_converted_times(0);
}

#[laravel::test(app = common::create)]
async fn builds_markdown_from_the_conversion(app: Application) {
    app.swap(
        Anydoc::fake()
            .with_markdown(|conversion: &Conversion| format!("{:?}", conversion.source())),
    );
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc.bytes(vec![0; 3]).markdown().await.unwrap();

    assert_eq!(markdown, "Bytes(3)");
}

#[laravel::test(app = common::create)]
async fn builds_the_document_from_the_conversion(app: Application) {
    app.swap(Anydoc::fake().with_document(|conversion: &Conversion| {
        document_with_note(&format!("{:?}", conversion.format()))
    }));
    let anydoc = app.resolve::<Anydoc>().await;

    let document = anydoc
        .bytes(b"a,b".to_vec())
        .format(Format::Csv)
        .document()
        .await
        .unwrap();

    assert_eq!(document.notes[0].id, "Some(Csv)");
}

#[laravel::test(app = common::create_with_a_size_limit)]
async fn bytes_at_the_size_limit_convert(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    anydoc.bytes(vec![0; 100]).markdown().await.unwrap();

    assert_eq!(
        anydoc.converted()[0].source(),
        &ConversionSource::Bytes(100)
    );
}

#[laravel::test(app = common::create_with_a_size_limit)]
async fn bytes_over_the_size_limit_fail_without_a_record(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    let error = anydoc.bytes(vec![0; 101]).markdown().await.unwrap_err();

    assert!(matches!(
        error.downcast_ref::<Error>(),
        Some(Error::TooLarge { limit: 100 })
    ));
    assert!(anydoc.converted().is_empty());
}

#[laravel::test(app = common::create)]
#[should_panic(expected = "Anydoc is not faked")]
async fn converted_panics_on_a_real_anydoc(app: Application) {
    app.resolve::<Anydoc>().await.converted();
}

#[laravel::test(app = common::create)]
async fn lists_the_conversions_in_order(app: Application) {
    let anydoc = fake_with_two_conversions(&app).await;

    let outputs: Vec<_> = anydoc.converted().iter().map(Conversion::output).collect();

    assert_eq!(outputs, [Output::Markdown, Output::Document]);
}

#[laravel::test(app = common::create)]
async fn records_a_disk_file_without_building_the_disk(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    anydoc
        .disk("s3")
        .unwrap()
        .file("reports/report.docx")
        .markdown()
        .await
        .unwrap();

    assert_eq!(
        anydoc.converted()[0].source(),
        &ConversionSource::Disk {
            disk: String::from("s3"),
            path: String::from("reports/report.docx"),
        }
    );
}

#[laravel::test(app = common::create)]
async fn records_a_file_on_the_default_disk(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    anydoc
        .default_disk()
        .unwrap()
        .file("report.docx")
        .markdown()
        .await
        .unwrap();

    assert_eq!(
        anydoc.converted()[0].source(),
        &ConversionSource::Disk {
            disk: String::from("local"),
            path: String::from("report.docx"),
        }
    );
}

#[laravel::test(app = common::create)]
async fn records_a_markdown_conversion_without_reading_the_file(app: Application) {
    app.swap(Anydoc::fake());
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc
        .file("storage/app/missing.docx")
        .markdown()
        .await
        .unwrap();

    assert_eq!(markdown, "");
    let converted = anydoc.converted();
    assert_eq!(converted.len(), 1);
    assert_eq!(
        converted[0].source(),
        &ConversionSource::Path(PathBuf::from("storage/app/missing.docx"))
    );
    assert_eq!(converted[0].format(), None);
    assert_eq!(converted[0].output(), Output::Markdown);
    assert!(!converted[0].ocr());
}

fn create_with_routes() -> Application {
    configure_routes().create()
}

#[laravel::test(app = create_with_routes)]
async fn records_an_upload_through_a_route(app: Application) {
    let anydoc = app.swap(Anydoc::fake().with_markdown("# Report"));

    let response = app
        .post("/convert")
        .attach(
            "document",
            Attachment::from_data(vec![0; 10], "report.docx"),
        )
        .await;

    response.assert_ok();
    assert_eq!(response.text(), "# Report");
    anydoc.assert_converted_where(|conversion| {
        conversion.source() == &ConversionSource::Upload(String::from("report.docx"))
    });
}

#[laravel::test(app = common::create)]
async fn records_ocr_without_sending_a_request(app: Application) {
    let http = laravel::http::client::fake().prevent_stray_requests();
    app.swap(Anydoc::fake().with_markdown("scanned"));
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc.file("scan.pdf").ocr().markdown().await.unwrap();

    assert_eq!(markdown, "scanned");
    let conversion = &anydoc.converted()[0];
    assert!(conversion.ocr());
    assert_eq!(conversion.output(), Output::Markdown);
    http.assert_nothing_sent();
}

#[laravel::test(app = common::create)]
async fn returns_markdown_from_an_owned_string(app: Application) {
    app.swap(Anydoc::fake().with_markdown(String::from("# Owned")));
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc.file("report.docx").markdown().await.unwrap();

    assert_eq!(markdown, "# Owned");
}

#[laravel::test(app = common::create)]
async fn returns_the_document_it_was_given(app: Application) {
    app.swap(Anydoc::fake().with_document(document_with_note("given")));
    let anydoc = app.resolve::<Anydoc>().await;

    let document = anydoc.file("slides.pptx").document().await.unwrap();

    assert_eq!(document.notes[0].id, "given");
    assert_eq!(anydoc.converted()[0].output(), Output::Document);
}

#[laravel::test(app = common::create)]
async fn returns_the_markdown_it_was_given(app: Application) {
    app.swap(Anydoc::fake().with_markdown("# Report"));
    let anydoc = app.resolve::<Anydoc>().await;

    let markdown = anydoc.bytes(b"%PDF".to_vec()).markdown().await.unwrap();

    assert_eq!(markdown, "# Report");
}

#[laravel::test(app = common::create)]
async fn the_assertions_pass_when_they_match(app: Application) {
    let anydoc = fake_with_two_conversions(&app).await;

    anydoc
        .assert_converted_where(is_csv)
        .assert_converted_times(2)
        .assert_not_converted_where(is_ocr);
}
