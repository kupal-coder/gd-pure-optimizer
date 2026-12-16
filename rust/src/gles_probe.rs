//! Isolated GLES 2 textured-quad probe. NOT safe to call in GD's shared context.
//! The caller must supply a current, exclusively owned GLES context, complete
//! framebuffer, viewport, texture, and suitable blending/sampling state. This code
//! intentionally does not preserve any GL state and never performs presentation.
//! It is a backend experiment, not a hook or replacement renderer.
use std::ffi::{c_char, c_void};
use std::ptr;

const VERTEX_SHADER: u32 = 0x8b31;
const FRAGMENT_SHADER: u32 = 0x8b30;
const COMPILE_STATUS: u32 = 0x8b81;
const LINK_STATUS: u32 = 0x8b82;
const ARRAY_BUFFER: u32 = 0x8892;
const STREAM_DRAW: u32 = 0x88e0;
const FLOAT: u32 = 0x1406;
const TEXTURE0: u32 = 0x84c0;
const TEXTURE_2D: u32 = 0x0de1;
const TRIANGLE_STRIP: u32 = 0x0005;
const TRIANGLES: u32 = 0x0004;
const VS: &[u8] = b"attribute vec2 a_pos; attribute vec2 a_uv; varying vec2 v_uv; void main(){v_uv=a_uv; gl_Position=vec4(a_pos,0.0,1.0);}\0";
const FS: &[u8] = b"precision mediump float; varying vec2 v_uv; uniform sampler2D u_texture; void main(){gl_FragColor=texture2D(u_texture,v_uv);}\0";

#[cfg_attr(target_os = "android", link(name = "GLESv2"))]
extern "C" {
    fn glCreateShader(kind: u32) -> u32;
    fn glShaderSource(shader: u32, count: i32, strings: *const *const c_char, lengths: *const i32);
    fn glCompileShader(shader: u32);
    fn glGetShaderiv(shader: u32, pname: u32, value: *mut i32);
    fn glDeleteShader(shader: u32);
    fn glCreateProgram() -> u32;
    fn glAttachShader(program: u32, shader: u32);
    fn glBindAttribLocation(program: u32, index: u32, name: *const c_char);
    fn glLinkProgram(program: u32);
    fn glGetProgramiv(program: u32, pname: u32, value: *mut i32);
    fn glGetUniformLocation(program: u32, name: *const c_char) -> i32;
    fn glDeleteProgram(program: u32);
    fn glGenBuffers(count: i32, buffers: *mut u32);
    fn glDeleteBuffers(count: i32, buffers: *const u32);
    fn glBindBuffer(target: u32, buffer: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glUseProgram(program: u32);
    fn glActiveTexture(texture: u32);
    fn glBindTexture(target: u32, texture: u32);
    fn glUniform1i(location: i32, value: i32);
    fn glEnableVertexAttribArray(index: u32);
    fn glVertexAttribPointer(index: u32, size: i32, kind: u32, normalized: u8, stride: i32, offset: *const c_void);
    fn glDrawArrays(mode: u32, first: i32, count: i32);
}

/// The caller must keep the same context current on the same thread for the
/// entire lifetime, and explicitly call destroy before the context is destroyed.
pub struct Probe { program: u32, buffer: u32, sampler: i32 }

unsafe fn compile(kind: u32, source: &[u8]) -> Option<u32> {
    let shader = glCreateShader(kind);
    if shader == 0 { return None; }
    let text = source.as_ptr().cast::<c_char>();
    glShaderSource(shader, 1, &text, ptr::null());
    glCompileShader(shader);
    let mut ok = 0;
    glGetShaderiv(shader, COMPILE_STATUS, &mut ok);
    if ok == 0 { glDeleteShader(shader); None } else { Some(shader) }
}

impl Probe {
    /// # Safety
    /// A valid, exclusively owned GLES 2+ context must be current on this thread.
    pub unsafe fn new() -> Option<Self> {
        let vs = compile(VERTEX_SHADER, VS)?;
        let fs = match compile(FRAGMENT_SHADER, FS) {
            Some(s) => s,
            None => { glDeleteShader(vs); return None; }
        };
        let program = glCreateProgram();
        if program == 0 { glDeleteShader(vs); glDeleteShader(fs); return None; }
        glAttachShader(program, vs); glAttachShader(program, fs);
        glBindAttribLocation(program, 0, b"a_pos\0".as_ptr().cast());
        glBindAttribLocation(program, 1, b"a_uv\0".as_ptr().cast());
        glLinkProgram(program);
        glDeleteShader(vs); glDeleteShader(fs);
        let mut linked = 0;
        glGetProgramiv(program, LINK_STATUS, &mut linked);
        if linked == 0 { glDeleteProgram(program); return None; }
        let sampler = glGetUniformLocation(program, b"u_texture\0".as_ptr().cast());
        if sampler < 0 { glDeleteProgram(program); return None; }
        let mut buffer = 0;
        glGenBuffers(1, &mut buffer);
        if buffer == 0 { glDeleteProgram(program); return None; }
        Some(Self { program, buffer, sampler })
    }

    /// Draws four vertices in triangle-strip order; each vertex is [clip_x,
    /// clip_y, u, v]. Zero texture or non-finite coordinates are rejected before
    /// modifying GL state. A successful return only means submission was attempted;
    /// GL driver errors and asynchronous context loss cannot be ruled out.
    /// # Safety
    /// The original context must be current and exclusive. The caller must own a
    /// valid texture name and configure all other state and framebuffer itself.
    pub unsafe fn draw(&self, texture: u32, vertices: &[f32; 16]) -> bool {
        self.submit(texture, vertices, TRIANGLE_STRIP)
    }

    /// Submit one or more quads represented as six triangle vertices each.
    /// The caller retains painter order. All vertices share one texture and
    /// every other GLES state; this is not a general-purpose GD batch.
    /// # Safety
    /// The same exclusive-context and texture requirements as `draw` apply.
    pub unsafe fn draw_quads(&self, texture: u32, vertices: &[f32]) -> bool {
        if vertices.is_empty() || vertices.len() % 24 != 0 { return false; }
        self.submit(texture, vertices, TRIANGLES)
    }

    unsafe fn submit(&self, texture: u32, vertices: &[f32], mode: u32) -> bool {
        if texture == 0 || vertices.iter().any(|v| !v.is_finite()) { return false; }
        let Some(bytes) = vertices.len().checked_mul(std::mem::size_of::<f32>()) else { return false; };
        if bytes > isize::MAX as usize || vertices.len() / 4 > i32::MAX as usize { return false; }
        glUseProgram(self.program);
        glActiveTexture(TEXTURE0); glBindTexture(TEXTURE_2D, texture);
        glUniform1i(self.sampler, 0);
        glBindBuffer(ARRAY_BUFFER, self.buffer);
        glBufferData(ARRAY_BUFFER, bytes as isize, vertices.as_ptr().cast(), STREAM_DRAW);
        glEnableVertexAttribArray(0); glEnableVertexAttribArray(1);
        glVertexAttribPointer(0, 2, FLOAT, 0, 16, ptr::null());
        glVertexAttribPointer(1, 2, FLOAT, 0, 16, 8usize as *const c_void);
        glDrawArrays(mode, 0, (vertices.len() / 4) as i32);
        true
    }

    /// # Safety
    /// The original, still-live context must be current and exclusive.
    pub unsafe fn destroy(self) {
        glDeleteBuffers(1, &self.buffer);
        glDeleteProgram(self.program);
    }
}
