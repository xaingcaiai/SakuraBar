use sakurabar::{animation::Scene, pack::Pack, renderer::Renderer};
use std::{fs::File, io::Write, path::Path};
fn save(path: &str, p: &[u8], w: usize, h: usize) {
    let mut e = png::Encoder::new(File::create(path).unwrap(), w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(p).unwrap()
}
fn main() {
    let packs = ["original", "silver_detective"].map(|id| Pack::load(Path::new("."), id).unwrap());
    let mut renders = packs.each_ref().map(|p| Renderer::new(p, 1.6));
    let mut scenes = [Scene::default(), Scene::default()];
    let mut out = std::io::stdout().lock();
    let (w, h) = (960, 720);
    let mut screen = vec![0u8; w * h * 4];
    let mut still = vec![0u8; w * 900 * 4];
    for n in 0..600 {
        let count = match n {
            0..=43 => 0,
            44..=143 => 1 + (n - 44) / 20,
            144..=202 => 5,
            203..=279 => 6,
            280..=342 => 5,
            343..=435 => 6,
            436..=500 => 7,
            _ => 6,
        };
        let vis = !(436..=500).contains(&n);
        let drop = if vis {
            (1. - (n as f32 - 500.) / 12.).clamp(0., 1.) * (n > 500) as u8 as f32
        } else {
            ((n - 436) as f32 / 22.).min(1.)
        };
        for i in 0..2 {
            let p = &packs[i];
            let st = &mut scenes[i];
            let r = &mut renders[i];
            st.target(count, vis, &p.time);
            st.tick(1000. / 60., &p.time);
            r.render(p, st, true, true);
            let c = &r.canvas;
            let edge = 305 + (drop * 55.) as i32;
            for y in 0..360 {
                for x in 0..w {
                    let u = x as f32 / w as f32;
                    let v = y as f32 / 360.;
                    let mut rgb = if i == 0 {
                        [48. + u * 54. + v * 9., 35. + u * 31., 60. + u * 37.]
                    } else {
                        [48. + u * 41., 58. + u * 46., 93. + u * 59.]
                    };
                    if y >= edge {
                        rgb = [33., 32., 46.]
                    }
                    let (xx, yy) = (x.wrapping_sub((w - c.w) / 2), (y - edge + c.hand) as usize);
                    if yy < c.h && xx < c.w {
                        let q = c.pixels[yy * c.w + xx];
                        for j in 0..3 {
                            rgb[j] = q[2 - j] as f32 + rgb[j] * (1. - q[3] as f32 / 255.)
                        }
                    }
                    let idx = ((360 * i + y as usize) * w + x) * 4;
                    screen[idx..idx + 4].copy_from_slice(&[
                        rgb[0] as u8,
                        rgb[1] as u8,
                        rgb[2] as u8,
                        255,
                    ]);
                }
            }
            if [30, 118, 260].contains(&n) {
                let row = if n == 30 {
                    0
                } else if n == 118 {
                    1
                } else {
                    2
                };
                let mut small = Renderer::new(p, 1.);
                small.render(p, st, true, true);
                for y in 0..300 {
                    for x in 0..480 {
                        let dst = ((row * 300 + y) * w + x + 480 * i) * 4;
                        let mut bg = if i == 0 {
                            [72., 48., 73.]
                        } else {
                            [57., 65., 99.]
                        };
                        if y >= 218 {
                            bg = [39., 34., 49.]
                        }
                        if (25..455).contains(&x) && (74..222).contains(&y) {
                            let q = small.canvas.pixels[(y - 74) * 430 + x - 25];
                            for j in 0..3 {
                                bg[j] = q[2 - j] as f32 + bg[j] * (1. - q[3] as f32 / 255.)
                            }
                        }
                        still[dst..dst + 4].copy_from_slice(&[
                            bg[0] as u8,
                            bg[1] as u8,
                            bg[2] as u8,
                            255,
                        ]);
                    }
                }
            }
        }
        if n == 260 {
            save("states.png", &still, w, 900)
        }
        if n == 30 {
            let mut plate = vec![255u8; 900 * 900 * 4];
            for row in 0..6 {
                for i in 0..2 {
                    let mut r = Renderer::new(&packs[i], 1.);
                    r.render(&packs[i], &scenes[i], false, true);
                    for y in 0..150 {
                        for x in 0..450 {
                            let idx = ((row * 150 + y) * 900 + i * 450 + x) * 4;
                            let mut bg = match row {
                                0 => [0, 0, 0],
                                1 => [255; 3],
                                2 => [230, 208, 222],
                                3 => [38, 46, 64],
                                4 => [x as u8, 140, 210],
                                _ => [
                                    (128. + 80. * ((x + y) as f32 / 12.).sin()) as u8,
                                    (128. + 72. * ((x * 2 + y * 3) as f32 / 25.).cos()) as u8,
                                    147,
                                ],
                            };
                            if x < 430 && y < 148 {
                                let q = r.canvas.pixels[y * 430 + x];
                                for j in 0..3 {
                                    bg[j] = (q[2 - j] as f32
                                        + bg[j] as f32 * (1. - q[3] as f32 / 255.))
                                        as u8
                                }
                            }
                            plate[idx..idx + 3].copy_from_slice(&bg)
                        }
                    }
                }
            }
            save("backgrounds.png", &plate, 900, 900)
        }
        out.write_all(&screen).unwrap();
    }
}
