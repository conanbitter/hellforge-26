use std::num::NonZeroU32;

use anyhow::{Context, Error, bail};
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

use super::{color::Color, geometry::FRect, image::Image};

pub struct Graphics {
    gl: glow::Context,
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,
    vao: NativeVertexArray,
    program: glow::Program,
    frame: glow::NativeTexture,
    rect_loc: glow::NativeUniformLocation,
    vsync: bool,
}

impl Graphics {
    pub fn new(
        window_attributes: WindowAttributes,
        event_loop: &ActiveEventLoop,
        frame_width: u32,
        frame_height: u32,
        border_color: Color,
        vsync: bool,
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

        if vsync {
            let _ = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::new(1).unwrap()));
        } else {
            let _ = surface.set_swap_interval(&context, SwapInterval::DontWait);
        }

        let gl = unsafe { glow::Context::from_loader_function_cstr(|s| gl_display.get_proc_address(s) as *const _) };

        let (br, bg, bb, _) = border_color.to_rgba();
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            gl.clear_color(br, bg, bb, 1.0);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        };

        let vao = unsafe {
            let vao = gl.create_vertex_array().map_err(Error::msg)?;
            gl.bind_vertex_array(Some(vao));
            vao
        };

        let frame = unsafe {
            let tex = gl.create_texture().map_err(Error::msg)?;
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                frame_width as i32,
                frame_height as i32,
                0,
                glow::BGRA,
                glow::UNSIGNED_SHORT_1_5_5_5_REV,
                glow::PixelUnpackData::Slice(None),
            );

            tex
        };

        let (program, rect_loc) = unsafe { compile_program(&gl, VERTEX_SHADER, FRAGMENT_SHADER)? };

        Ok((
            window,
            Graphics {
                gl,
                surface,
                context,
                vao,
                program,
                frame,
                rect_loc,
                vsync,
            },
        ))
    }

    pub fn finish(&self) {
        unsafe {
            self.gl.delete_texture(self.frame);
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_program(self.program);
        }
    }

    pub fn resize(&self, width: u32, height: u32, frame_rect: FRect) {
        self.surface.resize(
            &self.context,
            NonZeroU32::new(width).unwrap(),
            NonZeroU32::new(height).unwrap(),
        );
        unsafe {
            self.gl.viewport(0, 0, width as i32, height as i32);
            self.gl.use_program(Some(self.program));
            self.gl.uniform_4_f32(
                Some(&self.rect_loc),
                frame_rect.width,
                frame_rect.height,
                frame_rect.x,
                frame_rect.y,
            );
        }
    }

    pub fn update(&self, source: &Image) {
        unsafe {
            self.gl.clear(glow::COLOR_BUFFER_BIT);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.frame));
            self.gl.tex_sub_image_2d(
                glow::TEXTURE_2D,
                0,
                0,
                0,
                source.width() as i32,
                source.height() as i32,
                glow::BGRA,
                glow::UNSIGNED_SHORT_1_5_5_5_REV,
                glow::PixelUnpackData::Slice(Some(source.raw_data())),
            );
            self.gl.use_program(Some(self.program));
            self.gl.draw_arrays(glow::TRIANGLES, 0, 6);
        }
    }

    pub fn present(&self) -> anyhow::Result<()> {
        self.surface.swap_buffers(&self.context)?;
        Ok(())
    }

    #[inline]
    pub fn vsync(&self) -> bool {
        self.vsync
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        let _ = self.surface.set_swap_interval(
            &self.context,
            if vsync {
                SwapInterval::Wait(NonZeroU32::new(1).unwrap())
            } else {
                SwapInterval::DontWait
            },
        );
        self.vsync = vsync;
    }

    pub fn toggle_vsync(&mut self) {
        self.set_vsync(!self.vsync);
    }
}

unsafe fn compile_shader(gl: &glow::Context, code: &str, shader_type: u32) -> anyhow::Result<glow::Shader> {
    unsafe {
        let shader = gl
            .create_shader(shader_type)
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        gl.shader_source(shader, code);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            bail!(gl.get_shader_info_log(shader))
        }

        Ok(shader)
    }
}

unsafe fn compile_program(
    gl: &glow::Context,
    vertex_code: &str,
    fragment_code: &str,
) -> anyhow::Result<(glow::Program, glow::NativeUniformLocation)> {
    unsafe {
        let vertex_shader = compile_shader(gl, vertex_code, glow::VERTEX_SHADER)?;
        let fragment_shader = compile_shader(gl, fragment_code, glow::FRAGMENT_SHADER)?;

        let program = gl.create_program().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        gl.attach_shader(program, vertex_shader);
        gl.attach_shader(program, fragment_shader);
        gl.link_program(program);

        if !gl.get_program_link_status(program) {
            bail!(gl.get_program_info_log(program));
        }

        let tex_loc = gl.get_uniform_location(program, "tex");
        gl.uniform_1_i32(tex_loc.as_ref(), 0);

        let rect_loc = gl
            .get_uniform_location(program, "rect")
            .context("Uniform \"rect\" not found.")?;

        gl.detach_shader(program, vertex_shader);
        gl.delete_shader(vertex_shader);
        gl.detach_shader(program, fragment_shader);
        gl.delete_shader(fragment_shader);

        Ok((program, rect_loc))
    }
}

const VERTEX_SHADER: &str = r"
#version 150

const vec4 verts[6] = vec4[6](
    vec4(-1.0, -1.0, 0.0, 1.0),
    vec4(-1.0,  1.0, 0.0, 0.0),
    vec4( 1.0,  1.0, 1.0, 0.0),
    vec4(-1.0, -1.0, 0.0, 1.0),
    vec4( 1.0,  1.0, 1.0, 0.0),
    vec4( 1.0, -1.0, 1.0, 1.0)
);

uniform vec4 rect;

out vec2 fragUV;

void main() {
    vec2 vert = verts[gl_VertexID].xy;
    gl_Position = vec4(vert.x*rect.x+rect.z, vert.y*rect.y+rect.w, 0.0, 1.0);
    fragUV = verts[gl_VertexID].pq;
}
";

const FRAGMENT_SHADER: &str = r"
#version 150

uniform sampler2D tex;

in vec2 fragUV;

out vec4 outputColor;

void main() {
    outputColor = vec4(texture(tex, fragUV).rgb, 1.0);
}
";
