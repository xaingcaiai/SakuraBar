use super::vector::*;
use super::*;
use sakurabar::{
    animation::smooth,
    pack::{valid_id, Manifest},
    renderer::Texture,
};
const NAMES: [&str; 8] = [
    "切换角色",
    "调整大小",
    "透明度",
    "完整设置",
    "动画与特效",
    "锁定位置",
    "暂时隐藏",
    "退出程序",
];
const COLORS: [u32; 8] = [
    0xffffa7c6, 0xff8ce7dc, 0xff8ecfff, 0xffc2b1ff, 0xffffd279, 0xff96e1b5, 0xff95befc, 0xffff717f,
];
const SCALE: [isize; 8] = [50, 75, 100, 125, 150, 175, 200, 250];
const FX: [&str; 6] = ["完整", "轻量", "关闭", "待机", "点亮", "熄灭"];
const EMPTY: usize = 1000;
struct Skin {
    id: String,
    name: String,
    image: Texture,
}
fn skins(home: &std::path::Path) -> Vec<Skin> {
    let mut v = Vec::new();
    for id in ["original", "silver_detective"] {
        let root = format!("characters/{id}/");
        let meta: Manifest =
            serde_json::from_slice(sakurabar::asset(&(root.clone() + "manifest.json"))).unwrap();
        v.push(Skin {
            id: id.into(),
            name: meta.name,
            image: Texture::decode(sakurabar::asset(&(root + "preview.png"))).unwrap(),
        })
    }
    let dir = home.join("characters");
    if let Ok(d) = fs::read_dir(dir) {
        let mut paths: Vec<_> = d.flatten().map(|f| f.path()).collect();
        paths.sort();
        for path in paths {
            let Some(id) = path.file_name().and_then(|x| x.to_str()) else {
                continue;
            };
            if !valid_id(id) || matches!(id, "original" | "silver_detective") || path.is_symlink() {
                continue;
            }
            let load = || -> Option<Skin> {
                let read = |key: &str, max| {
                    let p = path.join(key);
                    let m = p.symlink_metadata().ok()?;
                    if !m.is_file() || m.len() > max {
                        return None;
                    }
                    fs::read(p).ok()
                };
                let meta: Manifest = serde_json::from_slice(&read("manifest.json", 16384)?).ok()?;
                if meta.id != id {
                    return None;
                }
                let image = Texture::decode(&read("preview.png", 4194304)?)?.thumbnail();
                Some(Skin {
                    id: id.into(),
                    name: meta.name,
                    image,
                })
            };
            if let Some(k) = load() {
                v.push(k)
            }
        }
    }
    v
}
pub struct Wheel {
    pub hwnd: HWND,
    board: Board,
    surf: surface::Surface,
    x: i32,
    y: i32,
    scale: f32,
    pub closing: bool,
    open: f32,
    sub: usize,
    spread: f32,
    hot: usize,
    heat: [f32; 17],
    last: Instant,
    dirty: bool,
    down: bool,
    skins: Vec<Skin>,
    page: usize,
    pub selection: Option<String>,
    count: usize,
    last_right: bool,
}
fn fit(x: i32, y: i32, screen: RECT, w: i32, h: i32) -> (i32, i32) {
    (
        (x - w / 2).clamp(screen.left, (screen.right - w).max(screen.left)),
        (y - h).clamp(screen.top, (screen.bottom - h).max(screen.top)),
    )
}
impl Wheel {
    pub unsafe fn new(
        home: &std::path::Path,
        display: &shell::Display,
        cx: i32,
        top: i32,
    ) -> Option<Self> {
        let r = display.rect;
        let scale = display
            .dpi
            .min((r.right - r.left) as f32 / 456.)
            .min((r.bottom - r.top) as f32 / 232.)
            .max(0.25);
        let board = Board::new(scale)?;
        let surf = surface::Surface::new(board.w, board.h);
        let (x, y) = fit(cx, top, r, board.w as i32, board.h as i32);
        let hwnd = surface::create(0);
        if hwnd.is_null() {
            return None;
        }
        SetWindowTextW(hwnd, w!("SakuraBar.Wheel"));
        Some(Self {
            hwnd,
            board,
            surf,
            x,
            y,
            scale,
            closing: false,
            open: 0.,
            sub: EMPTY,
            spread: 0.,
            hot: EMPTY,
            heat: [0.; 17],
            last: Instant::now(),
            dirty: true,
            down: false,
            skins: skins(home),
            page: 0,
            selection: None,
            count: 0,
            last_right: false,
        })
    }
    pub fn toggle(&mut self) {
        self.closing = !self.closing;
        self.dirty = true
    }
    pub fn refresh(&mut self) {
        self.dirty = true
    }
    pub fn done(&self) -> bool {
        self.closing && self.open <= 0.
    }
    pub fn anchored(&mut self, role_top: i32) {
        let y = role_top - self.board.h as i32;
        if self.y > y {
            self.y = y;
            self.dirty = true
        }
    }
    fn options(&self) -> usize {
        match self.sub {
            0 => self.skins.len().saturating_sub(self.page * 6).min(6),
            1 => 8,
            2 => 9,
            4 => 6,
            _ => 0,
        }
    }
    fn arc(&self) -> (f32, f32) {
        let n = self.options() as f32;
        let step = if self.sub == 0 {
            22.5
        } else if self.sub == 4 {
            18.5
        } else {
            16.8
        };
        let length = step * n;
        let at = (self.sub as f32 + 0.5) * 22.5;
        ((at - length / 2.).clamp(0., 180. - length), step)
    }
    fn pick(&self, xx: f32, yy: f32) -> usize {
        let x = CX - xx;
        let y = CY - yy;
        if y < 0. {
            return EMPTY;
        }
        let angle = y.atan2(x).to_degrees();
        let r = x.hypot(y);
        if (88.0..=166.).contains(&r) {
            return ((angle / 22.5) as usize).min(7);
        }
        if (167.0..=225.).contains(&r) && self.spread > 0.18 {
            let (start, step) = self.arc();
            let j = (angle - start) / step;
            if j >= 0. && j < self.options() as f32 {
                return 8 + j as usize;
            }
        }
        EMPTY
    }
    fn choose(&mut self, i: usize, cmd: &mut Vec<(usize, isize)>, c: &Config) {
        self.dirty = true;
        if i < 8 {
            if matches!(i, 0 | 1 | 2 | 4) {
                if self.sub == i {
                    self.sub = EMPTY;
                    self.spread = 0.;
                } else {
                    self.sub = i;
                    self.spread = 0.;
                    self.page = if i == 0 {
                        self.skins.iter().position(|t| t.id == c.skin).unwrap_or(0) / 6
                    } else {
                        0
                    };
                }
            } else {
                let id = match i {
                    3 => 1,
                    5 => 50,
                    6 => 54,
                    _ => 99,
                };
                cmd.push((id, 0));
                self.closing = true;
            }
        } else if i < 8 + self.options() {
            let j = i - 8;
            match self.sub {
                0 => {
                    let skin = &self.skins[self.page * 6 + j];
                    self.selection = Some(skin.id.clone());
                    cmd.push((90, 0));
                }
                1 => cmd.push((60, SCALE[j])),
                2 => cmd.push((61, 20 + 10 * j as isize)),
                4 => match j {
                    0..=2 => cmd.push((75, j as isize)),
                    3 => cmd.push((63, (!c.idle) as isize)),
                    4 => cmd.push((82, 0)),
                    _ => cmd.push((83, 0)),
                },
                _ => {}
            }
        } else {
            self.closing = true
        }
    }
    fn scroll(&mut self, i: usize, v: isize, c: &Config, cmd: &mut Vec<(usize, isize)>) {
        match if i < 8 { i } else { self.sub } {
            0 => {
                let n = self.skins.len().div_ceil(6);
                self.page = (self.page as isize - v).rem_euclid(n as isize) as usize;
                self.dirty = true
            }
            1 => cmd.push((60, (c.scale as isize + v * 5).clamp(50, 250))),
            2 => cmd.push((61, (c.opacity as isize + v * 5).clamp(20, 100))),
            _ => {}
        }
    }
    pub unsafe fn event(&mut self, msg: &MSG, c: &Config, cmd: &mut Vec<(usize, isize)>) {
        if self.closing {
            return;
        }
        let i = self.pick(
            (msg.lParam as i16) as f32 / self.scale,
            ((msg.lParam >> 16) as i16) as f32 / self.scale,
        );
        match msg.message {
            WM_MOUSEWHEEL => self.scroll(
                self.hot,
                ((msg.wParam >> 16) as i16).signum() as isize,
                c,
                cmd,
            ),
            // This window shares the overlay class. Dispatching only the press
            // would begin a pet drag with no matching release.
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {}
            WM_LBUTTONUP => self.choose(i, cmd, c),
            WM_RBUTTONUP | WM_CLOSE => self.closing = true,
            WM_KEYDOWN if msg.wParam == VK_ESCAPE as usize => self.closing = true,
            _ => {
                TranslateMessage(msg);
                DispatchMessageW(msg);
            }
        }
    }
    pub unsafe fn tick(
        &mut self,
        now: Instant,
        c: &Config,
        pack: &Pack,
        count: usize,
        hit: HWND,
        isolated: bool,
    ) {
        let dt = now
            .saturating_duration_since(self.last)
            .as_secs_f32()
            .min(0.05);
        self.last = now;
        let mut p: POINT = zeroed();
        GetCursorPos(&mut p);
        let xx = (p.x - self.x) as f32 / self.scale;
        let yy = (p.y - self.y) as f32 / self.scale;
        let i = self.pick(xx, yy);
        let left = GetAsyncKeyState(VK_LBUTTON as _) < 0;
        let right = GetAsyncKeyState(VK_RBUTTON as _) < 0;
        if !isolated
            && (GetAsyncKeyState(VK_ESCAPE as _) < 0
                || ((left && !self.down || right && !self.last_right)
                    && WindowFromPoint(p) != self.hwnd
                    && !(right && WindowFromPoint(p) == hit)))
        {
            self.closing = true
        }
        self.last_right = right;
        self.down = left;
        let prev = self.open;
        self.open = (prev
            + if self.closing {
                -dt / 0.152
            } else {
                dt / 0.222
            })
        .clamp(0., 1.);
        let old = self.spread;
        if self.sub < 8 {
            self.spread = (self.spread + dt / 0.15).min(1.)
        }
        if self.hot != i || prev != self.open || old != self.spread || self.count != count {
            self.dirty = true
        }
        self.hot = i;
        self.count = count;
        for k in 0..17 {
            let grow = k == i || (k == self.sub && i >= 8);
            let was = self.heat[k];
            self.heat[k] = (was + if grow { dt / 0.104 } else { -dt / 0.112 }).clamp(0., 1.);
            if self.heat[k] != was {
                self.dirty = true
            }
        }
        if self.dirty && !self.done() {
            self.paint(c, pack);
            self.surf.paint(
                self.hwnd,
                self.x,
                self.y,
                &self.board.pixels,
                (smooth(self.open * 1.5) * 255.) as u8,
            );
            surface::place(self.hwnd, self.x, self.y, true);
            self.dirty = false;
        }
    }
    unsafe fn paint(&self, c: &Config, pack: &Pack) {
        let g = &self.board;
        g.clear();
        let meta = &pack.meta;
        let [r, b1, b2] = meta.counter.accent;
        let accent = 0xff000000 | (r as u32) << 16 | (b1 as u32) << 8 | b2 as u32;
        let deep = mix(accent, 0xff38134e, 0.32);
        let highlight = mix(accent, 0xffffffff, 0.44);
        let sub = self.sub;
        let shown = if self.hot < 8 { self.hot } else { sub };
        for j in 0..8 {
            let a = j as f32 * 22.5;
            let mid = a + 11.25;
            let t = smooth(self.heat[j]);
            let appear = 1. - (1. - ((self.open - j as f32 * 0.022) / 0.84).clamp(0., 1.)).powi(3);
            if appear < 0.01 {
                continue;
            }
            let radius = 154. + 7. * t - 26. * (1. - appear);
            let color = if j == 7 { 0xffdf374e } else { deep };
            let fg = if j == 7 { 0xffff9aaf } else { highlight };
            let outer = mix(0xb0b5a7d9, 0xfffdf5ff, t);
            let inner = mix(0xea1c182a, color, t);
            g.wedge(
                a,
                a + 22.5,
                radius - 63. - t * 2.,
                radius,
                fade(inner, appear),
                fade(outer, appear),
                1. + t * 0.5,
            );
            g.arc(
                radius - 4.,
                a + 4.,
                a + 18.5,
                fade(fg, (0.27 + 0.73 * t) * appear),
                1.2,
            );
            g.icon(
                j,
                polar(mid, radius - 31.),
                22. + t * 2.,
                fade(mix(COLORS[j], 0xffffffff, t), appear),
                c.locked,
            );
            if j == 5 && c.locked {
                g.arc(radius - 53., a + 9., a + 13.5, 0xff82f1ba, 3.)
            }
        }
        g.hub(if shown == 7 { COLORS[7] } else { accent });
        let mut info = match shown {
            0 => meta.name.clone(),
            1 => format!("当前 {}%", c.scale),
            2 => format!("当前 {}%", c.opacity),
            3 => "打开主界面".into(),
            4 => if !c.effects {
                "已关闭"
            } else if c.light_fx {
                "轻量特效"
            } else {
                "完整特效"
            }
            .into(),
            5 => if c.locked { "已开启" } else { "已关闭" }.into(),
            6 => "托盘可恢复".into(),
            7 => "退出 SakuraBar".into(),
            _ => format!(
                "当前 {} {} · {}",
                self.count, meta.counter.unit, meta.counter.name
            ),
        };
        if sub == 0 && self.skins.len() > 6 {
            info = format!(
                "滚轮翻页  {}/{}",
                self.page + 1,
                self.skins.len().div_ceil(6)
            );
        }
        if self.hot >= 8 && self.hot < 8 + self.options() {
            let k = self.hot - 8;
            info = match sub {
                0 => self.skins[self.page * 6 + k].name.clone(),
                1 => format!("{}%", SCALE[k]),
                2 => format!("{}%", 20 + k * 10),
                4 => [
                    "完整特效",
                    "轻量特效",
                    "关闭特效",
                    if c.idle {
                        "待机 · 开"
                    } else {
                        "待机 · 关"
                    },
                    "预览激活",
                    "预览熄灭",
                ][k]
                    .into(),
                _ => info,
            }
        }
        if shown < 8 {
            g.icon(shown, (CX, CY - 60.), 19., COLORS[shown], c.locked)
        } else {
            g.thumb((CX, CY - 60.), &pack.lit, 21.)
        }
        let name = if shown < 8 { NAMES[shown] } else { &meta.name };
        g.text(
            (CX, CY - 37.),
            &name.chars().take(8).collect::<String>(),
            2,
            0xfffdf6ff,
        );
        g.text(
            (CX, CY - 16.),
            &info.chars().take(14).collect::<String>(),
            0,
            if shown == 7 { COLORS[7] } else { highlight },
        );
        if sub < 8 {
            let (start, step) = self.arc();
            for k in 0..self.options() {
                let a = start + step * k as f32;
                let t = smooth(self.heat[k + 8]);
                let appear = smooth(self.spread);
                let on = match sub {
                    0 => self.skins[self.page * 6 + k].id == c.skin,
                    1 => SCALE[k] == c.scale as isize,
                    2 => k * 10 + 20 == c.opacity as usize,
                    4 => match k {
                        0 => c.effects && !c.light_fx,
                        1 => c.effects && c.light_fx,
                        2 => !c.effects,
                        3 => c.idle,
                        _ => false,
                    },
                    _ => false,
                };
                let outer = 218. + 3. * t - (1. - appear) * 18.;
                g.wedge(
                    a,
                    a + step,
                    outer - 47.,
                    outer,
                    fade(
                        mix(if on { deep } else { 0xf1252035 }, accent, t * 0.83),
                        appear,
                    ),
                    fade(
                        if on {
                            0xffffffff
                        } else {
                            mix(0x998b80ad, highlight, t)
                        },
                        appear,
                    ),
                    1.,
                );
                let pt = polar(a + step / 2., outer - 23.5);
                if sub == 0 {
                    if appear > 0.08 {
                        g.thumb(pt, &self.skins[self.page * 6 + k].image, 56. * appear)
                    }
                } else {
                    let label = match sub {
                        1 => format!("{}%", SCALE[k]),
                        2 => format!("{}%", 20 + 10 * k),
                        _ => FX[k].to_owned(),
                    };
                    g.text(pt, &label, 1, fade(0xffffffff, appear))
                }
            }
        }
    }
}
impl Drop for Wheel {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}
#[test]
fn edges() {
    let r = RECT {
        left: -1920,
        top: -150,
        right: 0,
        bottom: 930,
    };
    for x in [-2200, -1720, -150, -1] {
        let (x, y) = fit(x, 610, r, 684, 348);
        assert!(x >= r.left && x + 684 <= r.right && y >= r.top && y + 348 <= 610)
    }
}
