# Converting documents

- [Local files](#local-files)
- [Formats](#formats)
- [Markdown and documents](#markdown-and-documents)
- [Errors](#errors)

## Local files

`anydoc.file(path)` converts a file on the local disk. It takes a `&str`, `String`, `&Path`, or `PathBuf`. A relative path resolves against the application's base path, as it does for `laravel::http::File`, and an absolute path is used as it is:

```rust
use std::path::PathBuf;

use laravel::prelude::*;
use laravel_anydoc::Anydoc;

pub async fn convert(anydoc: Inject<Anydoc>, path: PathBuf) -> laravel::Result<(String, String)> {
    let report = anydoc.file("storage/app/report.docx").markdown().await?;
    let other = anydoc.file(path).markdown().await?;

    Ok((report, other))
}
```

Conversion runs on Laravel's blocking thread pool, so it doesn't block the async runtime. It shares the application's context, so call it while the application handles a request, runs a command, or processes a job.

## Formats

Without a format, the package detects it from the file's content, then from its extension. Most formats carry a signature, so a `.docx` file with the wrong extension still converts. CSV has no signature, so a CSV file needs the `.csv` extension or a format named with `.format()`:

```rust
use laravel::prelude::*;
use laravel_anydoc::Anydoc;
use laravel_anydoc::anydoc::Format;

pub async fn export(anydoc: Inject<Anydoc>) -> laravel::Result<String> {
    anydoc
        .file("storage/app/export.txt")
        .format(Format::Csv)
        .markdown()
        .await
}
```

To detect a format yourself, call `Format::from_bytes`, `Format::from_extension`, or `Format::from_path`.

## Markdown and documents

`.markdown()` returns GitHub-Flavored Markdown as a `String`. `.document()` returns anydoc's `Document` model, with the content's blocks, notes, and assets:

```rust
use laravel::prelude::*;
use laravel_anydoc::Anydoc;
use laravel_anydoc::anydoc::model::Document;

pub async fn slides(anydoc: Inject<Anydoc>) -> laravel::Result<usize> {
    let document: Document = anydoc.file("storage/app/slides.pptx").document().await?;

    Ok(document.blocks.len())
}
```

PDFs convert to Markdown only: they have no document model, so `.document()` fails for them.

## Errors

A document that can't be converted fails with `laravel_anydoc::Error::Convert`, which responds with `422 Unprocessable Content`. It wraps anydoc's `ConvertError`, which says why: an unsupported or unknown format, a PDF that needs OCR, or a document that is malformed, encrypted, over one of anydoc's resource limits, or missing a part. Errors reading the file, such as a missing file, pass through unchanged.

Reach the error with `downcast_ref`:

```rust
use laravel::prelude::*;
use laravel_anydoc::anydoc::ConvertError;
use laravel_anydoc::{Anydoc, Error};

pub async fn import(anydoc: Inject<Anydoc>) -> laravel::Result<String> {
    let error = match anydoc.file("storage/app/contract.docx").markdown().await {
        Ok(markdown) => return Ok(markdown),
        Err(error) => error,
    };

    match error.downcast_ref::<Error>() {
        Some(Error::Convert(ConvertError::Encrypted)) => Ok(String::from("The contract is encrypted.")),
        _ => Err(error),
    }
}
```
