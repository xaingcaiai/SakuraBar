//! Main-thread C ABI. Swift copies the BGRA frame before the next call.
use crate::{animation::Scene, config::Config, pack::Pack, renderer::Renderer};
use std::{
    ffi::{c_char, CStr},
    path::PathBuf,
};
pub struct Engine {
    home: PathBuf,
    c: Config,
    p: Pack,
    r: Renderer,
    s: Scene,
}
#[no_mangle]
pub unsafe extern "C" fn sb_open(path: *const c_char) -> *mut Engine {
    let home = PathBuf::from(CStr::from_ptr(path).to_string_lossy().as_ref());
    let c = Config::load(&home);
    let p = Pack::load(&home, &c.skin).unwrap_or_else(|| Pack::load(&home, "original").unwrap());
    let r = Renderer::new(&p, 1.);
    let _ = c.save(&home);
    Box::into_raw(Box::new(Engine {
        home,
        c,
        p,
        r,
        s: Scene::default(),
    }))
}
#[no_mangle]
pub unsafe extern "C" fn sb_close(h: *mut Engine) {
    drop(Box::from_raw(h))
}
#[no_mangle]
pub unsafe extern "C" fn sb_reload(h: &mut Engine) {
    let c = Config::load(&h.home);
    if c.skin != h.c.skin {
        if let Some(p) = Pack::load(&h.home, &c.skin) {
            h.p = p;
            h.r = Renderer::new(&h.p, 1.);
            h.s = Scene::default()
        }
    }
    h.c = c
}
#[no_mangle]
pub unsafe extern "C" fn sb_draw(
    h: &mut Engine,
    count: i32,
    visible: i32,
    scale: f32,
    dt: f32,
    meta: *mut i32,
) -> *const u8 {
    let scale = (scale * h.c.scale as f32 / 100.).clamp(0.12, 4.);
    if (h.r.canvas.s - scale).abs() > 0.001 {
        h.r = Renderer::new(&h.p, scale);
    }
    let n = if h.c.mode == 3 {
        h.c.manual as usize
    } else {
        count.max(0) as usize
    };
    h.s.target(n, visible != 0, &h.p.time);
    h.s.tick(dt * h.c.speed as f32 / 100., &h.p.time);
    h.r.render_quality(&h.p, &h.s, h.c.idle, h.c.effects, h.c.light_fx);
    let canvas = &h.r.canvas;
    let motion = h.s.moving() || (h.c.idle && h.c.effects && !h.c.light_fx && h.s.shown > 0);
    std::ptr::copy_nonoverlapping(
        [canvas.w as i32, canvas.h as i32, canvas.hand, motion as i32].as_ptr(),
        meta,
        4,
    );
    canvas.bytes().as_ptr()
}
