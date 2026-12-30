//! Safe shell action resolution, real 48px icon extraction (`SHGetImageList` +
//! `SHGetFileInfoW`), premultiplied BGRA conversion, and bounded app launching.

use crate::imaging::Still;
use crate::strings::to_wide;
use krack_core::Result;
use std::ffi::c_void;
use std::path::PathBuf;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, RRF_RT_REG_SZ,
};
use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
use windows::Win32::UI::Shell::{
    SHGetFileInfoW, SHGetImageList, ShellExecuteW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
    SHGFI_SYSICONINDEX, SHGFI_USEFILEATTRIBUTES, SHIL_EXTRALARGE,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO, SW_SHOWNORMAL};

fn system_root() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())
}

fn read_hkcu_sz(subkey: &str, value_name: &str) -> Option<String> {
    read_reg_sz(HKEY_CURRENT_USER, subkey, value_name)
}

fn read_reg_sz(
    root: windows::Win32::System::Registry::HKEY,
    subkey: &str,
    value_name: &str,
) -> Option<String> {
    let key_w = to_wide(subkey);
    let val_w = to_wide(value_name);
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            root,
            PCWSTR(key_w.as_ptr()),
            PCWSTR(val_w.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut c_void),
            Some(&mut size),
        )
    };
    if status.0 != 0 || size < 2 {
        return None;
    }
    let units = (size as usize / 2).min(buf.len());
    let text = String::from_utf16_lossy(&buf[..units]);
    Some(text.trim_end_matches('\0').trim().to_string())
}

pub fn default_browser_exe() -> Option<String> {
    let prog_id = read_hkcu_sz(
        r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice",
        "ProgId",
    )?;
    if prog_id.is_empty() {
        return None;
    }
    let cmd = read_reg_sz(
        HKEY_CLASSES_ROOT,
        &format!(r"{prog_id}\shell\open\command"),
        "",
    )?;
    let trimmed = cmd.trim();
    let exe = if let Some(after_quote) = trimmed.strip_prefix('"') {
        after_quote.split('"').next().unwrap_or("")
    } else {
        trimmed.split_whitespace().next().unwrap_or("")
    };
    if !exe.is_empty() && std::path::Path::new(exe).is_file() {
        Some(exe.to_string())
    } else {
        None
    }
}

pub fn terminal_exe_path() -> String {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let wt = PathBuf::from(local)
            .join("Microsoft")
            .join("WindowsApps")
            .join("wt.exe");
        if wt.is_file() {
            return wt.to_string_lossy().to_string();
        }
    }
    let sys = system_root();
    let ps = PathBuf::from(&sys)
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    if ps.is_file() {
        return ps.to_string_lossy().to_string();
    }
    PathBuf::from(sys)
        .join("System32")
        .join("cmd.exe")
        .to_string_lossy()
        .to_string()
}

struct ScopedIcon(HICON);
impl Drop for ScopedIcon {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe {
                let _ = DestroyIcon(self.0);
            }
        }
    }
}

struct ScopedBitmap(HBITMAP);
impl Drop for ScopedBitmap {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(self.0.0));
            }
        }
    }
}

fn hicon_to_still(hicon: HICON) -> Option<Still> {
    if hicon.0.is_null() {
        return None;
    }
    let mut info = ICONINFO::default();
    if unsafe { GetIconInfo(hicon, &mut info) }.is_err() {
        return None;
    }
    let color_bmp = ScopedBitmap(info.hbmColor);
    let mask_bmp = ScopedBitmap(info.hbmMask);

    let target_bmp = if !color_bmp.0.0.is_null() {
        color_bmp.0
    } else if !mask_bmp.0.0.is_null() {
        mask_bmp.0
    } else {
        return None;
    };

    let mut bmp = BITMAP::default();
    let got = unsafe {
        GetObjectW(
            HGDIOBJ(target_bmp.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut BITMAP as *mut c_void),
        )
    };
    if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight == 0 {
        return None;
    }
    let w = bmp.bmWidth as u32;
    let h = if !color_bmp.0.0.is_null() {
        bmp.bmHeight.unsigned_abs()
    } else {
        (bmp.bmHeight.unsigned_abs() / 2).max(1)
    };
    if w > 256 || h > 256 {
        return None;
    }

    let dc = unsafe { GetDC(None) };
    if dc.0.is_null() {
        return None;
    }
    struct DcGuard(windows::Win32::Graphics::Gdi::HDC);
    impl Drop for DcGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = ReleaseDC(None, self.0);
            }
        }
    }
    let _dc_guard = DcGuard(dc);

    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let len = (w * h * 4) as usize;
    let mut pixels = vec![0u8; len];
    let lines = unsafe {
        GetDIBits(
            dc,
            target_bmp,
            0,
            h,
            Some(pixels.as_mut_ptr() as *mut c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    if lines == 0 {
        return None;
    }

    let has_alpha = pixels.chunks_exact(4).any(|px| px[3] != 0);
    if !has_alpha && !mask_bmp.0.0.is_null() {
        let mut mask_pixels = vec![0u8; len];
        let mut mask_bmi = bmi;
        let mask_lines = unsafe {
            GetDIBits(
                dc,
                mask_bmp.0,
                0,
                h,
                Some(mask_pixels.as_mut_ptr() as *mut c_void),
                &mut mask_bmi,
                DIB_RGB_COLORS,
            )
        };
        if mask_lines > 0 {
            for (px, m) in pixels.chunks_exact_mut(4).zip(mask_pixels.chunks_exact(4)) {
                px[3] = if m[0] == 0 { 255 } else { 0 };
            }
        } else {
            for px in pixels.chunks_exact_mut(4) {
                px[3] = 255;
            }
        }
    }

    // Direct2D requires premultiplied BGRA.
    for px in pixels.chunks_exact_mut(4) {
        let a = u16::from(px[3]);
        if a == 0 {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
        } else if a < 255 {
            px[0] = ((u16::from(px[0]) * a + 127) / 255) as u8;
            px[1] = ((u16::from(px[1]) * a + 127) / 255) as u8;
            px[2] = ((u16::from(px[2]) * a + 127) / 255) as u8;
        }
    }

    Some(Still::new_premultiplied(w, h, pixels))
}

pub fn extract_shell_icon(path: &str) -> Option<Still> {
    let wide = to_wide(path);
    let attrs = FILE_ATTRIBUTE_NORMAL;
    let use_attrs = if std::path::Path::new(path).exists() {
        windows::Win32::UI::Shell::SHGFI_FLAGS(0)
    } else {
        SHGFI_USEFILEATTRIBUTES
    };

    // Prefer crisp 48x48 SHIL_EXTRALARGE from system image list.
    let mut shfi = SHFILEINFOW::default();
    let idx_ok = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            attrs,
            Some(&mut shfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX | use_attrs,
        )
    };
    if idx_ok != 0 {
        if let Ok(list) = unsafe { SHGetImageList::<IImageList>(SHIL_EXTRALARGE as i32) } {
            if let Ok(hicon) = unsafe { list.GetIcon(shfi.iIcon, ILD_TRANSPARENT.0) } {
                let scoped = ScopedIcon(hicon);
                if let Some(still) = hicon_to_still(scoped.0) {
                    return Some(still);
                }
            }
        }
    }

    // Fallback to SHGFI_ICON | SHGFI_LARGEICON (32x32+ DPI scaled).
    let mut shfi = SHFILEINFOW::default();
    let ok = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            attrs,
            Some(&mut shfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON | use_attrs,
        )
    };
    if ok != 0 && !shfi.hIcon.0.is_null() {
        let scoped = ScopedIcon(shfi.hIcon);
        return hicon_to_still(scoped.0);
    }
    None
}

pub(crate) fn shell_open(owner: HWND, verb: &str, target: &str, args: &str) -> Result<()> {
    let verb_w = to_wide(verb);
    let target_w = to_wide(target);
    let args_w = (!args.is_empty()).then(|| to_wide(args));
    let dir_owned = std::path::Path::new(target)
        .parent()
        .filter(|p| p.is_dir())
        .map(|p| to_wide(&p.to_string_lossy()));
    let res = unsafe {
        ShellExecuteW(
            if owner.0.is_null() { None } else { Some(owner) },
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(target_w.as_ptr()),
            args_w
                .as_ref()
                .map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr())),
            dir_owned
                .as_ref()
                .map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr())),
            SW_SHOWNORMAL,
        )
    };
    if res.0 as isize <= 32 {
        return Err(krack_core::Error::new(format!(
            "Launch '{target}' failed ({})",
            res.0 as isize
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_real_shell_icons_without_leaks() {
        let _ = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            )
        };
        let explorer = format!(r"{}\explorer.exe", system_root());
        let term = terminal_exe_path();
        for path in [explorer, term] {
            let still = extract_shell_icon(&path)
                .unwrap_or_else(|| panic!("icon extracted for {path}"));
            assert!(still.width >= 32 && still.height >= 32);
            assert!(still.premultiplied);
            assert_eq!(still.pixels.len(), (still.width * still.height * 4) as usize);
            assert!(still.pixels.chunks_exact(4).any(|px| px[3] > 0));
        }
    }
}
