# laravel-anydoc

Convert Word, PowerPoint, Excel, OpenDocument, RTF, EPUB, CSV, and PDF files to GitHub-Flavored Markdown, or to [anydoc](https://github.com/firecrawl/anydoc)'s document model, from [Laravel Rust](https://laravel.com/rust).

## Requirements

- Laravel Rust 0.1.
- Rust 1.99+.

## Installation

Add the crate:

```shell
cargo add laravel-anydoc
```

Then register its service provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(laravel_anydoc::AnydocServiceProvider);
    })
}
```

## Usage

The provider registers `Anydoc` as a singleton. Receive it with `Inject<Anydoc>` and convert a file:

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

## Documentation

- [Configuration](docs/configuration.md)
- [Converting documents](docs/converting.md)

## Versioning

Releases stay at 0.x while Laravel Rust is in beta. Until the framework reaches 1.0, its minor releases may break its API and its patch releases never do, so each Laravel Rust minor gets a new minor of this package.

## License

MIT. See [LICENSE.md](LICENSE.md).
