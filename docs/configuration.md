# Configuration

The package reads its settings from environment variables:

| Variable | Field | Default | Means |
| --- | --- | --- | --- |
| `ANYDOC_FIRECRAWL_API_KEY` | `firecrawl_api_key` | None | The Firecrawl API key. Firecrawl also accepts requests without one, at lower limits. |
| `ANYDOC_FIRECRAWL_API_URL` | `firecrawl_api_url` | `https://api.firecrawl.dev` | The Firecrawl API's base URL. |
| `ANYDOC_FIRECRAWL_TIMEOUT` | `firecrawl_timeout` | `300` | How many seconds one request to Firecrawl may take. |
| `ANYDOC_MAX_FILE_SIZE` | `max_file_size` | None | The largest document to convert, in bytes. |

Conversion doesn't use these settings yet: the size limit and OCR with Firecrawl come in later releases.

## Overriding settings in code

The variables fill the fields of the `AnydocConfig` section. To set a field in code instead, change the section in your application's `with_config`, which runs after the package's defaults:

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_anydoc::AnydocConfig;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(laravel_anydoc::AnydocServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<AnydocConfig>().max_file_size = Some(20 * 1024 * 1024);
        })
}
```

The section's `Debug` output never includes the API key, so logging it is safe.
