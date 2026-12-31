//! Minimal Android EGL/OpenGL ES 2.0 surface backend.
//!
//! This module owns the ANativeWindow reference and EGL objects. It currently
//! clears and presents a frame; draw-list upload and shader-based 2D geometry
//! are the next renderer integration step.

use jni::objects::JObject;
use jni::sys::{jboolean, jfloat, jlong, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::ffi::c_void;
use std::ptr;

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

const GL_COLOR_BUFFER_BIT: u32 = 0x00004000;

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
    fn eglInitialize(
        display: EGLDisplay,
        major: *mut EGLint,
        minor: *mut EGLint,
    ) -> EGLBoolean;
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
}

#[link(name = "GLESv2")]
unsafe extern "C" {
    fn glViewport(x: i32, y: i32, width: i32, height: i32);
    fn glClearColor(red: f32, green: f32, blue: f32, alpha: f32);
    fn glClear(mask: u32);
}

struct AndroidGlesSurface {
    window: *mut c_void,
    display: EGLDisplay,
    surface: EGLSurface,
    context: EGLContext,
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

        Ok(Self {
            window,
            display,
            surface,
            context,
        })
    }

    fn present_clear(&mut self, red: f32, green: f32, blue: f32, alpha: f32) -> bool {
        let width = unsafe { ANativeWindow_getWidth(self.window) };
        let height = unsafe { ANativeWindow_getHeight(self.window) };
        if width <= 0 || height <= 0 {
            return false;
        }
        unsafe {
            if eglMakeCurrent(self.display, self.surface, self.surface, self.context) == 0 {
                return false;
            }
            glViewport(0, 0, width, height);
            glClearColor(red, green, blue, alpha);
            glClear(GL_COLOR_BUFFER_BIT);
            eglSwapBuffers(self.display, self.surface) != 0
        }
    }
}

impl Drop for AndroidGlesSurface {
    fn drop(&mut self) {
        unsafe {
            eglMakeCurrent(
                self.display,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            eglDestroySurface(self.display, self.surface);
            eglDestroyContext(self.display, self.context);
            eglTerminate(self.display);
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
        Ok(renderer) => Box::into_raw(Box::new(renderer)) as jlong,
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
    if handle == 0 {
        return JNI_FALSE;
    }
    let renderer = unsafe { &mut *(handle as *mut AndroidGlesSurface) };
    let channels = [red, green, blue, alpha];
    if channels.iter().any(|value| !value.is_finite()) {
        return JNI_FALSE;
    }
    let clamped = channels.map(|value| value.clamp(0.0, 1.0));
    if renderer.present_clear(clamped[0], clamped[1], clamped[2], clamped[3]) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

/// Destroys the presenter and releases its EGL and ANativeWindow resources.
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeDestroyGlesSurface(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
    handle: jlong,
) {
    if handle != 0 {
        unsafe {
            drop(Box::from_raw(handle as *mut AndroidGlesSurface));
        }
    }
}
