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

#[allow(dead_code)]
pub fn create() -> Application {
    configure().create()
}

#[allow(dead_code)]
pub fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[allow(dead_code)]
pub fn read_fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixture(name)).unwrap()
}

/// An application whose `ANYDOC_MAX_FILE_SIZE` is 100 bytes.
#[allow(dead_code)]
pub fn create_with_a_size_limit() -> Application {
    configure().with_env("ANYDOC_MAX_FILE_SIZE", "100").create()
}
