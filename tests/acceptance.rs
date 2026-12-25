use sakurabar::{
    anchor,
    animation::Scene,
    config::Config,
    pack::{valid_id, Pack},
    position,
    renderer::Renderer,
};
use std::path::Path;
fn pet() -> Pack {
    Pack::load(Path::new("."), "original").unwrap()
}
#[test]
fn all_counts() {
    let p = pet();
    for a in 0..=9 {
        for b in 0..=9 {
            let mut s = Scene::default();
            for n in [a, b] {
                s.target(n, true, &p.time);
                s.tick(3000., &p.time);
                assert_eq!(s.actual, n);
                assert_eq!(s.shown, n.min(6));
                assert_eq!(s.hero.value, if n >= 6 { 1. } else { 0. });
                for (i, f) in s.petals.iter().enumerate() {
                    assert_eq!(f.value, (n > i) as u8 as f32)
                }
                assert!(!s.moving())
            }
        }
    }
}
#[test]
fn no_retrigger_at_cap() {
    let p = pet();
    let mut s = Scene::default();
    s.target(6, true, &p.time);
    s.tick(750., &p.time);
    for n in [7, 9, 6] {
        s.target(n, true, &p.time);
        assert!(!s.moving());
        assert_eq!(s.hero.pulse(), 0.)
    }
}
#[test]
fn exit_is_independent() {
    let p = pet();
    let t = &p.time;
    let mut s = Scene::default();
    s.target(5, true, t);
    s.tick(600., t);
    s.target(6, true, t);
    s.tick(93., t);
    assert!(s.hero.value > 0.3 && s.hero.value < 1.);
    s.tick(400., t);
    s.target(5, true, t);
    s.tick(60., t);
    assert_eq!(s.hero.value, 1.);
    assert!(s.petals[5].value < 1.);
    s.tick(140., t);
    assert_eq!(s.petals[5].value, 0.);
    assert!(s.hero.value > 0.);
    for x in &s.petals[..5] {
        assert_eq!(x.value, 1.)
    }
}
#[test]
fn rapid_reversals() {
    let p = pet();
    let t = &p.time;
    let mut s = Scene::default();
    for i in 0..50000 {
        let n = [5, 6, 5, 0, 6, 2, 3, 6, 7, 6][i % 10];
        let before = s.hero.value;
        s.target(n, i % 7 != 0, t);
        assert_eq!(s.hero.value, before);
        s.tick((i % 45) as f32, t);
        assert!((0.0..=1.).contains(&s.hero.value));
        assert!(s.petals.iter().all(|v| (0.0..=1.).contains(&v.value)));
    }
    s.target(8, false, t);
    s.tick(1000., t);
    assert_eq!(s.actual, 8);
    assert_eq!(s.shown, 0);
    s.target(s.actual, true, t);
    s.tick(1000., t);
    assert_eq!(s.hero.value, 1.);
}
#[test]
fn geometry() {
    for bottom in [1080, 1440, 2160, 0] {
        for h in [40, 48, 72, 96] {
            for step in (0..=h).chain((0..=h).rev()) {
                let y = anchor(bottom, h, step as f32 / h as f32, 0, 89);
                assert_eq!(y + 89, bottom - step);
            }
        }
    }
    assert_eq!(position(-1920, 1920, 300, 1.2), -300);
    assert_eq!(position(0, 1280, 300, -0.1), 0);
    for mode in 0..=3 {
        assert_eq!(anchor(1080, 48, 1., mode, 60), 972)
    }
    assert_eq!(anchor(1080, 48, 0., 2, 60), 1080);
}
#[test]
fn masks_and_hidpi() {
    for id in ["original", "silver_detective"] {
        let p = Pack::load(Path::new("."), id).unwrap();
        for sc in [0.2, 0.41, 0.62, 1., 1.5, 2.5] {
            let mut r = Renderer::new(&p, sc);
            let mut s = Scene::default();
            r.render(&p, &s, false, true);
            let c = &r.canvas;
            if sc == 1. {
                let alpha = c.pixels[c.w * 127 + 122][3];
                assert!(alpha > 20 && alpha < 165)
            }
            for on in [true, false] {
                let mask = r.hit_mask(on);
                assert!(mask.iter().any(|p| p[3] > 0));
                for (i, q) in mask.iter().enumerate() {
                    if i % c.w > c.w * 3 / 5 || i / c.w >= c.hand as usize - 2 {
                        assert_eq!(q[3], 0)
                    }
                }
            }
            s.target(6, true, &p.time);
            s.tick(600., &p.time);
            r.render(&p, &s, true, true);
            assert!(r
                .canvas
                .pixels
                .iter()
                .all(|p| p[..3].iter().all(|v| *v <= p[3])));
        }
    }
}
#[test]
fn pack_paths() {
    for s in ["", ".", "../x", "..\\evil", "a:b", "//", "a/b"] {
        assert!(!valid_id(s))
    }
}
#[test]
fn migration() {
    let mut c: Config =
        serde_json::from_str(r#"{"scale":900,"new_option":17,"positions":{"monitor":0.75}}"#)
            .unwrap();
    c.clamp_all();
    assert_eq!(c.scale, 250);
    assert_eq!(c.positions["monitor"], 0.75);
    assert_eq!(serde_json::to_value(c).unwrap()["new_option"], 17);
}
