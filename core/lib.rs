#[path = "../animation/mod.rs"]
pub mod animation;
#[cfg(any(test, target_os = "macos"))]
mod bridge;
pub mod config;
pub mod pack;
#[path = "../renderer/mod.rs"]
pub mod renderer;
include!(concat!(env!("OUT_DIR"), "/data.rs"));
pub fn asset(key: &str) -> &'static [u8] {
    DATA.iter().find(|(k, _)| *k == key).unwrap().1
}
pub fn position(origin: i32, width: i32, object: i32, ratio: f64) -> i32 {
    origin + ((width - object).max(0) as f64 * ratio.clamp(0., 1.)).round() as i32
}
pub fn anchor(bottom: i32, height: i32, reveal: f32, mode: u8, hand: i32) -> i32 {
    let r = reveal.clamp(0., 1.);
    let edge = bottom - (height as f32 * if mode == 3 { 1. } else { r }).round() as i32;
    edge - hand
        + ((1. - r)
            * hand as f32
            * match mode {
                1 => 0.61,
                2 => 1.,
                _ => 0.,
            })
        .round() as i32
}
