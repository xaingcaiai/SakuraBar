//! GDI+ is loaded on the first right click. One PARGB surface per open menu.
use super::*;
use std::sync::OnceLock;
use windows_sys::Win32::Graphics::GdiPlus::*;
pub type Pt = (f32, f32);
pub const CX: f32 = 228.;
pub const CY: f32 = 228.;
pub fn polar(deg: f32, r: f32) -> Pt {
    let (sn, cs) = deg.to_radians().sin_cos();
    (CX - r * cs, CY - r * sn)
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let mut out = 0;
    for k in [0, 8, 16, 24] {
        out |=
            ((((a >> k) & 255) as f32 * (1. - t) + ((b >> k) & 255) as f32 * t).round() as u32) << k
    }
    out
}
pub fn fade(c: u32, a: f32) -> u32 {
    c & 0xffffff | ((((c >> 24) as f32 * a) as u32) << 24)
}
pub struct Board {
    pub pixels: Vec<[u8; 4]>,
    pub w: usize,
    pub h: usize,
    img: *mut GpBitmap,
    g: *mut GpGraphics,
    family: *mut GpFontFamily,
    fmt: *mut GpStringFormat,
    fonts: [*mut GpFont; 3],
}
static GDI: OnceLock<usize> = OnceLock::new();
pub fn init() -> bool {
    *GDI.get_or_init(|| unsafe {
        let mut t = 0;
        let mut i: GdiplusStartupInput = zeroed();
        i.GdiplusVersion = 1;
        i.SuppressExternalCodecs = 1;
        if GdiplusStartup(&mut t, &i, null_mut()) == 0 {
            t
        } else {
            0
        }
    }) != 0
}
pub unsafe fn shutdown() {
    if let Some(&t) = GDI.get() {
        if t != 0 {
            GdiplusShutdown(t)
        }
    }
}
const PARGB: i32 = 0xE200B;
impl Board {
    pub unsafe fn new(scale: f32) -> Option<Self> {
        if !init() {
            return None;
        }
        let w = (456. * scale).ceil() as usize;
        let h = (232. * scale).ceil() as usize;
        let mut pixels = vec![[0; 4]; w * h];
        let mut img = null_mut();
        let mut g = null_mut();
        if GdipCreateBitmapFromScan0(
            w as _,
            h as _,
            (w * 4) as _,
            PARGB,
            pixels.as_mut_ptr().cast(),
            &mut img,
        ) != 0
        {
            return None;
        }
        if GdipGetImageGraphicsContext(img.cast(), &mut g) != 0 {
            GdipDisposeImage(img.cast());
            return None;
        }
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
        GdipSetTextRenderingHint(g, TextRenderingHintAntiAliasGridFit);
        GdipScaleWorldTransform(g, scale, scale, 0);
        let mut family = null_mut();
        let mut fmt = null_mut();
        let mut fonts = [null_mut(); 3];
        if GdipCreateFontFamilyFromName(w!("Microsoft YaHei UI"), null_mut(), &mut family) != 0 {
            GdipGetGenericFontFamilySansSerif(&mut family);
        }
        GdipCreateStringFormat(0x1000, 0, &mut fmt);
        GdipSetStringFormatAlign(fmt, 1);
        GdipSetStringFormatLineAlign(fmt, 1);
        for (i, f) in fonts.iter_mut().enumerate() {
            GdipCreateFont(
                family,
                [11., 12.5, 14.][i],
                if i == 2 { 1 } else { 0 },
                UnitPixel,
                f,
            );
        }
        Some(Self {
            w,
            h,
            pixels,
            img,
            g,
            family,
            fmt,
            fonts,
        })
    }
    pub unsafe fn clear(&self) {
        GdipGraphicsClear(self.g, 0);
    }
    pub unsafe fn text(&self, (x, y): Pt, txt: &str, font: usize, color: u32) {
        let s = menu::wide(txt);
        let mut b = null_mut();
        GdipCreateSolidFill(color, &mut b);
        GdipDrawString(
            self.g,
            s.as_ptr(),
            -1,
            self.fonts[font],
            &RectF {
                X: x - 90.,
                Y: y - 14.,
                Width: 180.,
                Height: 28.,
            },
            self.fmt,
            b.cast(),
        );
        GdipDeleteBrush(b.cast());
    }
    pub unsafe fn thumb(&self, (x, y): Pt, tex: &sakurabar::renderer::Texture, w: f32) {
        let [tw, th] = tex.dims();
        let mut img = null_mut();
        if GdipCreateBitmapFromScan0(
            tw as _,
            th as _,
            tw as i32 * 4,
            PARGB,
            tex.pixels().as_ptr().cast(),
            &mut img,
        ) == 0
        {
            let h = w * th as f32 / tw as f32;
            GdipDrawImageRect(self.g, img.cast(), x - w / 2., y - h / 2., w, h);
            GdipDisposeImage(img.cast());
        }
    }
    unsafe fn pen(&self, col: u32, width: f32) -> *mut GpPen {
        let mut p = null_mut();
        GdipCreatePen1(col, width, UnitPixel, &mut p);
        GdipSetPenLineCap197819(p, LineCapRound, LineCapRound, 0);
        GdipSetPenLineJoin(p, LineJoinRound);
        p
    }
    pub unsafe fn arc(&self, r: f32, start: f32, end: f32, col: u32, width: f32) {
        let p = self.pen(col, width);
        GdipDrawArc(
            self.g,
            p,
            CX - r,
            CY - r,
            r * 2.,
            r * 2.,
            start + 180.,
            end - start,
        );
        GdipDeletePen(p);
    }
    pub unsafe fn wedge(
        &self,
        start: f32,
        end: f32,
        inner: f32,
        outer: f32,
        fill: u32,
        stroke: u32,
        thick: f32,
    ) {
        // Angular inset is based on physical gap at both radii.
        let mut path = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        let mut b = null_mut();
        GdipCreateSolidFill(fill, &mut b);
        let arc = |r: f32, a: f32, z: f32| {
            GdipAddPathArc(path, CX - r, CY - r, 2. * r, 2. * r, a + 180., z - a);
        };
        let bend = |a: Pt, c: Pt, b: Pt| {
            GdipAddPathBezier(path, a.0, a.1, c.0, c.1, c.0, c.1, b.0, b.1);
        };
        let d = |r: f32| 2. * 57.296 / r;
        let k = |r: f32| 5. * 57.296 / r;
        let (a, z) = (start + d(outer), end - d(outer));
        let (i, j) = (start + d(inner), end - d(inner));
        arc(outer, a + k(outer), z - k(outer));
        bend(
            polar(z - k(outer), outer),
            polar(z, outer),
            polar(z, outer - 5.),
        );
        bend(
            polar(j, inner + 5.),
            polar(j, inner),
            polar(j - k(inner), inner),
        );
        arc(inner, j - k(inner), i + k(inner));
        bend(
            polar(i + k(inner), inner),
            polar(i, inner),
            polar(i, inner + 5.),
        );
        bend(
            polar(a, outer - 5.),
            polar(a, outer),
            polar(a + k(outer), outer),
        );
        GdipClosePathFigure(path);
        GdipFillPath(self.g, b.cast(), path);
        let pen = self.pen(stroke, thick);
        GdipDrawPath(self.g, pen, path);
        GdipDeletePen(pen);
        GdipDeleteBrush(b.cast());
        GdipDeletePath(path);
    }
    pub unsafe fn hub(&self, accent: u32) {
        let mut path = null_mut();
        GdipCreatePath(0, &mut path);
        GdipAddPathArc(path, CX - 85., CY - 85., 170., 170., 183., 174.);
        GdipClosePathFigure(path);
        let mut b = null_mut();
        GdipCreateSolidFill(0xed211d32, &mut b);
        GdipFillPath(self.g, b.cast(), path);
        GdipDeleteBrush(b.cast());
        GdipDeletePath(path);
        self.arc(85., 3., 177., fade(accent, 0.65), 1.);
        self.arc(81., 60., 120., accent, 1.5);
    }
    pub unsafe fn icon(&self, idx: usize, (cx, cy): Pt, sz: f32, color: u32, locked: bool) {
        let s = sz / 24.;
        let p = self.pen(color, 1.9 * s);
        let x = cx - s * 12.;
        let y = cy - s * 12.;
        let l = |a: &[(i32, i32)]| {
            for v in a.windows(2) {
                GdipDrawLine(
                    self.g,
                    p,
                    x + s * v[0].0 as f32,
                    y + s * v[0].1 as f32,
                    x + s * v[1].0 as f32,
                    y + s * v[1].1 as f32,
                );
            }
        };
        let circ = |a: f32, b: f32, r: f32| {
            GdipDrawEllipse(
                self.g,
                p,
                x + s * (a - r),
                y + s * (b - r),
                s * r * 2.,
                s * r * 2.,
            );
        };
        let arc = |a: f32, b: f32, r: f32, d: f32, sw: f32| {
            GdipDrawArc(
                self.g,
                p,
                x + s * (a - r),
                y + s * (b - r),
                s * r * 2.,
                s * r * 2.,
                d,
                sw,
            );
        };
        match idx {
            0 => {
                l(&[
                    (2, 10),
                    (4, 3),
                    (9, 7),
                    (15, 7),
                    (20, 3),
                    (22, 10),
                    (21, 16),
                    (17, 20),
                    (7, 20),
                    (3, 16),
                    (2, 10),
                ]);
                l(&[(8, 12), (8, 14)]);
                l(&[(16, 12), (16, 14)]);
                l(&[(11, 16), (13, 16)]);
            }
            1 => {
                l(&[(13, 4), (20, 4), (20, 11)]);
                l(&[(20, 4), (4, 20)]);
                l(&[(4, 13), (4, 20), (11, 20)]);
            }
            2 => {
                l(&[(5, 13), (12, 2), (19, 13)]);
                arc(12., 14., 7., -9., 198.);
                arc(12., 14., 3.6, 90., 82.);
            }
            3 => {
                circ(12., 12., 3.);
                circ(12., 12., 8.);
                for n in 0..8 {
                    let (a, b) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    GdipDrawLine(
                        self.g,
                        p,
                        cx + s * a * 8.,
                        cy + s * b * 8.,
                        cx + s * a * 10.7,
                        cy + s * b * 10.7,
                    );
                }
            }
            4 => {
                l(&[
                    (9, 3),
                    (11, 10),
                    (18, 12),
                    (11, 14),
                    (9, 21),
                    (7, 14),
                    (1, 12),
                    (7, 10),
                    (9, 3),
                ]);
                l(&[(18, 2), (18, 8)]);
                l(&[(15, 5), (21, 5)]);
                l(&[(18, 17), (18, 21)]);
                l(&[(16, 19), (20, 19)]);
            }
            5 => {
                l(&[
                    (5, 10),
                    (19, 10),
                    (20, 11),
                    (20, 20),
                    (19, 21),
                    (5, 21),
                    (4, 20),
                    (4, 11),
                    (5, 10),
                ]);
                arc(12., 7., 5., 180., 180.);
                l(&[(7, 7), (7, 10)]);
                if locked {
                    l(&[(17, 7), (17, 10)])
                }
                l(&[(12, 14), (12, 17)]);
            }
            6 => {
                l(&[(2, 12), (6, 7), (11, 5), (16, 6)]);
                l(&[(21, 11), (22, 12), (17, 17), (13, 19), (8, 18)]);
                arc(12., 12., 3., -25., 135.);
                l(&[(3, 3), (21, 21)]);
            }
            _ => {
                arc(12., 13., 9., -55., 290.);
                l(&[(12, 2), (12, 12)]);
            }
        }
        GdipDeletePen(p);
    }
}
impl Drop for Board {
    fn drop(&mut self) {
        unsafe {
            for f in self.fonts {
                GdipDeleteFont(f);
            }
            GdipDeleteFontFamily(self.family);
            GdipDeleteStringFormat(self.fmt);
            GdipDeleteGraphics(self.g);
            GdipDisposeImage(self.img.cast());
        }
    }
}
