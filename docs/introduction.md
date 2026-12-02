---
title: "Introduction"
description: "Laravel Anydoc Rust converts Word, PowerPoint, Excel, OpenDocument, RTF, EPUB, CSV, and PDF files to Markdown from Laravel Rust."
weight: 1
---

Laravel Anydoc Rust converts Word, PowerPoint, Excel, OpenDocument, RTF, EPUB, CSV, and PDF files to GitHub-Flavored Markdown, or to [anydoc](https://github.com/firecrawl/anydoc)'s document model, from [Laravel Rust](https://laravel.com/rust). It reads local files, uploads, bytes, and files on storage disks, and sends scanned PDFs to [Firecrawl](https://firecrawl.dev) for OCR when you ask it to.

## Quick start

After [installing the package](installation), receive `Anydoc` with `Inject<Anydoc>` and convert a file:

```rust
use laravel::prelude::*;
use laravel_anydoc::Anydoc;

pub async fn show(anydoc: Inject<Anydoc>) -> laravel::Result<String> {
    anydoc.file("storage/app/report.docx").markdown().await
}
```

## Supported formats

| Format | Extensions |
| --- | --- |
| CSV | `.csv` |
| EPUB | `.epub` |
| Excel | `.xls`, `.xlsb`, `.xlsm`, `.xlsx` |
| OpenDocument | `.odp`, `.ods`, `.odt` |
| PDF | `.pdf` |
| PowerPoint | `.pot`, `.pps`, `.ppsm`, `.ppsx`, `.ppt`, `.pptm`, `.pptx` |
| Rich Text Format | `.rtf` |
| Word | `.doc`, `.docm`, `.docx` |

## Next steps

- [Converting documents](basic-usage/converting-documents) covers local files, uploads, and bytes.
- [Storage disks](basic-usage/storage-disks) converts files on the application's filesystem disks, such as S3.
- [Formats and output](basic-usage/formats-and-output) explains format detection and anydoc's document model.
- [Handling errors](basic-usage/handling-errors) explains why a conversion fails and how to respond.
- [Testing](basic-usage/testing) swaps a fake `Anydoc` into application tests.
- [OCR](advanced-usage/ocr) sends scanned PDFs to Firecrawl.
- [Configuration](configuration) lists the Firecrawl settings and the size limit.
