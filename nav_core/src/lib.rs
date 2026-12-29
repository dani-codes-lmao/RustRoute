mod engine;

pub use engine::{EngineFrame, NavigationEngine};

uniffi::include_scaffolding!("nav_core");

pub fn create_engine() -> std::sync::Arc<NavigationEngine> {
    std::sync::Arc::new(NavigationEngine::new())
}
