use std::num::NonZeroU32;

use anyhow::{Context, Error};
use glow::{HasContext, NativeVertexArray};
use glutin::{
    config::{ConfigTemplateBuilder, GlConfig},
    context::{ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext},
    display::{GetGlDisplay, GlDisplay},
    surface::{GlSurface, Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface},
};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use winit::{
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

pub struct Graphics {
    gl: glow::Context,
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,
    vao: NativeVertexArray,
}

impl Graphics {
    pub fn new(
        window_attributes: WindowAttributes,
        event_loop: &ActiveEventLoop,
    ) -> anyhow::Result<(Window, Graphics)> {
        let template = ConfigTemplateBuilder::new();
        let display_builder = DisplayBuilder::new().with_window_attributes(Some(window_attributes));
        let (mut window, gl_config) = display_builder
            .build(event_loop, template, |configs| {
                configs
                    .reduce(|accum, config| {
                        if config.num_samples() > accum.num_samples() {
                            config
                        } else {
                            accum
                        }
                    })
                    .unwrap()
            })
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;

        let window = window.take().context("Window was not created")?;

        let raw_window_handle = window.window_handle().context("Failed to get window handle")?.as_raw();

        let gl_display = gl_config.display();
        let context_attrs = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(glutin::context::Version::new(3, 2))))
            .build(Some(raw_window_handle));

        let not_current_context = unsafe { gl_display.create_context(&gl_config, &context_attrs)? };

        let attrs = window.build_surface_attributes(SurfaceAttributesBuilder::new())?;

        let surface = unsafe { gl_display.create_window_surface(&gl_config, &attrs)? };

        let context = not_current_context.make_current(&surface)?;

        let _ = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::new(1).unwrap()));

        let gl = unsafe { glow::Context::from_loader_function_cstr(|s| gl_display.get_proc_address(s) as *const _) };

        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
        };

        let vao = unsafe {
            let vao = gl.create_vertex_array().map_err(Error::msg)?;
            gl.bind_vertex_array(Some(vao));
            vao
        };

        Ok((
            window,
            Graphics {
                gl,
                surface,
                context,
                vao,
            },
        ))
    }

    pub fn finish(&self) {
        unsafe {
            self.gl.delete_vertex_array(self.vao);
        }
    }

    pub fn resize(&self, width: u32, height: u32) {
        self.surface.resize(
            &self.context,
            NonZeroU32::new(width).unwrap(),
            NonZeroU32::new(height).unwrap(),
        );
        unsafe {
            self.gl.viewport(0, 0, width as i32, height as i32);
        }
    }

    pub fn update(&self) {
        unsafe {
            self.gl.clear_color(0.1, 0.4, 0.5, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
        }
    }

    pub fn present(&self) -> anyhow::Result<()> {
        self.surface.swap_buffers(&self.context)?;
        Ok(())
    }
}
