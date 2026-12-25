use engine::{
    EngineError, EngineResult, GraphicsApi, RenderGraphError, ResourceId, ShaderStorageBufferId,
    ShaderStorageBufferResource, TextureId, TextureResource,
    backend::{BackendError, BackendResult},
};
use std::any::TypeId;

#[test]
fn backend_and_engine_errors_are_interchangeable() {
    fn propagate() -> EngineResult<()> {
        Err(RenderGraphError::InvalidName)?
    }
    let result: BackendResult<()> = propagate();
    let BackendError(message) = result.unwrap_err();
    assert_eq!(message, RenderGraphError::InvalidName.to_string());
    let error: EngineError = BackendError(message.clone());
    assert_eq!(error.message(), message);
    assert_eq!(error, EngineError::new(message));
    fn require_error<T: std::error::Error + Send + Sync + 'static>() {}
    require_error::<EngineError>();
}

#[test]
fn resource_tags_are_public_and_distinct() {
    fn resource<T: Copy + Eq + std::hash::Hash + Send + Sync + 'static>() -> TypeId {
        TypeId::of::<T>()
    }
    assert_eq!(
        resource::<TextureId>(),
        resource::<ResourceId<TextureResource>>()
    );
    assert_eq!(
        resource::<ShaderStorageBufferId>(),
        resource::<ResourceId<ShaderStorageBufferResource>>()
    );
    assert_ne!(resource::<TextureId>(), resource::<ShaderStorageBufferId>());
    let _: fn(TextureId) -> u64 = TextureId::generation;
    let _: fn(ShaderStorageBufferId) -> u64 = ShaderStorageBufferId::index;
}

#[test]
fn backend_selection_matches_compiled_support() {
    let api: engine::backend::GraphicsApi = GraphicsApi::Vulkan;
    let support = api.platform_support();
    assert_eq!(support.compiled, cfg!(feature = "vulkan"));
    assert_eq!(
        api.require().is_ok(),
        support.compiled && !support.window_systems.is_empty()
    );
}

#[cfg(feature = "vulkan")]
#[test]
fn application_signatures_accept_existing_handlers() {
    use engine::{Engine, RendererBackend, Window, WindowConfig, WindowHandler, WindowId};
    struct Handler;
    impl WindowHandler for Handler {
        fn on_render(&mut self, _: &mut Window, _: f32) -> EngineResult<()> {
            Ok(())
        }
        fn on_destroy(&mut self, _: &mut Window) {}
    }
    type Callback = fn(&mut dyn RendererBackend, f32) -> BackendResult<bool>;
    let _: fn(&mut Engine, GraphicsApi, WindowConfig, Callback) -> EngineResult<WindowId> =
        Engine::create_backend_window::<Callback>;
    let _: fn(&mut Engine, WindowConfig, Handler) -> EngineResult<WindowId> =
        Engine::create_window::<Handler>;
    let _: fn(&Window) -> WindowId = Window::id;
    let _: fn(&mut Engine, WindowId) -> bool = Engine::close_window;
    fn require_backend<
        T: engine::GraphicsBackend + engine::GraphicsResourceBackend + RendererBackend,
    >() {
    }
    require_backend::<engine::backend::VulkanBackend>();
}
