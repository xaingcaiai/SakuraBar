use crate::pack::Timing;
#[derive(Default, Clone, Copy, Debug)]
pub struct Tween {
    pub value: f32,
    pub end: f32,
    from: f32,
    elapsed: f32,
    duration: f32,
    residual: f32,
}
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
impl Tween {
    fn aim(&mut self, on: bool, ms: f32, delay: f32) {
        let v = on as u8 as f32;
        if self.end == v {
            return;
        }
        self.residual = self.pulse();
        self.from = self.value;
        self.end = v;
        self.duration = ms;
        self.elapsed = if self.from == v { ms } else { -delay };
    }
    pub fn progress(&self) -> f32 {
        if self.duration == 0. {
            1.
        } else {
            (self.elapsed / self.duration).clamp(0., 1.)
        }
    }
    fn tick(&mut self, dt: f32, curve: &str, hero: bool) {
        self.elapsed = (self.elapsed + dt).min(self.duration);
        let p = self.progress();
        let f = if self.end == 1. {
            if curve == "linear" {
                p
            } else {
                1. - (1. - p).powi(3)
            }
        } else if curve == "linear" {
            p
        } else if hero {
            smooth((p - 0.22) / 0.72)
        } else {
            smooth(p)
        };
        self.value = self.from + (self.end - self.from) * f;
    }
    pub fn pulse(&self) -> f32 {
        let p = self.progress();
        let center = if self.end == 1. { 0.4 } else { 0.24 };
        let h = if p < center {
            p / center
        } else {
            1. - (p - center) / (1. - center)
        };
        (smooth(h) * (self.end - self.from).abs() + self.residual * (1. - smooth(p * 2.5))).min(1.)
    }
}
#[derive(Default, Clone)]
pub struct Scene {
    pub actual: usize,
    pub shown: usize,
    pub visible: bool,
    pub hero: Tween,
    pub petals: [Tween; 6],
    pub clock: f32,
}
impl Scene {
    pub fn target(&mut self, n: usize, visible: bool, t: &Timing) {
        self.actual = n;
        self.visible = visible;
        let count = if visible { n.min(6) } else { 0 };
        if self.shown == count {
            return;
        }
        for (i, f) in self.petals.iter_mut().enumerate() {
            let on = i < count;
            let delay = if on {
                i.saturating_sub(self.shown) as f32 * t.stagger
            } else {
                0.
            };
            f.aim(on, if on { t.light } else { t.dim }, delay);
        }
        self.hero.aim(
            count == 6,
            if count == 6 { t.rise } else { t.fall },
            5usize.saturating_sub(self.shown) as f32 * t.stagger,
        );
        self.shown = count;
    }
    pub fn tick(&mut self, dt: f32, t: &Timing) {
        self.clock = (self.clock + dt) % 120000.;
        for x in &mut self.petals {
            x.tick(
                dt,
                if x.end == 1. {
                    &t.easing
                } else {
                    &t.exit_easing
                },
                false,
            )
        }
        self.hero.tick(
            dt,
            if self.hero.end == 1. {
                &t.easing
            } else {
                &t.exit_easing
            },
            true,
        );
    }
    pub fn moving(&self) -> bool {
        self.petals
            .iter()
            .chain([&self.hero])
            .any(|x| x.progress() < 1.)
    }
}
