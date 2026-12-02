use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::Anydoc;

/// Registers [`AnydocConfig`](crate::AnydocConfig) and the [`Anydoc`] singleton.
///
/// Add it to your application in `src/app.rs`:
///
/// ```no_run
/// use laravel::Application;
/// use laravel::foundation::ApplicationBuilder;
///
/// fn configure() -> ApplicationBuilder {
///     Application::configure().with_providers(|providers| {
///         providers.add(laravel_anydoc::AnydocServiceProvider);
///     })
/// }
/// ```
#[derive(Debug)]
pub struct AnydocServiceProvider;

impl ServiceProvider for AnydocServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| Ok(Anydoc::new(app.config().app.base_path.clone())));
    }
}
