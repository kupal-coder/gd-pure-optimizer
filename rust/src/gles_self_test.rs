//! Isolated offscreen diagnostic. Never borrows the game's GLES context or resources.
//! This is not a replacement renderer and cannot improve in-level performance.
#[allow(dead_code)]
#[path = "gles_probe.rs"] mod gles_probe;
use std::ffi::c_void;
use std::ptr;
type Handle = *mut c_void;
#[cfg_attr(target_os = "android", link(name = "EGL"))]
extern "C" {
    fn eglGetCurrentDisplay() -> Handle;
    fn eglBindAPI(api: u32) -> u32;
    fn eglChooseConfig(display: Handle, attrs: *const i32, configs: *mut Handle, size: i32, count: *mut i32) -> u32;
    fn eglCreatePbufferSurface(display: Handle, config: Handle, attrs: *const i32) -> Handle;
    fn eglCreateContext(display: Handle, config: Handle, share: Handle, attrs: *const i32) -> Handle;
    fn eglMakeCurrent(display: Handle, draw: Handle, read: Handle, context: Handle) -> u32;
    fn eglDestroyContext(display: Handle, context: Handle) -> u32;
    fn eglDestroySurface(display: Handle, surface: Handle) -> u32;
    fn eglReleaseThread() -> u32;
}
#[cfg_attr(target_os = "android", link(name = "GLESv2"))]
extern "C" {
    fn glGetError() -> u32;
    fn glViewport(x:i32,y:i32,w:i32,h:i32);
    fn glClearColor(r:f32,g:f32,b:f32,a:f32);
    fn glClear(mask:u32);
    fn glGenTextures(n:i32,textures:*mut u32);
    fn glBindTexture(target:u32,texture:u32);
    fn glTexParameteri(target:u32,pname:u32,param:i32);
    fn glTexImage2D(target:u32,level:i32,internal:i32,w:i32,h:i32,border:i32,format:u32,kind:u32,pixels:*const c_void);
    fn glReadPixels(x:i32,y:i32,w:i32,h:i32,format:u32,kind:u32,pixels:*mut c_void);
    fn glDeleteTextures(n:i32,textures:*const u32);
}

// Called on a fresh worker thread; display remains owned by the caller. Never
// eglInitialize/eglTerminate it and do not share the game's context or surface.
unsafe fn run_on_worker(display: Handle) -> i32 {
    if eglBindAPI(0x30a0) == 0 { return -3; }
    let attrs = [0x3033,1, 0x3040,4, 0x3024,8, 0x3023,8, 0x3022,8, 0x3021,8, 0x3038];
    let mut cfg = ptr::null_mut(); let mut count = 0;
    if eglChooseConfig(display, attrs.as_ptr(), &mut cfg, 1, &mut count) == 0 || count < 1 || cfg.is_null() { return -4; }
    let surface = eglCreatePbufferSurface(display, cfg, [0x3057,4, 0x3056,4, 0x3038].as_ptr());
    if surface.is_null() { return -5; }
    let context = eglCreateContext(display, cfg, ptr::null_mut(), [0x3098,2,0x3038].as_ptr());
    if context.is_null() { eglDestroySurface(display, surface); return -6; }
    if eglMakeCurrent(display, surface, surface, context) == 0 {
        eglDestroyContext(display, context); eglDestroySurface(display, surface); return -7;
    }
    let result = render_test();
    // Best effort cleanup; never touch the game's context or its display lifetime.
    let detached = eglMakeCurrent(display, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) != 0;
    let destroyed_context = eglDestroyContext(display, context) != 0;
    let destroyed_surface = eglDestroySurface(display, surface) != 0;
    if detached && destroyed_context && destroyed_surface { result } else { -10 }
}

unsafe fn render_test() -> i32 {
    let Some(probe) = gles_probe::Probe::new() else { return -8; };
    let mut texture = 0; glGenTextures(1, &mut texture);
    if texture == 0 { probe.destroy(); return -8; }
    glBindTexture(0x0de1, texture);
    glTexParameteri(0x0de1, 0x2801, 0x2600); glTexParameteri(0x0de1, 0x2800, 0x2600);
    let red = [255u8,0,0,255];
    glTexImage2D(0x0de1, 0, 0x1908, 1, 1, 0, 0x1908, 0x1401, red.as_ptr().cast());
    glViewport(0,0,4,4); glClearColor(0.,0.,1.,1.); glClear(0x4000);
    let verts = [
        -1.,-1.,0.,0., -0.5,-1.,1.,0., -1.,1.,0.,1.,
        -1.,1.,0.,1., -0.5,-1.,1.,0., -0.5,1.,1.,1.,
        0.5,-1.,0.,0., 1.,-1.,1.,0., 0.5,1.,0.,1.,
        0.5,1.,0.,1., 1.,-1.,1.,0., 1.,1.,1.,1.,
    ];
    let submitted = probe.draw_quads(texture, &verts);
    let mut left = [0u8;4]; let mut middle = [0u8;4]; let mut right = [0u8;4];
    glReadPixels(0,2,1,1,0x1908,0x1401,left.as_mut_ptr().cast());
    glReadPixels(1,2,1,1,0x1908,0x1401,middle.as_mut_ptr().cast());
    glReadPixels(3,2,1,1,0x1908,0x1401,right.as_mut_ptr().cast());
    let ok = submitted && glGetError() == 0 && left == red && right == red && middle == [0,0,255,255];
    probe.destroy(); glDeleteTextures(1, &texture);
    if ok { 0 } else { -9 }
}

/// Runs a bounded one-shot diagnostic in an unshared worker-thread context.
/// Returns 0 on pass, negative on failure. Waits for the worker; may stall while
/// drivers compile shaders. Call only on explicit opt-in, not in a frame loop.
/// # Safety
/// The caller must have a current, initialized EGL display that stays alive for
/// the entire call. Must not run concurrently with display termination.
#[no_mangle]
pub unsafe extern "C" fn gpo_gles_self_test() -> i32 {
    let display = eglGetCurrentDisplay() as usize;
    if display == 0 { return -1; }
    let worker = std::thread::Builder::new().name("gpo-gles-test".into()).spawn(move || {
        let result = unsafe { run_on_worker(display as Handle) };
        unsafe { eglReleaseThread(); }
        result
    });
    match worker { Ok(thread) => thread.join().unwrap_or(-2), Err(_) => -2 }
}
