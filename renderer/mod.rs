// Preserve the 1.1.0 animation samples exactly.
#[allow(clippy::approx_constant)]
const LEGACY_PHASE: f32 = 3.14159;
use crate::{animation::Scene, asset, pack::Pack};
type Pixel = [u8; 4]; // Premultiplied BGRA
pub struct Texture {
    w: usize,
    h: usize,
    p: Vec<Pixel>,
}
fn mul(x: u8, y: u8) -> u8 {
    ((x as u32 * y as u32 + 127) / 255) as u8
}
fn over(dst: &mut Pixel, src: Pixel, opacity: u8) {
    let inv = 255 - mul(src[3], opacity);
    for i in 0..4 {
        dst[i] = mul(dst[i], inv).saturating_add(mul(src[i], opacity));
    }
}
impl Texture {
    pub fn decode(data: &[u8]) -> Option<Self> {
        let mut decoder = png::Decoder::new(data);
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut r = decoder.read_info().ok()?;
        let (w, h) = r.info().size();
        if w > 1200 || h > 1200 || w == 0 || h == 0 {
            return None;
        }
        let mut bytes = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut bytes).ok()?;
        if info.color_type != png::ColorType::Rgba {
            return None;
        }
        let p = bytes
            .chunks_exact(4)
            .map(|x| [mul(x[2], x[3]), mul(x[1], x[3]), mul(x[0], x[3]), x[3]])
            .collect();
        Some(Self {
            w: w as usize,
            h: h as usize,
            p,
        })
    }
    pub fn thumbnail(&self) -> Self {
        self.scaled(120, 64)
    }
    pub fn pixels(&self) -> &[[u8; 4]] {
        &self.p
    }
    pub fn dims(&self) -> [u32; 2] {
        [self.w as u32, self.h as u32]
    }
    fn sample(&self, x: usize, y: usize, w: usize, h: usize) -> Pixel {
        let u = ((x as f32 + 0.5) * self.w as f32 / w as f32 - 0.5).max(0.);
        let v = ((y as f32 + 0.5) * self.h as f32 / h as f32 - 0.5).max(0.);
        let i = u as usize;
        let j = v as usize;
        let k = (i + 1).min(self.w - 1);
        let l = (j + 1).min(self.h - 1);
        let (a, b, c, d) = (
            self.p[j * self.w + i],
            self.p[j * self.w + k],
            self.p[l * self.w + i],
            self.p[l * self.w + k],
        );
        let (u, v) = (u - i as f32, v - j as f32);
        std::array::from_fn(|z| {
            (((1. - u) * a[z] as f32 + u * b[z] as f32) * (1. - v)
                + ((1. - u) * c[z] as f32 + u * d[z] as f32) * v
                + 0.5) as u8
        })
    }
    fn scaled(&self, w: usize, h: usize) -> Self {
        let mut p = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                if self.w >= w * 2 && self.h >= h * 2 {
                    let a = self.sample(x * 2, y * 2, w * 2, h * 2);
                    let b = self.sample(x * 2 + 1, y * 2, w * 2, h * 2);
                    let c = self.sample(x * 2, y * 2 + 1, w * 2, h * 2);
                    let d = self.sample(x * 2 + 1, y * 2 + 1, w * 2, h * 2);
                    p.push(std::array::from_fn(|i| {
                        ((a[i] as u16 + b[i] as u16 + c[i] as u16 + d[i] as u16 + 2) / 4) as u8
                    }))
                } else {
                    p.push(self.sample(x, y, w, h))
                }
            }
        }
        Self { w, h, p }
    }
}
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub s: f32,
    pub hand: i32,
    pub pixels: Vec<Pixel>,
}
impl Canvas {
    pub fn bytes(&self) -> &[u8] {
        self.pixels.as_flattened()
    }
    fn draw(&mut self, t: &Texture, x: f32, y: f32, w: f32, h: f32, opacity: f32) {
        if opacity <= 0. {
            return;
        }
        let (x, y) = ((x * self.s).round() as i32, (y * self.s).round() as i32);
        let (w, h) = ((w * self.s).round() as usize, (h * self.s).round() as usize);
        let op = (opacity * 255.) as u8;
        for dy in 0..h {
            let yy = (y + dy as i32) as usize;
            if yy >= self.h {
                continue;
            }
            for dx in 0..w {
                let xx = (x + dx as i32) as usize;
                if xx >= self.w {
                    continue;
                }
                let p = if t.w == w && t.h == h {
                    t.p[dy * w + dx]
                } else {
                    t.sample(dx, dy, w, h)
                };
                if p[3] > 0 {
                    over(&mut self.pixels[yy * self.w + xx], p, op)
                }
            }
        }
    }
    fn light(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: [u8; 3], k: f32) {
        if k < 0.01 {
            return;
        }
        let (x, y, rx, ry) = (x * self.s, y * self.s, rx * self.s, ry * self.s);
        for j in (y - ry) as usize..((y + ry + 1.) as usize).min(self.h) {
            let dy = ((j as f32 - y) / ry).powi(2);
            for i in (x - rx) as usize..((x + rx + 1.) as usize).min(self.w) {
                let z = 1. - dy - ((i as f32 - x) / rx).powi(2);
                if z > 0. {
                    over(
                        &mut self.pixels[j * self.w + i],
                        [color[2], color[1], color[0], 255],
                        (k * z * z * 255.) as u8,
                    )
                }
            }
        }
    }
}
pub struct Renderer {
    pub canvas: Canvas,
    front: Texture,
    back: Texture,
    lit: Texture,
    dim: Texture,
    star: Texture,
}
impl Renderer {
    pub fn new(pack: &Pack, s: f32) -> Self {
        let s = s.clamp(0.12, 4.);
        let n = |a: f32| (a * s).round() as usize;
        let w = n(430.);
        let h = n(148.);
        let image = |key: &str| Texture::decode(asset(key)).unwrap();
        Self {
            canvas: Canvas {
                w,
                h,
                s,
                hand: n(20. + pack.meta.hands[0][1] + pack.meta.offset[1]) as i32,
                pixels: vec![[0; 4]; w * h],
            },
            front: pack.active.scaled(n(240.), n(128.)),
            back: pack.inactive.scaled(n(240.), n(128.)),
            lit: pack
                .lit
                .scaled(n(pack.meta.counter.size), n(pack.meta.counter.size)),
            dim: pack
                .dim
                .scaled(n(pack.meta.counter.dim_size), n(pack.meta.counter.dim_size)),
            star: image("effects/star.png"),
        }
    }
    pub fn hit_mask(&self, awake: bool) -> Vec<Pixel> {
        let c = &self.canvas;
        let mut p = vec![[0; 4]; c.w * c.h];
        let t = if awake { &self.front } else { &self.back };
        for j in 0..t.h {
            let y = j + (20. * c.s).round() as usize;
            if y + 2 >= c.hand as usize || y >= c.h {
                continue;
            }
            for i in 0..t.w {
                if t.p[j * t.w + i][3] > 42 {
                    p[y * c.w + i] = [0, 0, 0, 1]
                }
            }
        }
        p
    }
    pub fn render(&mut self, pack: &Pack, state: &Scene, idle: bool, fx: bool) {
        self.render_quality(pack, state, idle, fx, false)
    }
    pub fn render_quality(&mut self, pack: &Pack, state: &Scene, idle: bool, fx: bool, low: bool) {
        let spec = &pack.meta.counter;
        let feather = spec.motion == "quill";
        let c = &mut self.canvas;
        c.pixels.fill([0; 4]);
        let color = if spec.layout.is_some() {
            spec.accent
        } else {
            pack.meta.color
        };
        let a = state.hero.value;
        let burst = state.hero.pulse() * fx as u8 as f32;
        let t = if idle { state.clock * 0.001 } else { 0. };
        let [x, y] = pack.meta.offset;
        let y = y + 20.;
        let [first, cy, gap] = pack.meta.flowers;
        let cy = cy + 20.;
        for (i, f) in state.petals.iter().enumerate() {
            let x = first + i as f32 * gap;
            let v = f.value;
            let b = f.pulse() * fx as u8 as f32;
            if fx && feather {
                let pulse = if state.hero.end > 0. && state.hero.progress() < 1. {
                    let phase = state.hero.progress() * 9. - i as f32 - 2.;
                    (1. - phase.abs() / 1.55).max(0.)
                } else {
                    0.
                };
                c.light(
                    x,
                    cy + 3.,
                    22.,
                    24.,
                    color,
                    spec.glow * (0.29 * v + 0.4 * b + 0.32 * pulse),
                );
                if !low {
                    c.light(x - 1., cy - 4., 12., 18., spec.spark, pulse * 0.58);
                }
            }
            if fx && !feather {
                c.light(
                    x,
                    cy + 13.,
                    27.,
                    42.,
                    color,
                    spec.glow * (0.31 * v + 0.45 * b),
                );
                if !low {
                    for j in [-1., 1.] {
                        c.light(
                            x + j * 8.,
                            cy - 4.,
                            4.,
                            41. + 28. * b,
                            color,
                            spec.glow * (0.18 * v + 0.42 * b),
                        )
                    }
                }
            }
            let dd = spec.dim_size;
            c.draw(&self.dim, x - dd / 2., cy - dd / 2., dd, dd, 1. - v);
            let d = spec.size + 4. * b;
            c.draw(
                &self.lit,
                x - d / 2.,
                cy - d / 2.,
                d,
                d,
                if feather { v * v } else { v },
            );
            if feather && fx && !low {
                let p = f.progress();
                let beam = if f.end == 1. {
                    (p * 1.7).min(1.)
                } else {
                    1. - p
                };
                c.light(
                    x - 11. + 21. * beam,
                    cy + 12. - 24. * beam,
                    9.,
                    11.,
                    [250, 239, 255],
                    b * 1.4,
                );
            }

            c.light(
                x,
                cy,
                26.,
                26.,
                [255, 249, 251],
                b * if feather {
                    0.22
                } else if f.end == 1. {
                    1.35
                } else {
                    0.21
                },
            );
            if fx && !low {
                let r = (i as f32 * 0.372 + t * 0.47).fract();
                let k = 3. + 5. * b + 2. * (t * 4. + i as f32).sin();
                c.draw(
                    &self.star,
                    x - 9. + i as f32 % 3. * 7.,
                    cy - 16. - r * 30.,
                    k,
                    k,
                    (r * LEGACY_PHASE).sin() * v * 0.8 + b,
                );
            }
        }
        if fx {
            c.light(124., 99., 121., 83., color, 0.23 * a + burst * 0.7)
        }
        c.draw(&self.back, x, y, 240., 128., 1. - a);
        c.draw(&self.front, x, y, 240., 128., a);
        if fx {
            c.light(
                124.,
                112. - burst * 19.,
                100.,
                84.,
                if feather {
                    [209, 187, 255]
                } else {
                    [255, 225, 244]
                },
                0.84 * burst,
            );
            c.light(134., 115., 64., 32., [255, 255, 246], 0.53 * burst);
            if let Some([hx, hy]) = spec.highlight {
                let z = state.hero.progress();
                let glow = if state.hero.end == 1. {
                    burst
                } else {
                    burst * 0.4
                };
                c.light(hx, hy + 20., 24., 22., spec.spark, glow * 0.85);
                c.draw(
                    &self.star,
                    hx - 18. + 24. * z,
                    hy + 24. - 22. * z,
                    14.,
                    15.,
                    glow,
                );
            }
            if low {
                return;
            }
            let size = 49. + burst * 8.;
            let bob = (t * 3.).sin() * 2.;
            c.draw(
                &pack.friend,
                218. - size / 2.,
                62. - size / 2. + bob - 9. * burst,
                size,
                size * 0.9,
                a,
            );
            for (xx, yy, phase) in [(183., 57., 0.), (41., 129., 2.), (209., 92., 1.)] {
                let d = 13. + (t * 4. + phase).sin() * 3. + burst * 7.;
                c.light(xx, yy, d, d, spec.spark, a * 0.9);
                c.draw(&self.star, xx - d / 2., yy - d / 2., d, d, a);
            }
            for i in 0..2 {
                let dx = i as f32 * 10.;
                c.draw(
                    &self.star,
                    55. + dx,
                    57. - dx * 0.93,
                    11.,
                    17. + 5. * burst,
                    a,
                )
            }
        }
    }
}
