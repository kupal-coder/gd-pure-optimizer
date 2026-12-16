//! GLES 3.1 compute validation in an isolated EGL pbuffer; never hooks GD.
//! Run only where ES 3.1 compute and SSBOs are available.
use std::ffi::{c_char, c_void, CString};
use std::{mem, ptr, slice};
type Handle = *mut c_void;
#[link(name="EGL")]
extern "C" {
    fn eglGetDisplay(native: Handle) -> Handle;
    fn eglInitialize(d: Handle, major:*mut i32, minor:*mut i32)->u32;
    fn eglBindAPI(api:u32)->u32;
    fn eglChooseConfig(d:Handle, attrs:*const i32, configs:*mut Handle, size:i32, count:*mut i32)->u32;
    fn eglCreatePbufferSurface(d:Handle, cfg:Handle, attrs:*const i32)->Handle;
    fn eglCreateContext(d:Handle, cfg:Handle, share:Handle, attrs:*const i32)->Handle;
    fn eglMakeCurrent(d:Handle, draw:Handle, read:Handle, ctx:Handle)->u32;
    fn eglDestroyContext(d:Handle, ctx:Handle)->u32;
    fn eglDestroySurface(d:Handle, surf:Handle)->u32;
    fn eglTerminate(d:Handle)->u32;
}
#[link(name="GLESv2")]
extern "C" {
    fn glGetString(name:u32)->*const u8;
    fn glGetIntegerv(pname:u32, out:*mut i32);
    fn glGetError()->u32;
    fn glCreateShader(kind:u32)->u32;
    fn glShaderSource(s:u32,n:i32,source:*const *const c_char,len:*const i32);
    fn glCompileShader(s:u32);
    fn glGetShaderiv(s:u32,p:u32,out:*mut i32);
    fn glGetShaderInfoLog(s:u32,cap:i32,len:*mut i32,log:*mut c_char);
    fn glDeleteShader(s:u32);
    fn glCreateProgram()->u32;
    fn glAttachShader(p:u32,s:u32);
    fn glLinkProgram(p:u32);
    fn glGetProgramiv(p:u32,name:u32,out:*mut i32);
    fn glGetProgramInfoLog(p:u32,cap:i32,len:*mut i32,log:*mut c_char);
    fn glDeleteProgram(p:u32);
    fn glUseProgram(p:u32);
    fn glGenBuffers(n:i32,buffers:*mut u32);
    fn glDeleteBuffers(n:i32,buffers:*const u32);
    fn glBindBuffer(target:u32,b:u32);
    fn glBindBufferBase(target:u32,index:u32,b:u32);
    fn glBufferData(target:u32,size:isize,data:*const c_void,usage:u32);
    fn glDispatchCompute(x:u32,y:u32,z:u32);
    fn glMemoryBarrier(flags:u32);
    fn glMapBufferRange(target:u32,offset:isize,length:isize,access:u32)->*mut c_void;
    fn glUnmapBuffer(target:u32)->u8;
}
const SSBO:u32=0x90d2;
const DYNAMIC_DRAW:u32=0x88e8;
const SHADER_STORAGE_BARRIER:u32=0x2000;
const BUFFER_UPDATE_BARRIER:u32=0x0200;
unsafe fn program(source:&str)->u32 {
    let shader=glCreateShader(0x91b9); assert_ne!(shader,0);
    let text=CString::new(source).unwrap(); let p=text.as_ptr();
    glShaderSource(shader,1,&p,ptr::null()); glCompileShader(shader);
    let mut ok=0; glGetShaderiv(shader,0x8b81,&mut ok);
    if ok==0 { let mut log=[0i8;4096]; glGetShaderInfoLog(shader,4096,ptr::null_mut(),log.as_mut_ptr()); panic!("compute shader compile: {}",std::ffi::CStr::from_ptr(log.as_ptr()).to_string_lossy()); }
    let program=glCreateProgram(); assert_ne!(program,0); glAttachShader(program,shader); glLinkProgram(program); glDeleteShader(shader);
    glGetProgramiv(program,0x8b82,&mut ok);
    if ok==0 { let mut log=[0i8;4096]; glGetProgramInfoLog(program,4096,ptr::null_mut(),log.as_mut_ptr()); panic!("compute shader link: {}",std::ffi::CStr::from_ptr(log.as_ptr()).to_string_lossy()); }
    program
}
unsafe fn buffer<T>(items:&[T])->u32 {
    let mut b=0; glGenBuffers(1,&mut b); assert_ne!(b,0); glBindBuffer(SSBO,b);
    glBufferData(SSBO,mem::size_of_val(items) as isize,items.as_ptr().cast(),DYNAMIC_DRAW); b
}
unsafe fn bind(index:u32,b:u32) { glBindBufferBase(SSBO,index,b); }
unsafe fn read_words(b:u32,n:usize)->Vec<u32> {
    glBindBuffer(SSBO,b); let p=glMapBufferRange(SSBO,0,(n*4) as isize,1) as *const u32;
    assert!(!p.is_null(),"glMapBufferRange failed"); let v=slice::from_raw_parts(p,n).to_vec();
    assert_ne!(glUnmapBuffer(SSBO),0); v
}
fn visible(r:[f32;4],v:[f32;4])->bool {
    let valid=|a:[f32;4]| a.iter().all(|x|x.is_finite()) && a[0]<=a[2] && a[1]<=a[3];
    !valid(r) || !valid(v) || !(r[2]<v[0] || r[0]>v[2] || r[3]<v[1] || r[1]>v[3])
}
unsafe fn run_case(programs:[u32;4],n:usize,view:[f32;4], seed:u32) {
    assert!(n>0); let groups=(n+63)/64; let mut objects=Vec::new(); let mut expected=Vec::new(); let mut state=seed;
    for i in 0..n {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let x=(state%40) as f32 - 20.;
        let r=if i%17==0 {[f32::NAN,0.,1.,1.]} else {[x,0.,x+1.,1.]};
        if visible(r,view) { expected.push(i as u32); } objects.extend_from_slice(&r);
    }
    let mut params=[0u32;8]; for i in 0..4 {params[i]=view[i].to_bits();} params[4]=n as u32;
    let objects=buffer(&objects); let flags=buffer(&vec![0u32;n]); let params=buffer(&params);
    let prefix=buffer(&vec![0u32;n]); let totals=buffer(&vec![0u32;groups]);
    let mut offsets_init=vec![0u32;groups+1]; offsets_init[0]=n as u32;
    let offsets=buffer(&offsets_init); let result=buffer(&[0u32]); let group_count=buffer(&[groups as u32]);
    let count=buffer(&[n as u32]); let output=buffer(&vec![u32::MAX;n]);
    glUseProgram(programs[0]); bind(0,objects); bind(1,flags); bind(2,params); glDispatchCompute(groups as u32,1,1); glMemoryBarrier(SHADER_STORAGE_BARRIER);
    glUseProgram(programs[1]); bind(0,flags); bind(1,prefix); bind(2,totals); bind(3,count); glDispatchCompute(groups as u32,1,1); glMemoryBarrier(SHADER_STORAGE_BARRIER);
    glUseProgram(programs[2]); bind(0,totals); bind(1,offsets); bind(2,result); bind(3,group_count); glDispatchCompute(1,1,1); glMemoryBarrier(SHADER_STORAGE_BARRIER);
    glUseProgram(programs[3]); bind(0,flags); bind(1,prefix); bind(2,offsets); bind(3,output); glDispatchCompute(groups as u32,1,1); glMemoryBarrier(BUFFER_UPDATE_BARRIER);
    assert_eq!(glGetError(),0,"GLES compute command error");
    let count_visible=read_words(result,1)[0] as usize; assert_eq!(count_visible,expected.len());
    let actual=read_words(output,n); assert_eq!(&actual[..count_visible],expected.as_slice());
    assert_eq!(read_words(offsets,groups+1)[0],n as u32,"offset stage must preserve count");
    let all=[objects,flags,params,prefix,totals,offsets,result,group_count,count,output]; glDeleteBuffers(all.len() as i32,all.as_ptr());
}
fn main() { unsafe {
    let d=eglGetDisplay(ptr::null_mut()); assert!(!d.is_null()); assert_ne!(eglInitialize(d,ptr::null_mut(),ptr::null_mut()),0); assert_ne!(eglBindAPI(0x30a0),0);
    let attrs=[0x3033,1,0x3040,4,0x3024,8,0x3023,8,0x3022,8,0x3038]; let mut cfg=ptr::null_mut(); let mut count=0;
    assert_ne!(eglChooseConfig(d,attrs.as_ptr(),&mut cfg,1,&mut count),0); assert!(count>0);
    let surf=eglCreatePbufferSurface(d,cfg,[0x3057,1,0x3056,1,0x3038].as_ptr()); assert!(!surf.is_null());
    let ctx=eglCreateContext(d,cfg,ptr::null_mut(),[0x3098,3,0x3038].as_ptr()); assert!(!ctx.is_null()); assert_ne!(eglMakeCurrent(d,surf,surf,ctx),0);
    let mut major=0; let mut minor=0; glGetIntegerv(0x821b,&mut major); glGetIntegerv(0x821c,&mut minor);
    assert!(major>3 || (major==3 && minor>=1),"GLES 3.1 required; got {}.{}",major,minor);
    let version=glGetString(0x1f02); assert!(!version.is_null()); println!("{}",std::ffi::CStr::from_ptr(version.cast()).to_string_lossy());
    let programs=[program(include_str!("../shaders/visibility.comp")),program(include_str!("../shaders/visibility_scan.comp")),program(include_str!("../shaders/visibility_offsets.comp")),program(include_str!("../shaders/visibility_scatter.comp"))];
    for n in [1,63,64,65,127,128,129,4097] { run_case(programs,n,[-10.,-10.,10.,10.],0x47504f+n as u32); }
    run_case(programs,129,[f32::NAN,0.,1.,1.],3);
    for p in programs {glDeleteProgram(p);} assert_ne!(eglMakeCurrent(d,ptr::null_mut(),ptr::null_mut(),ptr::null_mut()),0);
    assert_ne!(eglDestroyContext(d,ctx),0); assert_ne!(eglDestroySurface(d,surf),0); assert_ne!(eglTerminate(d),0);
    println!("GLES compute visibility and stable compaction passed");
} }
