//! Minimal Android EGL/OpenGL ES 2.0 surface backend.
//!
//! This module owns the ANativeWindow reference, EGL objects, a GLES2 shader
//! program, and a dynamic vertex buffer. It can clear the surface or draw one
//! solid rectangle or a validated indexed DrawFrame2D batch.

use animcraft_core::drawing::Brush;
use animcraft_core::raster::{LayerId, LayerStack, RasterImageError, Rgba8};
use animcraft_core::RasterDocument;
use animcraft_renderer::renderer2d::{Color, DrawFrame2D, Vertex2D};
use animcraft_renderer::TextureData;
use jni::objects::{JByteArray, JFloatArray, JIntArray, JObject, JString};
use jni::sys::{jboolean, jfloat, jlong, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::collections::HashMap;
use std::ffi::{c_void, CString};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, ThreadId};

type EGLDisplay = *mut c_void;
type EGLConfig = *mut c_void;
type EGLSurface = *mut c_void;
type EGLContext = *mut c_void;
type EGLint = i32;
type EGLBoolean = u32;

const EGL_NONE: EGLint = 0x3038;
const EGL_RED_SIZE: EGLint = 0x3024;
const EGL_GREEN_SIZE: EGLint = 0x3023;
const EGL_BLUE_SIZE: EGLint = 0x3022;
const EGL_ALPHA_SIZE: EGLint = 0x3021;
const EGL_SURFACE_TYPE: EGLint = 0x3033;
const EGL_WINDOW_BIT: EGLint = 0x0004;
const EGL_RENDERABLE_TYPE: EGLint = 0x3040;
const EGL_OPENGL_ES2_BIT: EGLint = 0x0004;
const EGL_CONTEXT_CLIENT_VERSION: EGLint = 0x3098;
const EGL_CONTEXT_LOST: EGLint = 0x300E;

const GL_COLOR_BUFFER_BIT: u32 = 0x00004000;
const GL_BLEND: u32 = 0x0BE2;
const GL_ONE: u32 = 1;
const GL_SRC_ALPHA: u32 = 0x0302;
const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
const GL_VERTEX_SHADER: u32 = 0x8B31;
const GL_FRAGMENT_SHADER: u32 = 0x8B30;
const GL_COMPILE_STATUS: u32 = 0x8B81;
const GL_LINK_STATUS: u32 = 0x8B82;
const GL_FLOAT: u32 = 0x1406;
const GL_TRIANGLE_STRIP: u32 = 0x0005;
const GL_TRIANGLES: u32 = 0x0004;
const GL_ELEMENT_ARRAY_BUFFER: u32 = 0x8893;
const GL_DYNAMIC_DRAW: u32 = 0x88E8;
const GL_UNSIGNED_SHORT: u32 = 0x1403;
const GL_ARRAY_BUFFER: u32 = 0x8892;
const GL_STATIC_DRAW: u32 = 0x88E4;
const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_TEXTURE0: u32 = 0x84C0;
const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
const GL_TEXTURE_WRAP_S: u32 = 0x2802;
const GL_TEXTURE_WRAP_T: u32 = 0x2803;
const GL_LINEAR: i32 = 0x2601;
const GL_CLAMP_TO_EDGE: i32 = 0x812F;
const GL_RGBA: u32 = 0x1908;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_MAX_TEXTURE_SIZE: u32 = 0x0D33;
const GL_NO_ERROR: u32 = 0;

#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(
        env: *mut jni::sys::JNIEnv,
        surface: jni::sys::jobject,
    ) -> *mut c_void;
    fn ANativeWindow_release(window: *mut c_void);
    fn ANativeWindow_getWidth(window: *mut c_void) -> i32;
    fn ANativeWindow_getHeight(window: *mut c_void) -> i32;
}

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetDisplay(display_id: *mut c_void) -> EGLDisplay;
    fn eglInitialize(display: EGLDisplay, major: *mut EGLint, minor: *mut EGLint) -> EGLBoolean;
    fn eglChooseConfig(
        display: EGLDisplay,
        attributes: *const EGLint,
        configs: *mut EGLConfig,
        config_size: EGLint,
        count: *mut EGLint,
    ) -> EGLBoolean;
    fn eglCreateWindowSurface(
        display: EGLDisplay,
        config: EGLConfig,
        window: *mut c_void,
        attributes: *const EGLint,
    ) -> EGLSurface;
    fn eglCreateContext(
        display: EGLDisplay,
        config: EGLConfig,
        share: EGLContext,
        attributes: *const EGLint,
    ) -> EGLContext;
    fn eglMakeCurrent(
        display: EGLDisplay,
        draw: EGLSurface,
        read: EGLSurface,
        context: EGLContext,
    ) -> EGLBoolean;
    fn eglSwapBuffers(display: EGLDisplay, surface: EGLSurface) -> EGLBoolean;
    fn eglDestroySurface(display: EGLDisplay, surface: EGLSurface) -> EGLBoolean;
    fn eglDestroyContext(display: EGLDisplay, context: EGLContext) -> EGLBoolean;
    fn eglTerminate(display: EGLDisplay) -> EGLBoolean;
    fn eglGetError() -> EGLint;
}

#[link(name = "GLESv2")]
unsafe extern "C" {
    fn glViewport(x: i32, y: i32, width: i32, height: i32);
    fn glClearColor(red: f32, green: f32, blue: f32, alpha: f32);
    fn glClear(mask: u32);
    fn glEnable(capability: u32);
    fn glDisable(capability: u32);
    fn glBlendFuncSeparate(src_rgb: u32, dst_rgb: u32, src_alpha: u32, dst_alpha: u32);
    fn glCreateShader(kind: u32) -> u32;
    fn glShaderSource(shader: u32, count: i32, source: *const *const i8, lengths: *const i32);
    fn glCompileShader(shader: u32);
    fn glGetShaderiv(shader: u32, pname: u32, params: *mut i32);
    fn glDeleteShader(shader: u32);
    fn glCreateProgram() -> u32;
    fn glAttachShader(program: u32, shader: u32);
    fn glLinkProgram(program: u32);
    fn glGetProgramiv(program: u32, pname: u32, params: *mut i32);
    fn glDeleteProgram(program: u32);
    fn glGetAttribLocation(program: u32, name: *const i8) -> i32;
    fn glGetUniformLocation(program: u32, name: *const i8) -> i32;
    fn glUseProgram(program: u32);
    fn glEnableVertexAttribArray(index: u32);
    fn glDisableVertexAttribArray(index: u32);
    fn glVertexAttribPointer(
        index: u32,
        size: i32,
        kind: u32,
        normalized: u8,
        stride: i32,
        pointer: *const c_void,
    );
    fn glUniform4f(location: i32, x: f32, y: f32, z: f32, w: f32);
    fn glDrawArrays(mode: u32, first: i32, count: i32);
    fn glGenBuffers(count: i32, buffers: *mut u32);
    fn glBindBuffer(target: u32, buffer: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glDeleteBuffers(count: i32, buffers: *const u32);
    fn glDrawElements(mode: u32, count: i32, kind: u32, indices: *const c_void);
    fn glGenTextures(count: i32, textures: *mut u32);
    fn glBindTexture(target: u32, texture: u32);
    fn glTexParameteri(target: u32, pname: u32, param: i32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internal_format: i32,
        width: i32,
        height: i32,
        border: i32,
        format: u32,
        kind: u32,
        pixels: *const c_void,
    );
    fn glActiveTexture(texture: u32);
    fn glUniform1i(location: i32, value: i32);
    fn glDeleteTextures(count: i32, textures: *const u32);
    fn glGetIntegerv(pname: u32, params: *mut i32);
    fn glGetError() -> u32;
}

unsafe fn compile_shader(kind: u32, source: &str) -> Result<u32, ()> {
    let source = CString::new(source).map_err(|_| ())?;
    let shader = glCreateShader(kind);
    if shader == 0 {
        return Err(());
    }
    let pointer = source.as_ptr() as *const i8;
    glShaderSource(shader, 1, &pointer, ptr::null());
    glCompileShader(shader);
    let mut status = 0;
    glGetShaderiv(shader, GL_COMPILE_STATUS, &mut status);
    if status == 0 {
        glDeleteShader(shader);
        return Err(());
    }
    Ok(shader)
}

unsafe fn create_solid_program() -> Result<(u32, u32, i32), ()> {
    let vertex = compile_shader(
        GL_VERTEX_SHADER,
        "attribute vec2 a_position; void main() { gl_Position = vec4(a_position, 0.0, 1.0); }",
    )?;
    let fragment = match compile_shader(
        GL_FRAGMENT_SHADER,
        "precision mediump float; uniform vec4 u_color; void main() { gl_FragColor = u_color; }",
    ) {
        Ok(shader) => shader,
        Err(error) => {
            glDeleteShader(vertex);
            return Err(error);
        }
    };
    let program = glCreateProgram();
    if program == 0 {
        glDeleteShader(vertex);
        glDeleteShader(fragment);
        return Err(());
    }
    glAttachShader(program, vertex);
    glAttachShader(program, fragment);
    glLinkProgram(program);
    glDeleteShader(vertex);
    glDeleteShader(fragment);
    let mut status = 0;
    glGetProgramiv(program, GL_LINK_STATUS, &mut status);
    if status == 0 {
        glDeleteProgram(program);
        return Err(());
    }
    let attribute = CString::new("a_position").map_err(|_| ())?;
    let uniform = CString::new("u_color").map_err(|_| ())?;
    let position = glGetAttribLocation(program, attribute.as_ptr() as *const i8);
    let color = glGetUniformLocation(program, uniform.as_ptr() as *const i8);
    if position < 0 || color < 0 {
        glDeleteProgram(program);
        return Err(());
    }
    Ok((program, position as u32, color))
}

unsafe fn create_texture_program() -> Result<(u32, u32, u32, i32), ()> {
    let vertex = compile_shader(
        GL_VERTEX_SHADER,
        "attribute vec2 a_position; attribute vec2 a_uv; varying vec2 v_uv; void main() { gl_Position = vec4(a_position, 0.0, 1.0); v_uv = a_uv; }",
    )?;
    let fragment = match compile_shader(
        GL_FRAGMENT_SHADER,
        "precision mediump float; varying vec2 v_uv; uniform sampler2D u_texture; void main() { gl_FragColor = texture2D(u_texture, v_uv); }",
    ) {
        Ok(shader) => shader,
        Err(error) => { glDeleteShader(vertex); return Err(error); }
    };
    let program = glCreateProgram();
    if program == 0 {
        glDeleteShader(vertex);
        glDeleteShader(fragment);
        return Err(());
    }
    glAttachShader(program, vertex);
    glAttachShader(program, fragment);
    glLinkProgram(program);
    glDeleteShader(vertex);
    glDeleteShader(fragment);
    let mut status = 0;
    glGetProgramiv(program, GL_LINK_STATUS, &mut status);
    if status == 0 {
        glDeleteProgram(program);
        return Err(());
    }
    let position_name = CString::new("a_position").map_err(|_| ())?;
    let uv_name = CString::new("a_uv").map_err(|_| ())?;
    let sampler_name = CString::new("u_texture").map_err(|_| ())?;
    let position = glGetAttribLocation(program, position_name.as_ptr().cast());
    let uv = glGetAttribLocation(program, uv_name.as_ptr().cast());
    let sampler = glGetUniformLocation(program, sampler_name.as_ptr().cast());
    if position < 0 || uv < 0 || sampler < 0 {
        glDeleteProgram(program);
        return Err(());
    }
    Ok((program, position as u32, uv as u32, sampler))
}

unsafe fn create_vertex_color_program() -> Result<(u32, u32, u32), ()> {
    let vertex = compile_shader(
        GL_VERTEX_SHADER,
        "attribute vec2 a_position; attribute vec4 a_color; varying vec4 v_color; void main() { gl_Position = vec4(a_position, 0.0, 1.0); v_color = a_color; }",
    )?;
    let fragment = match compile_shader(
        GL_FRAGMENT_SHADER,
        "precision mediump float; varying vec4 v_color; void main() { gl_FragColor = v_color; }",
    ) {
        Ok(shader) => shader,
        Err(error) => {
            glDeleteShader(vertex);
            return Err(error);
        }
    };
    let program = glCreateProgram();
    if program == 0 {
        glDeleteShader(vertex);
        glDeleteShader(fragment);
        return Err(());
    }
    glAttachShader(program, vertex);
    glAttachShader(program, fragment);
    glLinkProgram(program);
    glDeleteShader(vertex);
    glDeleteShader(fragment);
    let mut status = 0;
    glGetProgramiv(program, GL_LINK_STATUS, &mut status);
    if status == 0 {
        glDeleteProgram(program);
        return Err(());
    }
    let position_name = CString::new("a_position").map_err(|_| ())?;
    let color_name = CString::new("a_color").map_err(|_| ())?;
    let position = glGetAttribLocation(program, position_name.as_ptr() as *const i8);
    let color = glGetAttribLocation(program, color_name.as_ptr() as *const i8);
    if position < 0 || color < 0 {
        glDeleteProgram(program);
        return Err(());
    }
    Ok((program, position as u32, color as u32))
}

// EGL contexts are thread-affine. The registry validates opaque handles and
// confines every operation and destruction to the thread that created the surface.
// The unsafe Send implementation is sound only because access is serialized by
// SURFACES and with_surface/destroy_surface enforce the recorded owner ThreadId.
unsafe impl Send for AndroidGlesSurface {}

struct SurfaceEntry {
    owner: ThreadId,
    renderer: Box<AndroidGlesSurface>,
}

static NEXT_SURFACE_HANDLE: AtomicU64 = AtomicU64::new(1);
static SURFACES: OnceLock<Mutex<HashMap<jlong, SurfaceEntry>>> = OnceLock::new();

fn surface_registry() -> &'static Mutex<HashMap<jlong, SurfaceEntry>> {
    SURFACES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn register_surface(renderer: AndroidGlesSurface) -> jlong {
    // Never wrap the counter: reusing an old ID could make a stale Java handle
    // refer to a different renderer after enough create/destroy cycles.
    let id =
        match NEXT_SURFACE_HANDLE.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            (current > 0 && current <= jlong::MAX as u64)
                .then(|| current.checked_add(1))
                .flatten()
        }) {
            Ok(id) => id,
            Err(_) => return 0,
        };
    let handle = id as jlong;
    let entry = SurfaceEntry {
        owner: thread::current().id(),
        renderer: Box::new(renderer),
    };
    let mut surfaces = surface_registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if surfaces.contains_key(&handle) {
        return 0;
    }
    surfaces.insert(handle, entry);
    handle
}

fn with_surface<R>(
    handle: jlong,
    operation: impl FnOnce(&mut AndroidGlesSurface) -> R,
) -> Option<R> {
    if handle <= 0 {
        return None;
    }
    let mut surfaces = surface_registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let entry = surfaces.get_mut(&handle)?;
    if entry.owner != thread::current().id() {
        return None;
    }
    Some(operation(&mut entry.renderer))
}

fn destroy_surface(handle: jlong) {
    if handle <= 0 {
        return;
    }
    let entry = {
        let mut surfaces = surface_registry()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if surfaces
            .get(&handle)
            .is_some_and(|entry| entry.owner == thread::current().id())
        {
            surfaces.remove(&handle)
        } else {
            None
        }
    };
    // Drop outside the registry lock; EGL cleanup remains on the owner thread.
    drop(entry);
}

// Used by the upcoming native raster-document JNI entry points.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RasterTextureUploadError {
    Composite(RasterImageError),
    TextureData(animcraft_renderer::TextureDataError),
}

struct AndroidGlesSurface {
    window: *mut c_void,
    display: EGLDisplay,
    surface: EGLSurface,
    context: EGLContext,
    program: u32,
    position_attribute: u32,
    color_uniform: i32,
    vertex_buffer: u32,
    batch_program: u32,
    batch_position_attribute: u32,
    batch_color_attribute: u32,
    index_buffer: u32,
    texture_program: u32,
    texture_position_attribute: u32,
    texture_uv_attribute: u32,
    texture_sampler_uniform: i32,
    texture_id: u32,
    texture_uploaded: bool,
    context_lost: bool,
}

impl AndroidGlesSurface {
    unsafe fn create(env: &mut JNIEnv<'_>, java_surface: JObject<'_>) -> Result<Self, ()> {
        let window = ANativeWindow_fromSurface(env.get_native_interface(), java_surface.as_raw());
        if window.is_null() {
            return Err(());
        }

        let display = eglGetDisplay(ptr::null_mut());
        if display.is_null() {
            ANativeWindow_release(window);
            return Err(());
        }

        let mut major = 0;
        let mut minor = 0;
        if eglInitialize(display, &mut major, &mut minor) == 0 {
            ANativeWindow_release(window);
            return Err(());
        }

        let config_attributes = [
            EGL_SURFACE_TYPE,
            EGL_WINDOW_BIT,
            EGL_RENDERABLE_TYPE,
            EGL_OPENGL_ES2_BIT,
            EGL_RED_SIZE,
            8,
            EGL_GREEN_SIZE,
            8,
            EGL_BLUE_SIZE,
            8,
            EGL_ALPHA_SIZE,
            8,
            EGL_NONE,
        ];
        let mut config = ptr::null_mut();
        let mut config_count = 0;
        if eglChooseConfig(
            display,
            config_attributes.as_ptr(),
            &mut config,
            1,
            &mut config_count,
        ) == 0
            || config_count < 1
        {
            eglTerminate(display);
            ANativeWindow_release(window);
            return Err(());
        }

        let surface = eglCreateWindowSurface(display, config, window, ptr::null());
        if surface.is_null() {
            eglTerminate(display);
            ANativeWindow_release(window);
            return Err(());
        }

        let context_attributes = [EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE];
        let context = eglCreateContext(
            display,
            config,
            ptr::null_mut(),
            context_attributes.as_ptr(),
        );
        if context.is_null() || eglMakeCurrent(display, surface, surface, context) == 0 {
            if !context.is_null() {
                eglDestroyContext(display, context);
            }
            eglDestroySurface(display, surface);
            eglTerminate(display);
            ANativeWindow_release(window);
            return Err(());
        }

        let (program, position_attribute, color_uniform) = match create_solid_program() {
            Ok(values) => values,
            Err(()) => {
                eglMakeCurrent(display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
                eglDestroySurface(display, surface);
                eglDestroyContext(display, context);
                eglTerminate(display);
                ANativeWindow_release(window);
                return Err(());
            }
        };
        let mut vertex_buffer = 0;
        glGenBuffers(1, &mut vertex_buffer);
        if vertex_buffer == 0 {
            glDeleteProgram(program);
            eglMakeCurrent(display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
            eglDestroySurface(display, surface);
            eglDestroyContext(display, context);
            eglTerminate(display);
            ANativeWindow_release(window);
            return Err(());
        }
        let (batch_program, batch_position_attribute, batch_color_attribute) =
            match create_vertex_color_program() {
                Ok(values) => values,
                Err(()) => {
                    glDeleteBuffers(1, &vertex_buffer);
                    glDeleteProgram(program);
                    eglMakeCurrent(display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
                    eglDestroySurface(display, surface);
                    eglDestroyContext(display, context);
                    eglTerminate(display);
                    ANativeWindow_release(window);
                    return Err(());
                }
            };
        let mut index_buffer = 0;
        glGenBuffers(1, &mut index_buffer);
        if index_buffer == 0 {
            glDeleteProgram(batch_program);
            glDeleteBuffers(1, &vertex_buffer);
            glDeleteProgram(program);
            eglMakeCurrent(display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
            eglDestroySurface(display, surface);
            eglDestroyContext(display, context);
            eglTerminate(display);
            ANativeWindow_release(window);
            return Err(());
        }
        let (
            texture_program,
            texture_position_attribute,
            texture_uv_attribute,
            texture_sampler_uniform,
        ) = match create_texture_program() {
            Ok(values) => values,
            Err(()) => {
                glDeleteBuffers(1, &index_buffer);
                glDeleteProgram(batch_program);
                glDeleteBuffers(1, &vertex_buffer);
                glDeleteProgram(program);
                eglMakeCurrent(display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
                eglDestroySurface(display, surface);
                eglDestroyContext(display, context);
                eglTerminate(display);
                ANativeWindow_release(window);
                return Err(());
            }
        };
        let mut texture_id = 0;
        glGenTextures(1, &mut texture_id);
        if texture_id == 0 {
            glDeleteProgram(texture_program);
            glDeleteBuffers(1, &index_buffer);
            glDeleteProgram(batch_program);
            glDeleteBuffers(1, &vertex_buffer);
            glDeleteProgram(program);
            eglMakeCurrent(display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
            eglDestroySurface(display, surface);
            eglDestroyContext(display, context);
            eglTerminate(display);
            ANativeWindow_release(window);
            return Err(());
        }
        Ok(Self {
            window,
            display,
            surface,
            context,
            program,
            position_attribute,
            color_uniform,
            vertex_buffer,
            batch_program,
            batch_position_attribute,
            batch_color_attribute,
            index_buffer,
            texture_program,
            texture_position_attribute,
            texture_uv_attribute,
            texture_sampler_uniform,
            texture_id,
            texture_uploaded: false,
            context_lost: false,
        })
    }

    fn make_current(&mut self) -> bool {
        if self.context_lost {
            return false;
        }
        unsafe {
            if eglMakeCurrent(self.display, self.surface, self.surface, self.context) != 0 {
                true
            } else {
                if eglGetError() == EGL_CONTEXT_LOST {
                    self.context_lost = true;
                }
                false
            }
        }
    }

    fn swap_buffers(&mut self) -> bool {
        if self.context_lost {
            return false;
        }
        unsafe {
            if eglSwapBuffers(self.display, self.surface) != 0 {
                true
            } else {
                if eglGetError() == EGL_CONTEXT_LOST {
                    self.context_lost = true;
                }
                false
            }
        }
    }

    fn upload_texture_rgba8(&mut self, texture: &TextureData) -> bool {
        let width = match i32::try_from(texture.width()) {
            Ok(v) => v,
            Err(_) => return false,
        };
        let height = match i32::try_from(texture.height()) {
            Ok(v) => v,
            Err(_) => return false,
        };
        if !self.make_current() {
            return false;
        }
        unsafe {
            // Clear a bounded number of stale GL errors before measuring this operation.
            for _ in 0..16 {
                if glGetError() == GL_NO_ERROR {
                    break;
                }
            }
            let mut max_texture_size = 0;
            glGetIntegerv(GL_MAX_TEXTURE_SIZE, &mut max_texture_size);
            if glGetError() != GL_NO_ERROR
                || max_texture_size <= 0
                || width > max_texture_size
                || height > max_texture_size
            {
                self.texture_uploaded = false;
                return false;
            }
            glBindTexture(GL_TEXTURE_2D, self.texture_id);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                GL_RGBA as i32,
                width,
                height,
                0,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                texture.pixels().as_ptr().cast(),
            );
            glBindTexture(GL_TEXTURE_2D, 0);
            let mut upload_succeeded = true;
            for _ in 0..16 {
                if glGetError() != GL_NO_ERROR {
                    upload_succeeded = false;
                } else {
                    break;
                }
            }
            self.texture_uploaded = upload_succeeded;
            upload_succeeded
        }
    }

    /// Composites the native raster layer stack and uploads the result to GLES2.
    ///
    /// Kept as the native integration seam until the raster-document JNI handle
    /// is introduced; the current Kotlin bridge still uploads raw RGBA8 buffers.
    #[allow(dead_code)]
    ///
    /// The CPU composite and texture copy are both completed with explicit
    /// allocation/error handling before the GL upload begins.
    fn upload_layer_stack(
        &mut self,
        layers: &LayerStack,
    ) -> Result<bool, RasterTextureUploadError> {
        let image = layers
            .try_composite()
            .map_err(RasterTextureUploadError::Composite)?;
        let texture =
            TextureData::try_from_rgba8_slice(image.width(), image.height(), image.pixels())
                .map_err(RasterTextureUploadError::TextureData)?;
        Ok(self.upload_texture_rgba8(&texture))
    }

    fn present_texture(&mut self, x: f32, y: f32, width: f32, height: f32) -> bool {
        let sw = unsafe { ANativeWindow_getWidth(self.window) };
        let sh = unsafe { ANativeWindow_getHeight(self.window) };
        if !self.texture_uploaded
            || sw <= 0
            || sh <= 0
            || width <= 0.0
            || height <= 0.0
            || ![x, y, width, height].iter().all(|v| v.is_finite())
        {
            return false;
        }
        let left = x * 2.0 - 1.0;
        let right = (x + width) * 2.0 - 1.0;
        let top = 1.0 - y * 2.0;
        let bottom = 1.0 - (y + height) * 2.0;
        // Interleaved position (x,y) and UV (u,v); rows in TextureData are top-to-bottom.
        let vertices: [f32; 16] = [
            left, bottom, 0.0, 1.0, right, bottom, 1.0, 1.0, left, top, 0.0, 0.0, right, top, 1.0,
            0.0,
        ];
        unsafe {
            if !self.make_current() {
                return false;
            }
            glViewport(0, 0, sw, sh);
            glClearColor(0.0, 0.0, 0.0, 0.0);
            glClear(GL_COLOR_BUFFER_BIT);
            glEnable(GL_BLEND);
            glBlendFuncSeparate(
                GL_SRC_ALPHA,
                GL_ONE_MINUS_SRC_ALPHA,
                GL_ONE,
                GL_ONE_MINUS_SRC_ALPHA,
            );
            glUseProgram(self.texture_program);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D, self.texture_id);
            glUniform1i(self.texture_sampler_uniform, 0);
            glBindBuffer(GL_ARRAY_BUFFER, self.vertex_buffer);
            glBufferData(
                GL_ARRAY_BUFFER,
                std::mem::size_of_val(&vertices) as isize,
                vertices.as_ptr().cast(),
                GL_DYNAMIC_DRAW,
            );
            let stride = (4 * std::mem::size_of::<f32>()) as i32;
            glEnableVertexAttribArray(self.texture_position_attribute);
            glVertexAttribPointer(
                self.texture_position_attribute,
                2,
                GL_FLOAT,
                0,
                stride,
                ptr::null(),
            );
            glEnableVertexAttribArray(self.texture_uv_attribute);
            glVertexAttribPointer(
                self.texture_uv_attribute,
                2,
                GL_FLOAT,
                0,
                stride,
                (2 * std::mem::size_of::<f32>()) as *const c_void,
            );
            glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
            glDisableVertexAttribArray(self.texture_position_attribute);
            glDisableVertexAttribArray(self.texture_uv_attribute);
            glBindTexture(GL_TEXTURE_2D, 0);
            glBindBuffer(GL_ARRAY_BUFFER, 0);
            glDisable(GL_BLEND);
            self.swap_buffers()
        }
    }

    fn present_clear(&mut self, red: f32, green: f32, blue: f32, alpha: f32) -> bool {
        let width = unsafe { ANativeWindow_getWidth(self.window) };
        let height = unsafe { ANativeWindow_getHeight(self.window) };
        if width <= 0 || height <= 0 {
            return false;
        }
        unsafe {
            if !self.make_current() {
                return false;
            }
            glViewport(0, 0, width, height);
            glClearColor(red, green, blue, alpha);
            glClear(GL_COLOR_BUFFER_BIT);
            self.swap_buffers()
        }
    }

    fn present_batch(&mut self, packed_vertices: &[f32], indices: &[u16]) -> bool {
        let sw = unsafe { ANativeWindow_getWidth(self.window) };
        let sh = unsafe { ANativeWindow_getHeight(self.window) };
        if sw <= 0 || sh <= 0 || indices.is_empty() || indices.len() % 3 != 0 {
            return false;
        }
        if packed_vertices.is_empty()
            || packed_vertices.len() % 6 != 0
            || packed_vertices.len() / 6 > u16::MAX as usize
            || indices.len() > i32::MAX as usize
        {
            return false;
        }
        unsafe {
            if !self.make_current() {
                return false;
            }
            glViewport(0, 0, sw, sh);
            glClearColor(0.0, 0.0, 0.0, 0.0);
            glClear(GL_COLOR_BUFFER_BIT);
            // Use straight-alpha source-over compositing for colored 2D vertices.
            glEnable(GL_BLEND);
            glBlendFuncSeparate(
                GL_SRC_ALPHA,
                GL_ONE_MINUS_SRC_ALPHA,
                GL_ONE,
                GL_ONE_MINUS_SRC_ALPHA,
            );
            glUseProgram(self.batch_program);
            glBindBuffer(GL_ARRAY_BUFFER, self.vertex_buffer);
            glBufferData(
                GL_ARRAY_BUFFER,
                std::mem::size_of_val(packed_vertices) as isize,
                packed_vertices.as_ptr().cast(),
                GL_DYNAMIC_DRAW,
            );
            let stride = (6 * std::mem::size_of::<f32>()) as i32;
            glEnableVertexAttribArray(self.batch_position_attribute);
            glVertexAttribPointer(
                self.batch_position_attribute,
                2,
                GL_FLOAT,
                0,
                stride,
                ptr::null(),
            );
            glEnableVertexAttribArray(self.batch_color_attribute);
            glVertexAttribPointer(
                self.batch_color_attribute,
                4,
                GL_FLOAT,
                0,
                stride,
                (2 * std::mem::size_of::<f32>()) as *const c_void,
            );
            glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, self.index_buffer);
            glBufferData(
                GL_ELEMENT_ARRAY_BUFFER,
                std::mem::size_of_val(indices) as isize,
                indices.as_ptr().cast(),
                GL_DYNAMIC_DRAW,
            );
            glDrawElements(
                GL_TRIANGLES,
                indices.len() as i32,
                GL_UNSIGNED_SHORT,
                ptr::null(),
            );
            glDisableVertexAttribArray(self.batch_position_attribute);
            glDisableVertexAttribArray(self.batch_color_attribute);
            glDisable(GL_BLEND);
            glBindBuffer(GL_ARRAY_BUFFER, 0);
            glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, 0);
            self.swap_buffers()
        }
    }

    fn present_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: [f32; 4]) -> bool {
        let sw = unsafe { ANativeWindow_getWidth(self.window) };
        let sh = unsafe { ANativeWindow_getHeight(self.window) };
        if sw <= 0 || sh <= 0 || width <= 0.0 || height <= 0.0 {
            return false;
        }
        let left = x * 2.0 - 1.0;
        let right = (x + width) * 2.0 - 1.0;
        let top = 1.0 - y * 2.0;
        let bottom = 1.0 - (y + height) * 2.0;
        let vertices: [f32; 8] = [left, bottom, right, bottom, left, top, right, top];
        unsafe {
            if !self.make_current() {
                return false;
            }
            glViewport(0, 0, sw, sh);
            glClearColor(0.0, 0.0, 0.0, 0.0);
            glClear(GL_COLOR_BUFFER_BIT);
            // Keep the single-rectangle path consistent with batch source-over blending.
            glEnable(GL_BLEND);
            glBlendFuncSeparate(
                GL_SRC_ALPHA,
                GL_ONE_MINUS_SRC_ALPHA,
                GL_ONE,
                GL_ONE_MINUS_SRC_ALPHA,
            );
            glUseProgram(self.program);
            glUniform4f(self.color_uniform, color[0], color[1], color[2], color[3]);
            glEnableVertexAttribArray(self.position_attribute);
            glBindBuffer(GL_ARRAY_BUFFER, self.vertex_buffer);
            glBufferData(
                GL_ARRAY_BUFFER,
                std::mem::size_of_val(&vertices) as isize,
                vertices.as_ptr().cast(),
                GL_STATIC_DRAW,
            );
            glVertexAttribPointer(self.position_attribute, 2, GL_FLOAT, 0, 0, ptr::null());
            glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
            glDisableVertexAttribArray(self.position_attribute);
            glDisable(GL_BLEND);
            glBindBuffer(GL_ARRAY_BUFFER, 0);
            self.swap_buffers()
        }
    }
}

impl Drop for AndroidGlesSurface {
    fn drop(&mut self) {
        unsafe {
            // GL deletion is valid only while a compatible context is current.
            // If Android has lost it, EGL context destruction releases its objects.
            if eglMakeCurrent(self.display, self.surface, self.surface, self.context) != 0 {
                glDeleteTextures(1, &self.texture_id);
                glDeleteProgram(self.texture_program);
                glDeleteBuffers(1, &self.index_buffer);
                glDeleteBuffers(1, &self.vertex_buffer);
                glDeleteProgram(self.batch_program);
                glDeleteProgram(self.program);
                let _ = eglMakeCurrent(
                    self.display,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
            } else {
                let _egl_error = eglGetError();
            }
            let _ = eglDestroySurface(self.display, self.surface);
            let _ = eglDestroyContext(self.display, self.context);
            let _ = eglTerminate(self.display);
            ANativeWindow_release(self.window);
        }
    }
}

/// Creates an EGL/OpenGL ES 2.0 presenter for an Android Surface.
/// Returns zero if the Surface or EGL setup is unavailable.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeCreateGlesSurface(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    surface: JObject<'_>,
) -> jlong {
    let created = unsafe { AndroidGlesSurface::create(&mut env, surface) };
    match created {
        Ok(renderer) => register_surface(renderer),
        Err(()) => 0,
    }
}

/// Clears and presents one frame. Color channels are clamped to [0, 1].
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRenderClearFrame(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    red: jfloat,
    green: jfloat,
    blue: jfloat,
    alpha: jfloat,
) -> jboolean {
    let channels = [red, green, blue, alpha];
    if channels.iter().any(|value| !value.is_finite()) {
        return JNI_FALSE;
    }
    let clamped = channels.map(|value| value.clamp(0.0, 1.0));
    with_surface(handle, |renderer| {
        if renderer.present_clear(clamped[0], clamped[1], clamped[2], clamped[3]) {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Uploads tightly packed RGBA8 pixels into the surface-owned GLES2 texture.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeUploadTextureRgba8(
    env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    width: i32,
    height: i32,
    pixels: JByteArray<'_>,
) -> jboolean {
    if handle == 0 || width <= 0 || height <= 0 {
        return JNI_FALSE;
    }
    let expected = match (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
    {
        Some(n) if n <= i32::MAX as usize => n,
        _ => return JNI_FALSE,
    };
    let length = match env.get_array_length(&pixels) {
        Ok(n) if n as usize == expected => n as usize,
        _ => return JNI_FALSE,
    };
    let mut bytes = vec![0_i8; length];
    if env.get_byte_array_region(&pixels, 0, &mut bytes).is_err() {
        return JNI_FALSE;
    }
    let rgba = bytes.into_iter().map(|value| value as u8).collect();
    let texture = match TextureData::new_rgba8(width as u32, height as u32, rgba) {
        Ok(value) => value,
        Err(_) => return JNI_FALSE,
    };
    with_surface(handle, |renderer| {
        if renderer.upload_texture_rgba8(&texture) {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Draws the most recently uploaded RGBA8 texture into normalized top-left bounds.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRenderTexture(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    x: jfloat,
    y: jfloat,
    width: jfloat,
    height: jfloat,
) -> jboolean {
    with_surface(handle, |renderer| {
        if renderer.present_texture(x, y, width, height) {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Destroys the presenter and releases its EGL and ANativeWindow resources.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeDestroyGlesSurface(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
) {
    destroy_surface(handle);
}

/// Converts JNI batch geometry through the backend-neutral renderer contract.
fn convert_draw_frame_batch(
    packed_vertices: &[f32],
    raw_indices: &[i32],
    viewport_width: u32,
    viewport_height: u32,
) -> Option<(Vec<f32>, Vec<u16>)> {
    if packed_vertices.is_empty() || packed_vertices.len() % 6 != 0 {
        return None;
    }
    let vertices = packed_vertices
        .chunks_exact(6)
        .map(|vertex| Vertex2D {
            position: [vertex[0], vertex[1]],
            color: Color::rgba(
                (vertex[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                (vertex[3].clamp(0.0, 1.0) * 255.0).round() as u8,
                (vertex[4].clamp(0.0, 1.0) * 255.0).round() as u8,
                (vertex[5].clamp(0.0, 1.0) * 255.0).round() as u8,
            ),
        })
        .collect();
    let indices = raw_indices
        .iter()
        .map(|index| u32::try_from(*index))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let frame = DrawFrame2D {
        viewport_width,
        viewport_height,
        vertices,
        indices,
    };
    frame.to_gles2_batch().ok()
}

/// Submit one indexed 2D batch. Each vertex contains x, y, r, g, b, a;
/// positions use NDC and color channels are normalized to [0, 1].
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRenderBatch(
    env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    vertices: JFloatArray<'_>,
    indices: JIntArray<'_>,
) -> jboolean {
    let vertex_len = match env.get_array_length(&vertices) {
        Ok(length) => length as usize,
        Err(_) => return JNI_FALSE,
    };
    let index_len = match env.get_array_length(&indices) {
        Ok(length) => length as usize,
        Err(_) => return JNI_FALSE,
    };
    if vertex_len == 0
        || vertex_len % 6 != 0
        || vertex_len / 6 > u16::MAX as usize
        || index_len == 0
        || index_len % 3 != 0
        || index_len > i32::MAX as usize
    {
        return JNI_FALSE;
    }
    let mut packed_vertices = vec![0.0_f32; vertex_len];
    let mut raw_indices = vec![0_i32; index_len];
    if env
        .get_float_array_region(&vertices, 0, &mut packed_vertices)
        .is_err()
        || env
            .get_int_array_region(&indices, 0, &mut raw_indices)
            .is_err()
    {
        return JNI_FALSE;
    }
    if packed_vertices.iter().any(|value| !value.is_finite()) {
        return JNI_FALSE;
    }
    with_surface(handle, |renderer| {
        let viewport_width = unsafe { ANativeWindow_getWidth(renderer.window) };
        let viewport_height = unsafe { ANativeWindow_getHeight(renderer.window) };
        if viewport_width <= 0 || viewport_height <= 0 {
            return JNI_FALSE;
        }
        let (gpu_vertices, gpu_indices) = match convert_draw_frame_batch(
            &packed_vertices,
            &raw_indices,
            viewport_width as u32,
            viewport_height as u32,
        ) {
            Some(batch) => batch,
            None => return JNI_FALSE,
        };
        if renderer.present_batch(&gpu_vertices, &gpu_indices) {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Draw one solid rectangle using normalized top-left coordinates.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRenderRect(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    x: jfloat,
    y: jfloat,
    width: jfloat,
    height: jfloat,
    red: jfloat,
    green: jfloat,
    blue: jfloat,
    alpha: jfloat,
) -> jboolean {
    let values = [x, y, width, height, red, green, blue, alpha];
    if values.iter().any(|value| !value.is_finite()) {
        return JNI_FALSE;
    }
    let color = [
        red.clamp(0.0, 1.0),
        green.clamp(0.0, 1.0),
        blue.clamp(0.0, 1.0),
        alpha.clamp(0.0, 1.0),
    ];
    with_surface(handle, |renderer| {
        if renderer.present_rect(x, y, width, height, color) {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

static NEXT_RASTER_DOCUMENT_HANDLE: AtomicU64 = AtomicU64::new(1);
static RASTER_DOCUMENTS: OnceLock<Mutex<HashMap<jlong, RasterDocument>>> = OnceLock::new();

fn raster_documents() -> &'static Mutex<HashMap<jlong, RasterDocument>> {
    RASTER_DOCUMENTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn register_raster_document(document: RasterDocument) -> jlong {
    let id = match NEXT_RASTER_DOCUMENT_HANDLE.fetch_update(
        Ordering::Relaxed,
        Ordering::Relaxed,
        |current| {
            (current > 0 && current <= jlong::MAX as u64)
                .then(|| current.checked_add(1))
                .flatten()
        },
    ) {
        Ok(id) => id,
        Err(_) => return 0,
    };
    let handle = id as jlong;
    let mut documents = raster_documents()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    documents.insert(handle, document);
    handle
}

fn with_raster_document<R>(
    handle: jlong,
    operation: impl FnOnce(&mut RasterDocument) -> R,
) -> Option<R> {
    if handle <= 0 {
        return None;
    }
    let mut documents = raster_documents()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    documents.get_mut(&handle).map(operation)
}

fn destroy_raster_document(handle: jlong) {
    if handle <= 0 {
        return;
    }
    raster_documents()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(&handle);
}

/// Creates a CPU raster document and returns an opaque positive handle.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeCreateRasterDocument(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    width: i32,
    height: i32,
    history_capacity: i32,
) -> jlong {
    if width <= 0 || height <= 0 || history_capacity < 0 {
        return 0;
    }
    match RasterDocument::new(width as u32, height as u32, history_capacity as usize) {
        Ok(document) => register_raster_document(document),
        Err(_) => 0,
    }
}

/// Releases a raster document handle. Repeated or stale handles are harmless.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeDestroyRasterDocument(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
) {
    destroy_raster_document(handle);
}

/// Adds a transparent layer and returns its opaque positive ID.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterAddLayer(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    name: JString<'_>,
) -> jlong {
    let name = match env.get_string(&name) {
        Ok(value) => value.to_string_lossy().into_owned(),
        Err(_) => return 0,
    };
    with_raster_document(handle, |document| {
        document
            .add_layer(name)
            .map(|id| id.get() as jlong)
            .unwrap_or(0)
    })
    .unwrap_or(0)
}

/// Removes a layer while preserving its pixels in the undo command.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterRemoveLayer(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    layer_id: jlong,
) -> jboolean {
    let Some(id) = u64::try_from(layer_id).ok().and_then(LayerId::from_raw) else {
        return JNI_FALSE;
    };
    with_raster_document(handle, |document| {
        if document.remove_layer(id).is_ok() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Changes layer order; index zero is the bottom-most layer.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterMoveLayer(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    layer_id: jlong,
    target_index: i32,
) -> jboolean {
    let Some(id) = u64::try_from(layer_id).ok().and_then(LayerId::from_raw) else {
        return JNI_FALSE;
    };
    if target_index < 0 {
        return JNI_FALSE;
    }
    with_raster_document(handle, |document| {
        if document.move_layer(id, target_index as usize).is_ok() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Renames a layer and records the operation in project history.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterRenameLayer(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    layer_id: jlong,
    name: JString<'_>,
) -> jboolean {
    let Some(id) = u64::try_from(layer_id).ok().and_then(LayerId::from_raw) else {
        return JNI_FALSE;
    };
    let name = match env.get_string(&name) {
        Ok(value) => value.to_string_lossy().into_owned(),
        Err(_) => return JNI_FALSE,
    };
    with_raster_document(handle, |document| {
        if document.rename_layer(id, name).is_ok() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Updates layer visibility and records the operation in project history.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterSetLayerVisibility(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    layer_id: jlong,
    visible: jboolean,
) -> jboolean {
    let Some(id) = u64::try_from(layer_id).ok().and_then(LayerId::from_raw) else {
        return JNI_FALSE;
    };
    with_raster_document(handle, |document| {
        if document
            .set_layer_visibility(id, visible != JNI_FALSE)
            .is_ok()
        {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Updates layer opacity in the inclusive range 0..=255.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterSetLayerOpacity(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    layer_id: jlong,
    opacity: i32,
) -> jboolean {
    let Some(id) = u64::try_from(layer_id).ok().and_then(LayerId::from_raw) else {
        return JNI_FALSE;
    };
    let Ok(opacity) = u8::try_from(opacity) else {
        return JNI_FALSE;
    };
    with_raster_document(handle, |document| {
        if document.set_layer_opacity(id, opacity).is_ok() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Draws one interpolated brush segment or eraser segment into a raster layer.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterDrawStroke(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    layer_id: jlong,
    diameter: i32,
    red: i32,
    green: i32,
    blue: i32,
    alpha: i32,
    from_x: jfloat,
    from_y: jfloat,
    to_x: jfloat,
    to_y: jfloat,
    eraser: jboolean,
) -> jboolean {
    let Some(id) = u64::try_from(layer_id).ok().and_then(LayerId::from_raw) else {
        return JNI_FALSE;
    };
    let (Ok(diameter), Ok(red), Ok(green), Ok(blue), Ok(alpha)) = (
        u32::try_from(diameter),
        u8::try_from(red),
        u8::try_from(green),
        u8::try_from(blue),
        u8::try_from(alpha),
    ) else {
        return JNI_FALSE;
    };
    let brush = if eraser != JNI_FALSE {
        Brush::eraser_with_strength(diameter, alpha)
    } else {
        Brush::new(diameter, Rgba8::rgba(red, green, blue, alpha))
    };
    let Ok(brush) = brush else {
        return JNI_FALSE;
    };
    with_raster_document(handle, |document| {
        if document
            .draw_stroke(id, brush, [from_x, from_y], [to_x, to_y])
            .is_ok()
        {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Draws a complete pointer gesture as one undoable polyline command.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterDrawPolyline(
    mut env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
    layer_id: jlong,
    diameter: i32,
    red: i32,
    green: i32,
    blue: i32,
    alpha: i32,
    coordinates: JFloatArray<'_>,
    eraser: jboolean,
) -> jboolean {
    let Some(id) = u64::try_from(layer_id).ok().and_then(LayerId::from_raw) else {
        return JNI_FALSE;
    };
    let (Ok(diameter), Ok(red), Ok(green), Ok(blue), Ok(alpha)) = (
        u32::try_from(diameter),
        u8::try_from(red),
        u8::try_from(green),
        u8::try_from(blue),
        u8::try_from(alpha),
    ) else {
        return JNI_FALSE;
    };
    let Ok(length) = env.get_array_length(&coordinates) else {
        return JNI_FALSE;
    };
    if length < 2 || length % 2 != 0 || length > 200_000 {
        return JNI_FALSE;
    }
    let mut values = vec![0.0f32; length as usize];
    if env
        .get_float_array_region(&coordinates, 0, &mut values)
        .is_err()
    {
        return JNI_FALSE;
    }
    let points: Vec<[f32; 2]> = values.chunks_exact(2).map(|p| [p[0], p[1]]).collect();
    let brush = if eraser != JNI_FALSE {
        Brush::eraser_with_strength(diameter, alpha)
    } else {
        Brush::new(diameter, Rgba8::rgba(red, green, blue, alpha))
    };
    let Ok(brush) = brush else {
        return JNI_FALSE;
    };
    with_raster_document(handle, |document| {
        if document.draw_polyline(id, brush, &points).is_ok() {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Undoes the most recent stroke or layer operation.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterUndo(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
) -> jboolean {
    with_raster_document(handle, |document| {
        if document.undo().unwrap_or(false) {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Redoes the next stroke or layer operation.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterRedo(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
) -> jboolean {
    with_raster_document(handle, |document| {
        if document.redo().unwrap_or(false) {
            JNI_TRUE
        } else {
            JNI_FALSE
        }
    })
    .unwrap_or(JNI_FALSE)
}

/// Composites a raster document and presents it through an owner-thread GLES2 surface.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeRasterRender(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    document_handle: jlong,
    surface_handle: jlong,
    x: jfloat,
    y: jfloat,
    width: jfloat,
    height: jfloat,
) -> jboolean {
    with_raster_document(document_handle, |document| {
        with_surface(surface_handle, |renderer| {
            match renderer.upload_layer_stack(document.layers()) {
                Ok(true) if renderer.present_texture(x, y, width, height) => JNI_TRUE,
                _ => JNI_FALSE,
            }
        })
        .unwrap_or(JNI_FALSE)
    })
    .unwrap_or(JNI_FALSE)
}
