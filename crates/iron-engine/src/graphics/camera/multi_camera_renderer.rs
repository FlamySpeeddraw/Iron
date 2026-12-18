use crate::{EngineResult, RenderContext, Viewport};

use super::{Camera, CameraClearMode, CameraView};

#[derive(Debug, Default)]
pub struct MultiCameraRenderer {
    order: Vec<usize>,
}

impl MultiCameraRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn render<C, F>(
        &mut self,
        ctx: &mut RenderContext<'_>,
        views: &mut [CameraView<C>],
        mut render: F,
    ) -> EngineResult<()>
    where
        F: FnMut(&mut RenderContext<'_>, &mut C, Viewport) -> EngineResult<()>,
    {
        let (width, height) = ctx.render_target_size()?;

        if width <= 0 || height <= 0 {
            return Ok(());
        }

        self.order.clear();

        self.order.extend(
            views
                .iter()
                .enumerate()
                .filter(|(_, view)| view.is_enabled())
                .map(|(index, _)| index),
        );

        self.order
            .sort_unstable_by_key(|&index| (views[index].order(), index));

        let previous_state = ctx.render_state();
        let previous_color = ctx.clear_color();

        let result = (|| {
            for &index in &self.order {
                let view = &mut views[index];

                let Some(viewport) = view.layout().resolve(width, height) else {
                    continue;
                };

                let clear_mode = view.clear_mode();

                ctx.set_render_state(previous_state);

                ctx.set_clear_color(
                    previous_color[0],
                    previous_color[1],
                    previous_color[2],
                    previous_color[3],
                );

                ctx.with_viewport(viewport, |ctx| {
                    Self::clear(ctx, clear_mode);

                    render(ctx, view.camera_mut(), viewport)
                })?;
            }

            Ok(())
        })();

        ctx.set_render_state(previous_state);

        ctx.set_clear_color(
            previous_color[0],
            previous_color[1],
            previous_color[2],
            previous_color[3],
        );

        result
    }

    pub fn render_cameras<F>(
        &mut self,
        ctx: &mut RenderContext<'_>,
        views: &mut [CameraView],
        mut render: F,
    ) -> EngineResult<()>
    where
        F: FnMut(&mut RenderContext<'_>, &Camera) -> EngineResult<()>,
    {
        self.render(ctx, views, |ctx, camera: &mut Camera, viewport| {
            camera.set_aspect_ratio(viewport.aspect_ratio());

            render(ctx, camera)
        })
    }

    fn clear(ctx: &mut RenderContext<'_>, mode: CameraClearMode) {
        match mode {
            CameraClearMode::None => {}

            CameraClearMode::Default => {
                ctx.clear();
            }

            CameraClearMode::ColorDepth(color) => {
                ctx.set_clear_color(color[0], color[1], color[2], color[3]);

                ctx.clear();
            }
        }
    }
}
