mod common;

use std::time::Duration;

use laravel::testing::prelude::*;
use laravel_anydoc::AnydocConfig;

#[laravel::test(app = common::create)]
async fn the_configuration_has_defaults(app: Application) {
    let config = app.config().section::<AnydocConfig>();

    assert_eq!(config.firecrawl_api_key, None);
    assert_eq!(config.firecrawl_api_url, "https://api.firecrawl.dev");
    assert_eq!(config.firecrawl_timeout, Duration::from_secs(300));
    assert_eq!(config.max_file_size, None);
}

fn create_with_environment() -> Application {
    common::configure()
        .with_envs([
            ("ANYDOC_FIRECRAWL_API_KEY", "fc-secret"),
            ("ANYDOC_FIRECRAWL_API_URL", "https://firecrawl.test"),
            ("ANYDOC_FIRECRAWL_TIMEOUT", "30"),
            ("ANYDOC_MAX_FILE_SIZE", "1024"),
        ])
        .create()
}

#[laravel::test(app = create_with_environment)]
async fn the_configuration_reads_the_environment(app: Application) {
    let config = app.config().section::<AnydocConfig>();

    assert_eq!(config.firecrawl_api_key.as_deref(), Some("fc-secret"));
    assert_eq!(config.firecrawl_api_url, "https://firecrawl.test");
    assert_eq!(config.firecrawl_timeout, Duration::from_secs(30));
    assert_eq!(config.max_file_size, Some(1024));
}

fn create_with_overrides() -> Application {
    common::configure()
        .with_envs([("ANYDOC_MAX_FILE_SIZE", "1024")])
        .with_config(|config, _| {
            config.section_mut::<AnydocConfig>().max_file_size = Some(2048);
        })
        .create()
}

#[laravel::test(app = create_with_overrides)]
async fn the_application_can_override_the_configuration(app: Application) {
    let config = app.config().section::<AnydocConfig>();

    assert_eq!(config.max_file_size, Some(2048));
}

#[laravel::test(app = create_with_environment)]
async fn the_debug_output_redacts_the_api_key(app: Application) {
    let debug = format!("{:?}", app.config().section::<AnydocConfig>());

    assert!(!debug.contains("fc-secret"), "{debug}");
    assert!(debug.contains("[redacted]"), "{debug}");
    assert!(debug.contains("https://firecrawl.test"), "{debug}");
}
