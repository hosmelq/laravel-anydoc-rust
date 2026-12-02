use std::path::PathBuf;

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_anydoc::AnydocServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(AnydocServiceProvider);
        })
}

pub fn create() -> Application {
    configure().create()
}

#[allow(dead_code)]
pub fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}
