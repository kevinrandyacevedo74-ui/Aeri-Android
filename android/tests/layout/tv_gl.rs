//! Linux/Mesa test of the actual TV painter. See docs/VALIDACION.md.
//! ES 2 must draw without OES_element_index_uint, even on Mesa with that extension.
#![cfg(target_os = "linux")]

use std::ffi::{CString, c_char, c_void};
use std::sync::{Arc, OnceLock, atomic::{AtomicBool, AtomicU32, Ordering}};
use egui::{Color32, ColorImage, Rect, TextureOptions, pos2, epaint::{ClippedPrimitive, ImageDelta, Mesh, Primitive}};
use egui_glow::{Painter, glow::{self, HasContext}};

type Handle = *mut c_void;
const NONE: i32 = 0x3038;
#[link(name = "libEGL.so.1", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn eglGetDisplay(id: Handle) -> Handle;
    fn eglInitialize(d: Handle, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(d: Handle, a: *const i32, cfg: *mut Handle, size: i32, count: *mut i32) -> u32;
    fn eglCreateContext(d: Handle, cfg: Handle, share: Handle, a: *const i32) -> Handle;
    fn eglCreatePbufferSurface(d: Handle, cfg: Handle, a: *const i32) -> Handle;
    fn eglMakeCurrent(d: Handle, draw: Handle, read: Handle, ctx: Handle) -> u32;
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
    fn eglDestroySurface(d: Handle, surface: Handle) -> u32;
    fn eglDestroyContext(d: Handle, ctx: Handle) -> u32;
    fn eglTerminate(d: Handle) -> u32;
}

type Draw = unsafe extern "system" fn(u32, i32, u32, *const c_void);
static DRAW: OnceLock<Draw> = OnceLock::new();
static LEGACY: AtomicBool = AtomicBool::new(false);
static KIND: AtomicU32 = AtomicU32::new(0);
unsafe extern "system" fn track_draw(mode: u32, count: i32, kind: u32, data: *const c_void) {
    KIND.store(kind, Ordering::Relaxed);
    // Model a driver without OES_element_index_uint. Its unsupported draw
    // leaves the cleared (black) framebuffer untouched.
    if LEGACY.load(Ordering::Relaxed) && kind == glow::UNSIGNED_INT {
        return;
    }
    unsafe { DRAW.get().unwrap()(mode, count, kind, data) }
}

#[test]
fn tv_paints_first_frame_and_large_mesh() {
    use std::ptr::null_mut;
    let major = match std::env::var("MESA_GLES_VERSION_OVERRIDE").as_deref() {
        Ok("2.0") => 2,
        _ => 3,
    };
    LEGACY.store(major == 2, Ordering::Relaxed);
    unsafe {
        let d = eglGetDisplay(null_mut());
        assert_ne!(eglInitialize(d, null_mut(), null_mut()), 0);
        let mut cfg = null_mut();
        let mut n = 0;
        // Pbuffer, ES 2, RGB8. EGL defaults to the OpenGL ES client API.
        let config = [0x3033, 1, 0x3040, 4, 0x3024, 8, 0x3023, 8, 0x3022, 8, NONE];
        assert_ne!(eglChooseConfig(d, config.as_ptr(), &mut cfg, 1, &mut n), 0);
        assert_eq!(n, 1);
        let surface = eglCreatePbufferSurface(d, cfg, [0x3057, 64, 0x3056, 64, NONE].as_ptr());
        let ctx = eglCreateContext(d, cfg, null_mut(), [0x3098, major, NONE].as_ptr());
        assert!(!surface.is_null() && !ctx.is_null());
        assert_ne!(eglMakeCurrent(d, surface, surface, ctx), 0);
        let gl = Arc::new(glow::Context::from_loader_function(|symbol| {
            let p = eglGetProcAddress(CString::new(symbol).unwrap().as_ptr());
            if symbol == "glDrawElements" {
                assert!(!p.is_null());
                DRAW.set(std::mem::transmute::<*const c_void, Draw>(p)).unwrap();
                track_draw as *const c_void
            } else {
                p
            }
        }));
        assert!(gl.version().is_embedded);
        assert_eq!(gl.version().major, major as u32);
        let mut painter = Painter::new(gl.clone(), "", None, false).unwrap();
        let rect = Rect::from_min_max(pos2(0., 0.), pos2(64., 64.));
        let white = ColorImage::filled([2, 2], Color32::WHITE);
        painter.set_texture(egui::TextureId::default(), &ImageDelta::full(white, TextureOptions::LINEAR));
        for count in [0, 16_384] {
            let mut mesh = Mesh::default();
            for _ in 0..count {
                mesh.add_colored_rect(Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)), Color32::RED);
            }
            // The last quad must survive the 16-bit boundary.
            mesh.add_colored_rect(rect.shrink(8.), Color32::GREEN);
            let primitive = ClippedPrimitive { clip_rect: rect, primitive: Primitive::Mesh(mesh) };
            painter.clear([64,64], [0., 0., 0., 1.]);
            painter.paint_primitives([64,64], 1., &[primitive]);
            let pixels = painter.read_screen_rgba([64,64]);
            assert_eq!(gl.get_error(), glow::NO_ERROR);
            assert_eq!(pixels[(32,32)], Color32::GREEN);
            assert_eq!(pixels[(62,62)], Color32::BLACK);
            assert_eq!(KIND.load(Ordering::Relaxed), if major == 2 { glow::UNSIGNED_SHORT } else { glow::UNSIGNED_INT });
        }
        println!("{}: first frame and large mesh OK", gl.get_parameter_string(glow::VERSION));
        painter.destroy();
        eglMakeCurrent(d, null_mut(), null_mut(), null_mut());
        eglDestroySurface(d, surface);
        eglDestroyContext(d, ctx);
        eglTerminate(d);
    }
}
