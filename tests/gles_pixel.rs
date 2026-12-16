//! Optional real-driver test: EGL pbuffer + GLES quad + pixel readback.
//! This is a standalone test, not a GD hook and not an Android device test.
#[path = "../rust/src/gles_probe.rs"] mod gles_probe;
#[path = "../rust/src/gles_self_test.rs"] mod gles_self_test;
use std::ffi::c_void;
use std::ptr;
type Handle = *mut c_void;
#[link(name="EGL")]
extern "C" {
    fn eglGetDisplay(native: Handle) -> Handle;
    fn eglGetCurrentContext() -> Handle;
    fn eglInitialize(display: Handle, major: *mut i32, minor: *mut i32) -> u32;
    fn eglBindAPI(api: u32) -> u32;
    fn eglChooseConfig(display: Handle, attrs: *const i32, configs: *mut Handle, size: i32, count: *mut i32) -> u32;
    fn eglCreatePbufferSurface(display: Handle, config: Handle, attrs: *const i32) -> Handle;
    fn eglCreateContext(display: Handle, config: Handle, share: Handle, attrs: *const i32) -> Handle;
    fn eglMakeCurrent(display: Handle, draw: Handle, read: Handle, context: Handle) -> u32;
    fn eglDestroyContext(display: Handle, context: Handle) -> u32;
    fn eglDestroySurface(display: Handle, surface: Handle) -> u32;
    fn eglTerminate(display: Handle) -> u32;
    fn eglGetError() -> u32;
}
#[link(name="GLESv2")]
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
fn main() {
    unsafe {
        assert_eq!(gles_self_test::gpo_gles_self_test(), -1);
        let d = eglGetDisplay(ptr::null_mut()); assert!(!d.is_null());
        assert_ne!(eglInitialize(d, ptr::null_mut(), ptr::null_mut()), 0, "eglInitialize failed: {:#x}", eglGetError());
        assert_ne!(eglBindAPI(0x30a0), 0); // EGL_OPENGL_ES_API
        let attrs = [0x3033,1, 0x3040,4, 0x3024,8, 0x3023,8, 0x3022,8, 0x3021,8, 0x3038];
        let mut cfg = ptr::null_mut(); let mut count = 0;
        assert_ne!(eglChooseConfig(d, attrs.as_ptr(), &mut cfg, 1, &mut count), 0);
        assert!(count > 0 && !cfg.is_null());
        let surface = eglCreatePbufferSurface(d, cfg, [0x3057,4, 0x3056,4, 0x3038].as_ptr());
        assert!(!surface.is_null(), "pbuffer error {:#x}", eglGetError());
        let ctx = eglCreateContext(d, cfg, ptr::null_mut(), [0x3098,2,0x3038].as_ptr());
        assert!(!ctx.is_null(), "context error {:#x}", eglGetError());
        assert_ne!(eglMakeCurrent(d, surface, surface, ctx), 0);
        assert_eq!(gles_self_test::gpo_gles_self_test(), 0, "worker-thread EGL renderer self-test failed");
        assert_eq!(eglGetCurrentContext(), ctx, "worker must not replace caller context");
        let probe = gles_probe::Probe::new().expect("probe shader/VBO init failed");
        let mut texture = 0; glGenTextures(1, &mut texture); assert_ne!(texture, 0);
        glBindTexture(0x0de1, texture);
        glTexParameteri(0x0de1, 0x2801, 0x2600); glTexParameteri(0x0de1, 0x2800, 0x2600);
        let red: [u8;4] = [255, 0, 0, 255];
        glTexImage2D(0x0de1, 0, 0x1908, 1, 1, 0, 0x1908, 0x1401, red.as_ptr().cast());
        glViewport(0,0,4,4); glClearColor(0.,0.,1.,1.); glClear(0x4000);
        let verts = [-1.,-1.,0.,0., 1.,-1.,1.,0., -1.,1.,0.,1., 1.,1.,1.,1.];
        assert!(probe.draw(texture, &verts));
        let mut pixel = [0u8;4];
        glReadPixels(2,2,1,1,0x1908,0x1401,pixel.as_mut_ptr().cast());
        assert_eq!(glGetError(), 0, "GLES error");
        assert_eq!(pixel, red, "textured quad pixel mismatch");
        // Submit two separated quads in one GLES draw and test both plus the gap.
        glClear(0x4000);
        let quads = [
            -1.,-1.,0.,0., -0.5,-1.,1.,0., -1.,1.,0.,1.,
            -1.,1.,0.,1., -0.5,-1.,1.,0., -0.5,1.,1.,1.,
             0.5,-1.,0.,0., 1.,-1.,1.,0., 0.5,1.,0.,1.,
             0.5,1.,0.,1., 1.,-1.,1.,0., 1.,1.,1.,1.,
        ];
        assert!(probe.draw_quads(texture, &quads));
        for (x, expected) in [(0, red), (1, [0,0,255,255]), (3, red)] {
            glReadPixels(x,2,1,1,0x1908,0x1401,pixel.as_mut_ptr().cast());
            assert_eq!(pixel, expected, "batch pixel mismatch at x={x}");
        }
        assert_eq!(glGetError(), 0, "GLES batch error");
        probe.destroy(); glDeleteTextures(1, &texture);
        assert_ne!(eglMakeCurrent(d, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()), 0);
        assert_ne!(eglDestroyContext(d, ctx), 0); assert_ne!(eglDestroySurface(d, surface), 0); assert_ne!(eglTerminate(d), 0);
        println!("EGL/GLES textured quad pixel test passed");
    }
}
