use super::*;
pub struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    w: i32,
    h: i32,
}
impl Surface {
    pub unsafe fn new(w: usize, h: usize) -> Self {
        let dc = CreateCompatibleDC(null_mut());
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w as i32;
        bi.bmiHeader.biHeight = -(h as i32);
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let old = SelectObject(dc, bmp);
        Self {
            dc,
            bmp,
            old,
            bits: bits.cast(),
            w: w as i32,
            h: h as i32,
        }
    }
    pub unsafe fn paint(&self, hwnd: HWND, x: i32, y: i32, pixels: &[[u8; 4]], alpha: u8) -> bool {
        if self.bits.is_null() || pixels.len() != (self.w * self.h) as usize {
            return false;
        }
        std::ptr::copy_nonoverlapping(pixels.as_ptr().cast(), self.bits, pixels.len() * 4);
        let size = SIZE {
            cx: self.w,
            cy: self.h,
        };
        let dst = POINT { x, y };
        let src = POINT { x: 0, y: 0 };
        let b = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as _,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as _,
        };
        UpdateLayeredWindow(
            hwnd,
            null_mut(),
            &dst,
            &size,
            self.dc,
            &src,
            0,
            &b,
            ULW_ALPHA,
        ) != 0
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
pub unsafe fn create(extra: u32) -> HWND {
    CreateWindowExW(
        WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | extra,
        w!("SakuraBar.Overlay"),
        w!("SakuraBar"),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    )
}
pub unsafe fn place(h: HWND, x: i32, y: i32, show: bool) {
    if show {
        SetWindowPos(
            h,
            HWND_TOPMOST,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    } else {
        ShowWindow(h, SW_HIDE);
    }
}
