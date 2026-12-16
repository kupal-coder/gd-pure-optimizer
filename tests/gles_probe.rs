// Host-only mock GL test. This cannot validate a real GLES driver or pixels.
#[path = "../rust/src/gles_probe.rs"] mod gles_probe;
use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering::SeqCst};
static FAIL: AtomicI32 = AtomicI32::new(0);
static SHADERS_DELETED: AtomicU32 = AtomicU32::new(0);
static PROGRAMS_DELETED: AtomicU32 = AtomicU32::new(0);
static BUFFERS_DELETED: AtomicU32 = AtomicU32::new(0);
static DRAWS: AtomicU32 = AtomicU32::new(0);
#[no_mangle] extern "C" fn glCreateShader(kind:u32)->u32 { if FAIL.load(SeqCst)==1 && kind==0x8b30 {0} else {kind} }
#[no_mangle] extern "C" fn glShaderSource(_:u32,_:i32,_:*const *const c_char,_:*const i32) {}
#[no_mangle] extern "C" fn glCompileShader(_:u32) {}
#[no_mangle] unsafe extern "C" fn glGetShaderiv(_:u32,_:u32,out:*mut i32) { *out = if FAIL.load(SeqCst)==2 {0} else {1}; }
#[no_mangle] extern "C" fn glDeleteShader(_:u32) { SHADERS_DELETED.fetch_add(1,SeqCst); }
#[no_mangle] extern "C" fn glCreateProgram()->u32 { if FAIL.load(SeqCst)==3 {0} else {42} }
#[no_mangle] extern "C" fn glAttachShader(_:u32,_:u32) {}
#[no_mangle] extern "C" fn glBindAttribLocation(_:u32,_:u32,_:*const c_char) {}
#[no_mangle] extern "C" fn glLinkProgram(_:u32) {}
#[no_mangle] unsafe extern "C" fn glGetProgramiv(_:u32,_:u32,out:*mut i32) { *out = if FAIL.load(SeqCst)==4 {0} else {1}; }
#[no_mangle] extern "C" fn glGetUniformLocation(_:u32,_:*const c_char)->i32 { if FAIL.load(SeqCst)==5 {-1} else {3} }
#[no_mangle] extern "C" fn glDeleteProgram(_:u32) { PROGRAMS_DELETED.fetch_add(1,SeqCst); }
#[no_mangle] unsafe extern "C" fn glGenBuffers(_:i32,out:*mut u32) { *out = if FAIL.load(SeqCst)==6 {0} else {7}; }
#[no_mangle] extern "C" fn glDeleteBuffers(_:i32,_:*const u32) { BUFFERS_DELETED.fetch_add(1,SeqCst); }
#[no_mangle] extern "C" fn glBindBuffer(_:u32,_:u32) {}
#[no_mangle] extern "C" fn glBufferData(_:u32,_:isize,_:*const c_void,_:u32) {}
#[no_mangle] extern "C" fn glUseProgram(_:u32) {}
#[no_mangle] extern "C" fn glActiveTexture(_:u32) {}
#[no_mangle] extern "C" fn glBindTexture(_:u32,_:u32) {}
#[no_mangle] extern "C" fn glUniform1i(_:i32,_:i32) {}
#[no_mangle] extern "C" fn glEnableVertexAttribArray(_:u32) {}
#[no_mangle] extern "C" fn glVertexAttribPointer(_:u32,_:i32,_:u32,_:u8,_:i32,_:*const c_void) {}
#[no_mangle] extern "C" fn glDrawArrays(mode:u32,first:i32,count:i32) {
    assert!(first == 0 && ((mode == 5 && count == 4) || (mode == 4 && count == 12)));
    DRAWS.fetch_add(1,SeqCst);
}

#[test]
fn construction_failure_cleanup_and_draw_submission() {
    unsafe {
        for (failure, shaders, programs) in [(1,1,0), (2,1,0), (3,2,0), (4,2,1), (5,2,1), (6,2,1)] {
            FAIL.store(failure,SeqCst); SHADERS_DELETED.store(0,SeqCst); PROGRAMS_DELETED.store(0,SeqCst);
            assert!(gles_probe::Probe::new().is_none());
            assert_eq!(SHADERS_DELETED.load(SeqCst), shaders);
            assert_eq!(PROGRAMS_DELETED.load(SeqCst), programs);
        }
        FAIL.store(0,SeqCst); BUFFERS_DELETED.store(0,SeqCst); DRAWS.store(0,SeqCst);
        let probe = gles_probe::Probe::new().unwrap();
        let mut vertices = [0.0;16];
        assert!(!probe.draw(0, &vertices));
        vertices[4] = f32::NAN;
        assert!(!probe.draw(1, &vertices));
        vertices[4] = 1.0;
        assert!(probe.draw(1, &vertices));
        assert_eq!(DRAWS.load(SeqCst),1);
        assert!(!probe.draw_quads(1, &[]));
        assert!(!probe.draw_quads(1, &[0.; 23]));
        assert!(probe.draw_quads(1, &[0.; 48]));
        assert_eq!(DRAWS.load(SeqCst),2);
        probe.destroy();
        assert_eq!(BUFFERS_DELETED.load(SeqCst),1);
    }
}
