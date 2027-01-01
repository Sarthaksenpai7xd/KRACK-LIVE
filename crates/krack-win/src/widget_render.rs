//! Software Direct2D (`D2D1_RENDER_TARGET_TYPE_SOFTWARE`) + DirectWrite renderers for the
//! curated Desktop Widgets, producing premultiplied BGRA DIB surfaces with zero GPU/VRAM bloat.

use crate::session::windows_build;
use crate::strings::to_wide;
use crate::telemetry::NetAdapterInfo;
use crate::widget_providers::{
    DriveUsage, HardwareSpecs, MediaSessionInfo, SparklineHistory, WeatherData,
};
use crate::widget_providers_v4::ProcessEntry;
use krack_core::telemetry::{format_gb, format_rate_bytes, TelemetrySample};
use krack_core::widgets::{
    days_until_date, dot_glyph_5x7, month_calendar_grid, parse_countdown_param,
    parse_is_12h_param, parse_world_cities, word_clock_state, year_month_day_progress,
    WeatherGlyphKind, WidgetInstance, WORD_CLOCK_ROWS,
};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::OnceLock;
use windows::core::{BOOL, Interface, PCWSTR};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1DCRenderTarget, ID2D1Factory, ID2D1GradientStopCollection, ID2D1SolidColorBrush,
    ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_CAP_STYLE_ROUND,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_GAMMA_2_2,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, IDWriteFactory5, IDWriteFontCollection, IDWriteInMemoryFontFileLoader,
    IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_ITALIC,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_BOLD,
    DWRITE_FONT_WEIGHT_LIGHT, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_FAR, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows_numerics::Vector2;

pub struct WidgetDib {
    pub dc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
    pub width: i32,
    pub height: i32,
}

impl WidgetDib {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        if width <= 0 || height <= 0 {
            return None;
        }
        let dc = unsafe { CreateCompatibleDC(None) };
        if dc.0.is_null() {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let Ok(bitmap) =
            (unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) })
        else {
            unsafe {
                let _ = DeleteDC(dc);
            }
            return None;
        };
        if bits.is_null() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(bitmap.0));
                let _ = DeleteDC(dc);
            }
            return None;
        }
        let old_obj = unsafe { SelectObject(dc, HGDIOBJ(bitmap.0)) };
        Some(Self {
            dc,
            bitmap,
            old_obj,
            bits: bits as *mut u8,
            width,
            height,
        })
    }

    pub fn bounds_rect(&self) -> RECT {
        RECT {
            left: 0,
            top: 0,
            right: self.width,
            bottom: self.height,
        }
    }

    pub fn copy_bgra(&self) -> Vec<u8> {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe { std::slice::from_raw_parts(self.bits, len) }.to_vec()
    }

    pub fn bytes_mut(&mut self) -> &mut [u8] {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }

    pub fn clear_transparent(&mut self) {
        self.bytes_mut().fill(0);
    }
}

impl Drop for WidgetDib {
    fn drop(&mut self) {
        unsafe {
            if !self.dc.0.is_null() {
                if !self.old_obj.0.is_null() {
                    let _ = SelectObject(self.dc, self.old_obj);
                }
                if !self.bitmap.0.is_null() {
                    let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
                }
                let _ = DeleteDC(self.dc);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WidgetAction {
    SparklineCycle,
    PingRefresh,
    ProcToggleSort,
    GithubRefresh,
    MediaPrev,
    MediaPlayPause,
    MediaNext,
    ScaleSave,
    ScaleLock,
    ScaleCancel,
}

#[derive(Clone, Debug)]
pub struct HitZone {
    pub rect: D2D_RECT_F,
    pub action: WidgetAction,
}

impl HitZone {
    fn new(x: f32, y: f32, w: f32, h: f32, action: WidgetAction) -> Self {
        Self {
            rect: D2D_RECT_F {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            },
            action,
        }
    }
}

pub struct WidgetRenderData<'a> {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub dow: u32,
    pub hour24: u32,
    pub minute: u32,
    pub second: u32,
    pub utc_hour: u32,
    pub utc_minute: u32,
    pub sample: &'a TelemetrySample,
    pub sparkline: &'a SparklineHistory,
    pub hw_specs: &'a HardwareSpecs,
    pub uptime_secs: u64,
    pub net_info: &'a NetAdapterInfo,
    pub ping_ms: Option<u32>,
    pub drives: &'a [DriveUsage],
    pub media: Option<&'a MediaSessionInfo>,
    pub weather: Option<&'a WeatherData>,
    pub light_theme: bool,
    pub wallpaper_is_light: bool,
    pub is_hovered: bool,
    pub is_dragging: bool,
    pub effective_locked: bool,
    pub hover_pt: Option<(f32, f32)>,
    pub processes: &'a [ProcessEntry],
    pub github_cells: &'a [u8],
    pub cpu_cores: &'a [f32],
    pub scale_hud_pct: Option<u16>,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum FontFamilyKind {
    Ui,
    Mono,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum AlignKind {
    Left,
    Center,
    Right,
}

type NamedFontKey = (String, i32, u16, bool, u8, u8, bool);

static ANURATI_OTF: &[u8] = include_bytes!("../assets/Anurati.otf");

pub struct PremulWidgetCanvas {
    factory: Option<ID2D1Factory>,
    pub(crate) dwrite: Option<IDWriteFactory>,
    target: Option<ID2D1DCRenderTarget>,
    brush: Option<ID2D1SolidColorBrush>,
    round_stroke: Option<ID2D1StrokeStyle>,
    fonts: HashMap<(FontFamilyKind, i32, u8, AlignKind), IDWriteTextFormat>,
    named_fonts: HashMap<NamedFontKey, IDWriteTextFormat>,
    stops: HashMap<[(u32, u16); 3], ID2D1GradientStopCollection>,
    anurati_fonts: Option<IDWriteFontCollection>,
    anurati_loader: Option<(IDWriteFactory5, IDWriteInMemoryFontFileLoader)>,
    target_gen: u64,
    win11: bool,
}

impl Default for PremulWidgetCanvas {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PremulWidgetCanvas {
    fn drop(&mut self) {
        self.release_surface_caches();
    }
}

impl PremulWidgetCanvas {
    pub fn new() -> Self {
        Self {
            factory: None,
            dwrite: None,
            target: None,
            brush: None,
            round_stroke: None,
            fonts: HashMap::new(),
            named_fonts: HashMap::new(),
            stops: HashMap::new(),
            anurati_fonts: None,
            anurati_loader: None,
            target_gen: 0,
            win11: windows_build() >= 22000,
        }
    }

    pub fn release_surface_caches(&mut self) {
        self.stops.clear();
        self.named_fonts.clear();
        self.anurati_fonts = None;
        if let Some((f5, loader)) = self.anurati_loader.take() {
            let _ = unsafe { f5.UnregisterFontFileLoader(&loader) };
        }
        self.brush = None;
        self.target = None;
        self.round_stroke = None;
        self.target_gen = 0;
    }

    fn ensure_anurati_fonts(&mut self) -> Option<IDWriteFontCollection> {
        if let Some(coll) = &self.anurati_fonts {
            return Some(coll.clone());
        }
        let dw = self.dwrite.as_ref()?;
        let f5: IDWriteFactory5 = dw.cast().ok()?;
        let loader = unsafe { f5.CreateInMemoryFontFileLoader() }.ok()?;
        unsafe { f5.RegisterFontFileLoader(&loader) }.ok()?;
        let built = (|| -> Option<IDWriteFontCollection> {
            let file = unsafe {
                loader.CreateInMemoryFontFileReference(
                    dw,
                    ANURATI_OTF.as_ptr().cast(),
                    ANURATI_OTF.len() as u32,
                    None,
                )
            }
            .ok()?;
            let builder = unsafe { f5.CreateFontSetBuilder() }.ok()?;
            unsafe { builder.AddFontFile(&file) }.ok()?;
            let set = unsafe { builder.CreateFontSet() }.ok()?;
            let coll1 = unsafe { f5.CreateFontCollectionFromFontSet(&set) }.ok()?;
            coll1.cast::<IDWriteFontCollection>().ok()
        })();
        if let Some(coll) = built {
            self.anurati_fonts = Some(coll.clone());
            self.anurati_loader = Some((f5, loader));
            Some(coll)
        } else {
            let _ = unsafe { f5.UnregisterFontFileLoader(&loader) };
            None
        }
    }

    fn ensure_resources(&mut self) -> bool {
        let Some((factory, dwrite, target, brush, gen)) = crate::d2d_shared::acquire() else {
            return false;
        };
        if self.target_gen != gen {
            self.stops.clear();
            self.named_fonts.clear();
            self.round_stroke = None;
            self.target_gen = gen;
        }
        self.factory = Some(factory);
        self.dwrite = Some(dwrite);
        if self.round_stroke.is_none() {
            if let Some(f) = &self.factory {
                let props = D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    ..Default::default()
                };
                self.round_stroke = unsafe { f.CreateStrokeStyle(&props, None) }.ok();
            }
        }
        self.target = Some(target);
        self.brush = Some(brush);
        true
    }

    pub fn begin(&mut self, dib: &WidgetDib, transform_scale: f32) -> bool {
        if !self.ensure_resources() {
            return false;
        }
        let Some(t) = &self.target else {
            return false;
        };
        let bounds = dib.bounds_rect();
        if !crate::d2d_shared::prepare_dc_target(t, dib.dc, &bounds, transform_scale) {
            self.release_surface_caches();
            return false;
        }
        unsafe {
            t.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            t.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            t.BeginDraw();
            t.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
        }
        true
    }

    pub fn end(&mut self) {
        if let Some(t) = &self.target {
            if unsafe { t.EndDraw(None, None) }.is_err() {
                self.release_surface_caches();
                crate::d2d_shared::invalidate_target();
            }
        }
    }

    #[inline]
    fn rgba(rgb: u32, alpha: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
            g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
            b: (rgb & 0xFF) as f32 / 255.0,
            a: alpha.clamp(0.0, 1.0),
        }
    }

    fn cached_stops(
        &mut self,
        s0: (u32, f32),
        s1: (u32, f32),
        s2: Option<(u32, f32)>,
    ) -> Option<ID2D1GradientStopCollection> {
        let q = |a: f32| (a.clamp(0.0, 1.0) * 1000.0).round() as u16;
        let key = [
            (s0.0, q(s0.1)),
            (s1.0, q(s1.1)),
            s2.map_or((u32::MAX, 0), |v| (v.0, q(v.1))),
        ];
        if let Some(existing) = self.stops.get(&key) {
            return Some(existing.clone());
        }
        let target = self.target.as_ref()?;
        let collection = if let Some(s2) = s2 {
            let arr = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: Self::rgba(s0.0, s0.1),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.45,
                    color: Self::rgba(s1.0, s1.1),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: Self::rgba(s2.0, s2.1),
                },
            ];
            unsafe {
                target.CreateGradientStopCollection(&arr, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            }
            .ok()?
        } else {
            let arr = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: Self::rgba(s0.0, s0.1),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: Self::rgba(s1.0, s1.1),
                },
            ];
            unsafe {
                target.CreateGradientStopCollection(&arr, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            }
            .ok()?
        };
        if self.stops.len() >= 96 {
            self.stops.clear();
        }
        self.stops.insert(key, collection.clone());
        Some(collection)
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_rr_linear(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rad: f32,
        p0: Vector2,
        p1: Vector2,
        s0: (u32, f32),
        s1: (u32, f32),
    ) {
        let Some(collection) = self.cached_stops(s0, s1, None) else {
            self.fill_rr(x, y, w, h, rad, s0.0, s0.1);
            return;
        };
        let Some(t) = &self.target else {
            return;
        };
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: p0,
            endPoint: p1,
        };
        let Ok(brush) = (unsafe { t.CreateLinearGradientBrush(&props, None, &collection) }) else {
            self.fill_rr(x, y, w, h, rad, s0.0, s0.1);
            return;
        };
        let rounded = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            },
            radiusX: rad,
            radiusY: rad,
        };
        unsafe { t.FillRoundedRectangle(&rounded, &brush) };
    }

    #[allow(clippy::too_many_arguments)]
    fn stroke_rr_sunlit(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rad: f32,
        stroke_w: f32,
        top_left: (u32, f32),
        mid: (u32, f32),
        bottom_right: (u32, f32),
    ) {
        let Some(collection) = self.cached_stops(top_left, mid, Some(bottom_right)) else {
            self.stroke_rr(x, y, w, h, rad, mid.0, mid.1, stroke_w);
            return;
        };
        let Some(t) = &self.target else {
            return;
        };
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: Vector2 { X: x, Y: y },
            endPoint: Vector2 { X: x + w, Y: y + h },
        };
        let Ok(brush) = (unsafe { t.CreateLinearGradientBrush(&props, None, &collection) }) else {
            self.stroke_rr(x, y, w, h, rad, mid.0, mid.1, stroke_w);
            return;
        };
        let rounded = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: x + 0.5,
                top: y + 0.5,
                right: x + w - 0.5,
                bottom: y + h - 0.5,
            },
            radiusX: rad,
            radiusY: rad,
        };
        unsafe { t.DrawRoundedRectangle(&rounded, &brush, stroke_w, None::<&ID2D1StrokeStyle>) };
    }

    fn top_highlight(&mut self, x: f32, y: f32, w: f32, rad: f32, alpha: f32) {
        if w <= rad * 2.0 + 4.0 {
            return;
        }
        let Some(collection) = self.cached_stops(
            (0xFFFFFF, alpha),
            (0xFFFFFF, alpha * 0.35),
            Some((0xFFFFFF, 0.0)),
        ) else {
            return;
        };
        let Some(t) = &self.target else {
            return;
        };
        let inset = (rad * 0.55).max(4.0);
        let x1 = x + inset;
        let x2 = x + w - inset;
        let py = y + 0.8;
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: Vector2 { X: x1, Y: py },
            endPoint: Vector2 { X: x2, Y: py },
        };
        let Ok(brush) = (unsafe { t.CreateLinearGradientBrush(&props, None, &collection) }) else {
            return;
        };
        unsafe {
            t.DrawLine(
                Vector2 { X: x1, Y: py },
                Vector2 { X: x2, Y: py },
                &brush,
                1.0,
                None::<&ID2D1StrokeStyle>,
            );
        }
    }

    fn stroke_polyline(&self, pts: &[Vector2], closed: bool, rgb: u32, alpha: f32, width: f32) {
        let (Some(f), Some(t), Some(b)) = (&self.factory, &self.target, &self.brush) else {
            return;
        };
        if pts.len() < 2 {
            return;
        }
        let Ok(geo) = (unsafe { f.CreatePathGeometry() }) else {
            return;
        };
        let Ok(sink) = (unsafe { geo.Open() }) else {
            return;
        };
        unsafe {
            sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_HOLLOW);
            for p in &pts[1..] {
                sink.AddLine(*p);
            }
            sink.EndFigure(if closed {
                D2D1_FIGURE_END_CLOSED
            } else {
                D2D1_FIGURE_END_OPEN
            });
            if sink.Close().is_ok() {
                b.SetColor(&Self::rgba(rgb, alpha));
                t.DrawGeometry(&geo, b, width, self.round_stroke.as_ref());
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn line(
        &self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        rgb: u32,
        alpha: f32,
        width: f32,
    ) {
        let (Some(t), Some(b)) = (&self.target, &self.brush) else {
            return;
        };
        unsafe {
            b.SetColor(&Self::rgba(rgb, alpha));
            t.DrawLine(
                Vector2 { X: x1, Y: y1 },
                Vector2 { X: x2, Y: y2 },
                b,
                width,
                self.round_stroke.as_ref(),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill_rr(&self, x: f32, y: f32, w: f32, h: f32, rad: f32, rgb: u32, alpha: f32) {
        let (Some(t), Some(b)) = (&self.target, &self.brush) else {
            return;
        };
        unsafe {
            b.SetColor(&Self::rgba(rgb, alpha));
            t.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: x,
                        top: y,
                        right: x + w,
                        bottom: y + h,
                    },
                    radiusX: rad,
                    radiusY: rad,
                },
                b,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stroke_rr(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        rad: f32,
        rgb: u32,
        alpha: f32,
        stroke_w: f32,
    ) {
        let (Some(t), Some(b)) = (&self.target, &self.brush) else {
            return;
        };
        unsafe {
            b.SetColor(&Self::rgba(rgb, alpha));
            t.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: x,
                        top: y,
                        right: x + w,
                        bottom: y + h,
                    },
                    radiusX: rad,
                    radiusY: rad,
                },
                b,
                stroke_w,
                None::<&ID2D1StrokeStyle>,
            );
        }
    }

    pub(crate) fn fill_circle(&self, cx: f32, cy: f32, r: f32, rgb: u32, alpha: f32) {
        self.fill_ellipse(cx, cy, r, r, rgb, alpha);
    }

    pub(crate) fn fill_ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, rgb: u32, alpha: f32) {
        let (Some(t), Some(b)) = (&self.target, &self.brush) else {
            return;
        };
        unsafe {
            b.SetColor(&Self::rgba(rgb, alpha));
            t.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: rx,
                    radiusY: ry,
                },
                b,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_area_sparkline(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        values: &[f32],
        rgb: u32,
        max_floor: f32,
    ) {
        if values.is_empty()
            || self.factory.is_none()
            || self.target.is_none()
            || self.brush.is_none()
        {
            return;
        }
        let peak = values
            .iter()
            .copied()
            .fold(max_floor, f32::max)
            .max(1.0);
        let count = values.len().max(2);
        let pts: Vec<Vector2> = if values.len() == 1 {
            vec![
                Vector2 {
                    X: x,
                    Y: y + h - 4.0 - (values[0] / peak).clamp(0.0, 1.0) * (h - 8.0),
                },
                Vector2 {
                    X: x + w,
                    Y: y + h - 4.0 - (values[0] / peak).clamp(0.0, 1.0) * (h - 8.0),
                },
            ]
        } else {
            values
                .iter()
                .enumerate()
                .map(|(i, &v)| Vector2 {
                    X: x + w * (i as f32 / (count - 1) as f32),
                    Y: y + h - 4.0 - (v / peak).clamp(0.0, 1.0) * (h - 8.0),
                })
                .collect()
        };

        let area_stops = self.cached_stops((rgb, 0.24), (rgb, 0.0), None);
        if let (Some(f), Some(t), Some(b)) = (&self.factory, &self.target, &self.brush) {
            if let Ok(area_geo) = unsafe { f.CreatePathGeometry() } {
                if let Ok(sink) = unsafe { area_geo.Open() } {
                    unsafe {
                        sink.BeginFigure(
                            Vector2 {
                                X: pts[0].X,
                                Y: y + h,
                            },
                            D2D1_FIGURE_BEGIN_FILLED,
                        );
                        for p in &pts {
                            sink.AddLine(*p);
                        }
                        sink.AddLine(Vector2 {
                            X: pts.last().unwrap().X,
                            Y: y + h,
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        if sink.Close().is_ok() {
                            if let Some(col) = area_stops {
                                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                                    startPoint: Vector2 { X: x, Y: y },
                                    endPoint: Vector2 { X: x, Y: y + h },
                                };
                                if let Ok(gb) = t.CreateLinearGradientBrush(&props, None, &col) {
                                    t.FillGeometry(&area_geo, &gb, None);
                                } else {
                                    b.SetColor(&Self::rgba(rgb, 0.14));
                                    t.FillGeometry(&area_geo, b, None);
                                }
                            } else {
                                b.SetColor(&Self::rgba(rgb, 0.14));
                                t.FillGeometry(&area_geo, b, None);
                            }
                        }
                    }
                }
            }
            if let Ok(line_geo) = unsafe { f.CreatePathGeometry() } {
                if let Ok(sink) = unsafe { line_geo.Open() } {
                    unsafe {
                        sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_HOLLOW);
                        for p in &pts[1..] {
                            sink.AddLine(*p);
                        }
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        if sink.Close().is_ok() {
                            b.SetColor(&Self::rgba(rgb, 0.96));
                            t.DrawGeometry(&line_geo, b, 1.8, self.round_stroke.as_ref());
                        }
                    }
                }
            }
        }
        if let Some(last) = pts.last() {
            self.fill_circle(last.X, last.Y, 5.2, rgb, 0.22);
            self.fill_circle(last.X, last.Y, 2.4, 0xFFFFFF, 0.98);
        }
    }

    fn text_format(
        &mut self,
        family: FontFamilyKind,
        size: f32,
        weight: u8,
        align: AlignKind,
    ) -> Option<IDWriteTextFormat> {
        let key = (family, (size * 10.0).round() as i32, weight, align);
        if let Some(fmt) = self.fonts.get(&key) {
            return Some(fmt.clone());
        }
        let dw = self.dwrite.as_ref()?;
        let fam_str = match family {
            FontFamilyKind::Ui => {
                if self.win11 {
                    "Segoe UI Variable Text"
                } else {
                    "Segoe UI"
                }
            }
            FontFamilyKind::Mono => "Consolas",
        };
        let family_w = to_wide(fam_str);
        let locale_w = to_wide("en-US");
        let w = match weight {
            0 => DWRITE_FONT_WEIGHT_LIGHT,
            2 => DWRITE_FONT_WEIGHT_SEMI_BOLD,
            3 => DWRITE_FONT_WEIGHT_BOLD,
            _ => DWRITE_FONT_WEIGHT_NORMAL,
        };
        let fmt = unsafe {
            dw.CreateTextFormat(
                PCWSTR(family_w.as_ptr()),
                None,
                w,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                PCWSTR(locale_w.as_ptr()),
            )
        }
        .ok()?;
        unsafe {
            let _ = fmt.SetTextAlignment(match align {
                AlignKind::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                AlignKind::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                AlignKind::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            let trimming = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            let _ = fmt.SetTrimming(&trimming, None);
        }
        self.fonts.insert(key, fmt.clone());
        Some(fmt)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        family: FontFamilyKind,
        size: f32,
        weight: u8,
        align: AlignKind,
        rgb: u32,
        alpha: f32,
        halo: bool,
    ) {
        if text.is_empty() {
            return;
        }
        let Some(fmt) = self.text_format(family, size, weight, align) else {
            return;
        };
        self.draw_text_with_fmt(text, x, y, w, h, &fmt, rgb, alpha, halo);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_text_named(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        face: &str,
        size: f32,
        weight: u16,
        italic: bool,
        align_h: u8,
        align_v: u8,
        rgb: u32,
        alpha: f32,
        halo: bool,
        private_fonts: Option<&IDWriteFontCollection>,
    ) {
        if text.is_empty() {
            return;
        }
        let face_trim = if face.trim().is_empty() {
            if self.win11 {
                "Segoe UI Variable Text"
            } else {
                "Segoe UI"
            }
        } else {
            face.trim()
        };
        let face_w = to_wide(face_trim);
        let use_private = private_fonts.and_then(|coll| {
            let mut idx = 0u32;
            let mut exists = BOOL(0);
            let ok = unsafe { coll.FindFamilyName(PCWSTR(face_w.as_ptr()), &mut idx, &mut exists) }
                .is_ok();
            (ok && exists.as_bool()).then_some(coll)
        });
        let has_private = use_private.is_some();
        let key = (
            face_trim.to_ascii_lowercase(),
            (size * 10.0).round() as i32,
            weight,
            italic,
            align_h,
            align_v,
            has_private,
        );
        let fmt = if let Some(existing) = self.named_fonts.get(&key) {
            existing.clone()
        } else {
            let Some(dw) = self.dwrite.as_ref() else {
                return;
            };
            let locale_w = to_wide("en-US");
            let built = unsafe {
                dw.CreateTextFormat(
                    PCWSTR(face_w.as_ptr()),
                    use_private,
                    DWRITE_FONT_WEIGHT(i32::from(weight.clamp(100, 900))),
                    if italic {
                        DWRITE_FONT_STYLE_ITALIC
                    } else {
                        DWRITE_FONT_STYLE_NORMAL
                    },
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale_w.as_ptr()),
                )
            };
            let Ok(built) = built else {
                return;
            };
            unsafe {
                let _ = built.SetTextAlignment(match align_h {
                    1 => DWRITE_TEXT_ALIGNMENT_CENTER,
                    2 => DWRITE_TEXT_ALIGNMENT_TRAILING,
                    _ => DWRITE_TEXT_ALIGNMENT_LEADING,
                });
                let _ = built.SetParagraphAlignment(match align_v {
                    1 => DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    2 => DWRITE_PARAGRAPH_ALIGNMENT_FAR,
                    _ => DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                });
                let _ = built.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                let trimming = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                let _ = built.SetTrimming(&trimming, None);
            }
            if self.named_fonts.len() >= 64 {
                self.named_fonts.clear();
            }
            self.named_fonts.insert(key, built.clone());
            built
        };
        self.draw_text_with_fmt(text, x, y, w, h, &fmt, rgb, alpha, halo);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text_with_fmt(
        &self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fmt: &IDWriteTextFormat,
        rgb: u32,
        alpha: f32,
        halo: bool,
    ) {
        let (Some(t), Some(b)) = (&self.target, &self.brush) else {
            return;
        };
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            if halo {
                let lum = ((rgb >> 16) & 0xFF) * 3 + ((rgb >> 8) & 0xFF) * 6 + (rgb & 0xFF);
                let halo_rgb = if lum > 1280 { 0x05070C } else { 0xFFFFFF };
                b.SetColor(&Self::rgba(halo_rgb, alpha * 0.42));
                t.DrawText(
                    &wide,
                    fmt,
                    &D2D_RECT_F {
                        left: x + 0.8,
                        top: y + 1.2,
                        right: x + w + 0.8,
                        bottom: y + h + 1.2,
                    },
                    b,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            b.SetColor(&Self::rgba(rgb, alpha));
            t.DrawText(
                &wide,
                fmt,
                &D2D_RECT_F {
                    left: x,
                    top: y,
                    right: x + w,
                    bottom: y + h,
                },
                b,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

struct Palette {
    ink: u32,
    sub_ink: u32,
    halo: bool,
    accent: u32,
}

fn resolve_palette(inst: &WidgetInstance, data: &WidgetRenderData<'_>) -> Palette {
    let surf = inst.effective_surface();
    let light_ink = match inst.text_mode.as_str() {
        "dark" => false,
        "light" => true,
        _ => match surf {
            "nothing" | "obsidian" => true,
            "clear" | "glass" => !data.wallpaper_is_light,
            _ => !data.light_theme,
        },
    };
    let (ink, sub_ink) = if light_ink {
        (0xF5F5F7, 0xA1A1AA)
    } else {
        (0x0B0B0D, 0x52525B)
    };
    Palette {
        ink: inst.color_rgb.unwrap_or(ink),
        sub_ink,
        halo: surf == "clear",
        accent: inst.color_rgb.unwrap_or(inst.accent_rgb),
    }
}

fn draw_surface(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    radius: f32,
    data: &WidgetRenderData<'_>,
) {
    let surf = inst.effective_surface();
    let op = f32::from(inst.opacity_pct.min(100)) / 100.0;
    let rad = radius.min(h * 0.5);

    match surf {
        "nothing" => {
            let a = (0.42 + op * 0.54).clamp(0.28, 0.96);
            c.fill_rr_linear(
                0.5,
                0.5,
                w - 1.0,
                h - 1.0,
                rad,
                Vector2 { X: 0.0, Y: 0.0 },
                Vector2 { X: 0.0, Y: h },
                (0x111114, a),
                (0x0A0A0D, a),
            );
            c.stroke_rr_sunlit(
                0.5,
                0.5,
                w - 1.0,
                h - 1.0,
                rad,
                1.0,
                (0xFFFFFF, 0.16),
                (0xFFFFFF, 0.07),
                (0xFFFFFF, 0.03),
            );
        }
        "obsidian" => {
            let a = (0.34 + op * 0.60).clamp(0.22, 0.94);
            c.fill_rr_linear(
                0.5,
                0.5,
                w - 1.0,
                h - 1.0,
                rad,
                Vector2 { X: 0.0, Y: 0.0 },
                Vector2 { X: w, Y: h },
                (0x0C0C0E, a),
                (0x060608, a),
            );
            c.stroke_rr_sunlit(
                0.5,
                0.5,
                w - 1.0,
                h - 1.0,
                rad,
                1.0,
                (0xFFFFFF, 0.20),
                (0xFFFFFF, 0.07),
                (0xFFFFFF, 0.025),
            );
            c.top_highlight(0.5, 0.5, w - 1.0, rad, 0.16);
        }
        "glass" => {
            if data.light_theme {
                let a = (op * 0.78).clamp(0.16, 0.86);
                c.fill_rr_linear(
                    0.5,
                    0.5,
                    w - 1.0,
                    h - 1.0,
                    rad,
                    Vector2 { X: 0.0, Y: 0.0 },
                    Vector2 { X: w, Y: h },
                    (0xFAFAFB, a),
                    (0xEAEAEF, a),
                );
                c.stroke_rr_sunlit(
                    0.5,
                    0.5,
                    w - 1.0,
                    h - 1.0,
                    rad,
                    1.0,
                    (0xFFFFFF, 0.85),
                    (0x000000, 0.12),
                    (0x000000, 0.18),
                );
                c.top_highlight(0.5, 0.5, w - 1.0, rad, 0.70);
            } else {
                let a = (op * 0.78).clamp(0.12, 0.84);
                c.fill_rr_linear(
                    0.5,
                    0.5,
                    w - 1.0,
                    h - 1.0,
                    rad,
                    Vector2 { X: 0.0, Y: 0.0 },
                    Vector2 { X: w, Y: h },
                    (0x17171A, a),
                    (0x0A0A0C, a),
                );
                c.stroke_rr(
                    1.5,
                    1.5,
                    w - 3.0,
                    h - 3.0,
                    (rad - 0.5).max(1.0),
                    0x000000,
                    0.32,
                    1.0,
                );
                c.stroke_rr_sunlit(
                    0.5,
                    0.5,
                    w - 1.0,
                    h - 1.0,
                    rad,
                    1.0,
                    (0xFFFFFF, 0.28),
                    (0xFFFFFF, 0.10),
                    (0xFFFFFF, 0.035),
                );
                c.top_highlight(0.5, 0.5, w - 1.0, rad, 0.24);
            }
        }
        _ => {
            if !data.effective_locked {
                c.fill_rr(0.5, 0.5, w - 1.0, h - 1.0, rad, 0x000000, 1.5 / 255.0);
            }
        }
    }

    if !data.effective_locked && (data.is_hovered || data.is_dragging || data.scale_hud_pct.is_some()) {
        let a = if data.is_dragging { 0.72 } else if data.scale_hud_pct.is_some() { 0.44 } else { 0.38 };
        c.stroke_rr(1.0, 1.0, w - 2.0, h - 2.0, rad, 0xFFFFFF, a, 1.2);
        let cx = w * 0.5;
        for dx in [-5.0f32, 0.0, 5.0] {
            c.fill_circle(cx + dx, 5.5, 1.1, 0xFFFFFF, 0.55);
        }
    }
}

fn day_upper(dow: u32) -> &'static str {
    const DAYS: [&str; 7] = [
        "SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY",
    ];
    DAYS[(dow as usize) % 7]
}

fn month_upper(m: u32) -> &'static str {
    const M: [&str; 12] = [
        "JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY", "AUGUST", "SEPTEMBER",
        "OCTOBER", "NOVEMBER", "DECEMBER",
    ];
    M[(m.saturating_sub(1) as usize) % 12]
}

fn format_hm(hour24: u32, minute: u32, param: &str) -> (String, String, String, &'static str) {
    let is_12h = krack_core::widgets::parse_is_12h_param(param);
    if is_12h {
        let ampm = if hour24 >= 12 { "PM" } else { "AM" };
        let h12 = match hour24 % 12 {
            0 => 12,
            n => n,
        };
        (
            format!("{h12:02}"),
            format!("{minute:02}"),
            format!("{h12:02}:{minute:02}"),
            ampm,
        )
    } else {
        (
            format!("{hour24:02}"),
            format!("{minute:02}"),
            format!("{hour24:02}:{minute:02}"),
            "",
        )
    }
}

fn pt_in_rect(pt: Option<(f32, f32)>, x: f32, y: f32, w: f32, h: f32) -> bool {
    pt.is_some_and(|(px, py)| px >= x && py >= y && px < x + w && py < y + h)
}

#[inline]
fn is_light_ink(pal: &Palette) -> bool {
    pal.ink != 0x0B0B0D
}

#[inline]
fn well_fill(pal: &Palette) -> (u32, f32) {
    if is_light_ink(pal) {
        (0x000000, 0.28)
    } else {
        (0x000000, 0.06)
    }
}

#[inline]
fn well_rim(pal: &Palette) -> (u32, f32) {
    if is_light_ink(pal) {
        (0xFFFFFF, 0.08)
    } else {
        (0x000000, 0.10)
    }
}

#[inline]
fn signal_col(pal: &Palette) -> u32 {
    if !is_light_ink(pal) && pal.accent == 0xF5F5F7 {
        pal.ink
    } else {
        pal.accent
    }
}

fn draw_widget_header(
    c: &mut PremulWidgetCanvas,
    w: f32,
    title: &str,
    right: &str,
    pal: &Palette,
    right_hover: bool,
) {
    c.draw_text(
        title,
        16.0,
        10.0,
        w * 0.56,
        16.0,
        FontFamilyKind::Mono,
        8.5,
        2,
        AlignKind::Left,
        pal.sub_ink,
        0.74,
        pal.halo,
    );
    if !right.is_empty() {
        c.draw_text(
            right,
            w * 0.42,
            10.0,
            w * 0.58 - 16.0,
            16.0,
            FontFamilyKind::Mono,
            8.0,
            if right_hover { 2 } else { 1 },
            AlignKind::Right,
            if right_hover { pal.ink } else { pal.sub_ink },
            if right_hover { 0.98 } else { 0.68 },
            pal.halo,
        );
    }
    c.line(16.0, 30.0, w - 16.0, 30.0, pal.ink, 0.10, 0.75);
}

fn draw_icon_arrow_down(c: &PremulWidgetCanvas, cx: f32, cy: f32, rgb: u32, alpha: f32) {
    c.line(cx, cy - 4.0, cx, cy + 3.8, rgb, alpha, 1.4);
    c.stroke_polyline(
        &[
            Vector2 { X: cx - 3.0, Y: cy + 0.8 },
            Vector2 { X: cx, Y: cy + 4.0 },
            Vector2 { X: cx + 3.0, Y: cy + 0.8 },
        ],
        false,
        rgb,
        alpha,
        1.4,
    );
}

fn draw_icon_arrow_up(c: &PremulWidgetCanvas, cx: f32, cy: f32, rgb: u32, alpha: f32) {
    c.line(cx, cy - 3.8, cx, cy + 4.0, rgb, alpha, 1.4);
    c.stroke_polyline(
        &[
            Vector2 { X: cx - 3.0, Y: cy - 0.8 },
            Vector2 { X: cx, Y: cy - 4.0 },
            Vector2 { X: cx + 3.0, Y: cy - 0.8 },
        ],
        false,
        rgb,
        alpha,
        1.4,
    );
}

pub fn base_widget_dimensions(inst: &WidgetInstance, _data: &WidgetRenderData<'_>) -> (f32, f32) {
    krack_core::widgets::find_catalog(&inst.kind)
        .map(|c| (f32::from(c.default_w), f32::from(c.default_h)))
        .unwrap_or((240.0, 100.0))
}

/// Renders one widget instance into an already-begun `PremulWidgetCanvas` (`0..w`, `0..h`) and returns interactive hit zones.
pub fn render_widget(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
) -> Vec<HitZone> {
    let mut hits = Vec::new();
    let pal = resolve_palette(inst, data);

    match inst.kind.as_str() {
        "mond_clock" => render_mond_clock(c, inst, w, h, data, &pal),
        "mond_vertical_clock" => render_mond_vertical_clock(c, inst, w, h, data, &pal),
        "dot_matrix_clock" => render_dot_matrix_clock(c, inst, w, h, data, &pal),
        "world_clock" => render_world_clock(c, inst, w, h, data, &pal),
        "glyph_clock" => render_glyph_clock(c, inst, w, h, data, &pal),
        "word_clock" => render_word_clock(c, inst, w, h, data, &pal),
        "month_calendar" => render_month_calendar(c, inst, w, h, data, &pal),
        "now_playing" => render_now_playing(c, inst, w, h, data, &pal, &mut hits),
        "weather_card" => render_weather_card(c, inst, w, h, data, &pal),
        "sparkline_graph" => render_sparkline_graph(c, inst, w, h, data, &pal, &mut hits),
        "net_speed_ping" => render_net_speed_ping(c, inst, w, h, data, &pal, &mut hits),
        "stats_bars" => render_stats_bars(c, inst, w, h, data, &pal, &mut hits),
        "storage_drives" => render_storage_drives(c, inst, w, h, data, &pal),
        "year_countdown" => render_year_countdown(c, inst, w, h, data, &pal),
        "process_monitor" => render_process_monitor(c, inst, w, h, data, &pal, &mut hits),
        "github_heatmap" => render_github_heatmap(c, inst, w, h, data, &pal, &mut hits),
        "cpu_core_grid" => render_cpu_core_grid(c, inst, w, h, data, &pal),
        _ => {}
    }

    if let Some(scale_pct) = data.scale_hud_pct {
        draw_scale_hud(c, w, scale_pct, data.hover_pt, &mut hits);
    }

    hits
}

fn draw_scale_hud(
    c: &mut PremulWidgetCanvas,
    w: f32,
    scale_pct: u16,
    hover_pt: Option<(f32, f32)>,
    hits: &mut Vec<HitZone>,
) {
    let hud_w = 160.0_f32.min((w - 12.0).max(124.0));
    let hud_h = 22.0;
    let hx = ((w - hud_w) * 0.5).max(4.0);
    let hy = 6.0;
    c.fill_rr(hx, hy, hud_w, hud_h, 11.0, 0x0B0B0D, 0.94);
    c.stroke_rr(hx, hy, hud_w, hud_h, 11.0, 0xFFFFFF, 0.34, 1.0);

    c.draw_text(
        &format!("{scale_pct}%"),
        hx + 6.0,
        hy,
        38.0,
        hud_h,
        FontFamilyKind::Mono,
        8.5,
        3,
        AlignKind::Center,
        0xF2F2F2,
        0.98,
        false,
    );

    let btn_y = hy + 3.0;
    let btn_h = hud_h - 6.0;
    let buttons = [
        (hx + hud_w - 112.0, 38.0, "Save", WidgetAction::ScaleSave),
        (hx + hud_w - 70.0, 38.0, "Lock", WidgetAction::ScaleLock),
        (hx + hud_w - 28.0, 22.0, "×", WidgetAction::ScaleCancel),
    ];
    for (bx, bw, label, act) in buttons {
        let hov = pt_in_rect(hover_pt, bx, btn_y, bw, btn_h);
        c.fill_rr(bx, btn_y, bw, btn_h, 6.0, 0xFFFFFF, if hov { 0.24 } else { 0.11 });
        c.stroke_rr(bx, btn_y, bw, btn_h, 6.0, 0xFFFFFF, if hov { 0.48 } else { 0.18 }, 0.8);
        c.draw_text(
            label,
            bx,
            btn_y,
            bw,
            btn_h,
            FontFamilyKind::Ui,
            8.5,
            2,
            AlignKind::Center,
            0xF2F2F2,
            if hov { 1.0 } else { 0.90 },
            false,
        );
        hits.push(HitZone::new(bx, btn_y, bw, btn_h, act));
    }
}

fn has_electroharmonix(dwrite: Option<&IDWriteFactory>) -> bool {
    static FOUND: OnceLock<bool> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let Some(dw) = dwrite else {
            return false;
        };
        let mut coll = None;
        if unsafe { dw.GetSystemFontCollection(&mut coll, false) }.is_err() {
            return false;
        }
        let Some(coll) = coll else {
            return false;
        };
        let name = to_wide("Electroharmonix");
        let mut idx = 0u32;
        let mut exists = BOOL(0);
        unsafe { coll.FindFamilyName(PCWSTR(name.as_ptr()), &mut idx, &mut exists) }.is_ok()
            && exists.as_bool()
    })
}

fn has_quicksand(dwrite: Option<&IDWriteFactory>) -> bool {
    static FOUND: OnceLock<bool> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let Some(dw) = dwrite else {
            return false;
        };
        let mut coll = None;
        if unsafe { dw.GetSystemFontCollection(&mut coll, false) }.is_err() {
            return false;
        }
        let Some(coll) = coll else {
            return false;
        };
        let name = to_wide("Quicksand");
        let mut idx = 0u32;
        let mut exists = BOOL(0);
        unsafe { coll.FindFamilyName(PCWSTR(name.as_ptr()), &mut idx, &mut exists) }.is_ok()
            && exists.as_bool()
    })
}

fn render_mond_clock(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    _h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, _h, 16.0, data);
    let (day_col, date_col, time_col) = inst.resolve_element_colors(pal.ink);
    let spaced_day: String = day_upper(data.dow)
        .chars()
        .map(|ch| ch.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    let anurati = c.ensure_anurati_fonts();
    let day_sz = if day_upper(data.dow).len() >= 9 { 34.0 } else { 38.0 };
    c.draw_text_named(
        &spaced_day,
        8.0,
        8.0,
        w - 16.0,
        46.0,
        "Anurati",
        day_sz,
        400,
        false,
        1,
        1,
        day_col,
        0.97,
        pal.halo,
        anurati.as_ref(),
    );

    let ui_face = if has_quicksand(c.dwrite.as_ref()) {
        "Quicksand"
    } else if c.win11 {
        "Segoe UI Variable Text"
    } else {
        "Segoe UI"
    };
    let date_s = format!("{}  {},  {}.", data.day, month_upper(data.month), data.year);
    c.draw_text_named(
        &date_s,
        8.0,
        58.0,
        w - 16.0,
        22.0,
        ui_face,
        14.0,
        600,
        false,
        1,
        1,
        date_col,
        0.92,
        pal.halo,
        None,
    );

    let time_line = if krack_core::widgets::parse_is_12h_param(&inst.param) {
        let ap = if data.hour24 >= 12 { "PM" } else { "AM" };
        let h12 = match data.hour24 % 12 {
            0 => 12,
            n => n,
        };
        format!("- {h12}:{:02} {ap} -", data.minute)
    } else {
        format!("- {:02}:{:02} -", data.hour24, data.minute)
    };
    c.draw_text_named(
        &time_line,
        8.0,
        88.0,
        w - 16.0,
        24.0,
        ui_face,
        14.5,
        600,
        false,
        1,
        1,
        time_col,
        0.96,
        pal.halo,
        None,
    );
}

fn render_mond_vertical_clock(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 14.0, data);
    let (day_col, date_col, time_col) = inst.resolve_element_colors(pal.ink);
    let electro = has_electroharmonix(c.dwrite.as_ref());
    let anurati = if electro {
        None
    } else {
        c.ensure_anurati_fonts()
    };
    let letter_face = if electro {
        "Electroharmonix"
    } else if anurati.is_some() {
        "Anurati"
    } else if c.win11 {
        "Bahnschrift"
    } else {
        "Segoe UI"
    };
    let footer_face = if electro {
        "Electroharmonix"
    } else if c.win11 {
        "Bahnschrift"
    } else {
        "Segoe UI"
    };
    let chars: Vec<char> = day_upper(data.dow).chars().collect();
    let count = chars.len().max(1) as f32;
    let top_y = 8.0;
    let usable_h = (h - 82.0).max(120.0);
    let step = usable_h / count;
    let letter_sz = (step * 0.78).clamp(22.0, 42.0);
    let col_x = 12.0;
    let col_w = 56.0;
    for (idx, ch) in chars.iter().enumerate() {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        c.draw_text_named(
            s,
            col_x,
            top_y + idx as f32 * step,
            col_w,
            step,
            letter_face,
            letter_sz,
            if electro { 700 } else { 400 },
            false,
            1,
            1,
            day_col,
            0.97,
            pal.halo,
            anurati.as_ref(),
        );
    }

    let date_s = format!("{} {}", data.day, month_upper(data.month));
    c.draw_text_named(
        &date_s,
        14.0,
        (h - 56.0).max(top_y + usable_h + 2.0),
        w - 20.0,
        24.0,
        footer_face,
        18.0,
        700,
        false,
        0,
        1,
        date_col,
        0.96,
        pal.halo,
        None,
    );

    let (_, _, hm, ap) = format_hm(data.hour24, data.minute, &inst.param);
    let time_line = if ap.is_empty() {
        hm
    } else {
        format!("{hm} {ap}")
    };
    c.draw_text_named(
        &time_line,
        14.0,
        (h - 28.0).max(top_y + usable_h + 28.0),
        w - 20.0,
        24.0,
        footer_face,
        18.0,
        700,
        false,
        0,
        1,
        time_col,
        0.96,
        pal.halo,
        None,
    );
}

fn render_dot_matrix_clock(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 18.0, data);
    let (_, _, hm, ap) = format_hm(data.hour24, data.minute, &inst.param);
    let header_left = format!("{}  {:02} {}", &day_upper(data.dow)[..3], data.day, month_upper(data.month));
    c.draw_text(
        &header_left,
        16.0,
        11.0,
        w - 72.0,
        14.0,
        FontFamilyKind::Mono,
        8.2,
        2,
        AlignKind::Left,
        pal.sub_ink,
        0.74,
        pal.halo,
    );
    if !ap.is_empty() {
        c.draw_text(
            ap,
            w - 56.0,
            11.0,
            40.0,
            14.0,
            FontFamilyKind::Mono,
            8.2,
            2,
            AlignKind::Right,
            pal.ink,
            0.84,
            pal.halo,
        );
    }

    let chars: Vec<char> = hm.chars().collect();
    let total_cols: f32 = chars.iter().map(|&ch| if ch == ':' { 2.0 } else { 5.0 }).sum::<f32>()
        + (chars.len().saturating_sub(1) as f32) * 1.6;
    let pitch = ((w - 44.0) / total_cols.max(1.0)).clamp(3.2, 6.2);
    let dot_r = pitch * 0.36;
    let start_x = (w - total_cols * pitch) * 0.5;
    let start_y = 34.0 + ((h - 46.0) - 7.0 * pitch).max(0.0) * 0.5;
    let mut cx = start_x;
    for ch in chars {
        if ch == ':' {
            for r in [2.0f32, 4.0] {
                c.fill_circle(cx + pitch, start_y + (r + 0.5) * pitch, dot_r, pal.ink, 0.96);
            }
            cx += pitch * 3.6;
        } else {
            let rows = dot_glyph_5x7(ch);
            for (r, &bits) in rows.iter().enumerate() {
                for col in 0..5usize {
                    let on = ((bits >> (4 - col)) & 1) != 0;
                    c.fill_circle(
                        cx + (col as f32 + 0.5) * pitch,
                        start_y + (r as f32 + 0.5) * pitch,
                        dot_r,
                        if on { pal.ink } else { pal.sub_ink },
                        if on { 0.96 } else { 0.14 },
                    );
                }
            }
            cx += pitch * 6.6;
        }
    }
}

fn render_world_clock(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let cities = parse_world_cities(&inst.param);
    let cols = cities.len().max(1);
    let pad = 16.0;
    let cw = (w - pad * 2.0) / cols as f32;
    let is12 = parse_is_12h_param(&inst.param);
    let utc_min = i32::try_from(data.utc_hour * 60 + data.utc_minute).unwrap_or(0);
    let local_min = i32::try_from(data.hour24 * 60 + data.minute).unwrap_or(0);

    for (idx, (city, off)) in cities.iter().enumerate() {
        let x0 = pad + idx as f32 * cw;
        if idx > 0 {
            c.line(x0, 16.0, x0, h - 16.0, pal.ink, 0.08, 1.0);
        }
        let target_total = utc_min + *off;
        let hm_min = target_total.rem_euclid(1440) as u32;
        let hh = hm_min / 60;
        let mm = hm_min % 60;
        let day_delta = (target_total.div_euclid(1440)) - ((utc_min + (local_min - utc_min)).div_euclid(1440));
        let delta_tag = if day_delta > 0 {
            "+1D"
        } else if day_delta < 0 {
            "-1D"
        } else {
            "TODAY"
        };
        let short_city: String = city.chars().take(7).collect();
        c.draw_text(
            &short_city,
            x0 + 6.0,
            16.0,
            cw - 12.0,
            14.0,
            FontFamilyKind::Mono,
            8.2,
            2,
            AlignKind::Center,
            pal.sub_ink,
            0.78,
            pal.halo,
        );
        let (_, _, hm, ap) = format_hm(hh, mm, if is12 { "12h" } else { "24h" });
        c.draw_text(
            &hm,
            x0 + 4.0,
            38.0,
            cw - 8.0,
            30.0,
            FontFamilyKind::Mono,
            18.5,
            3,
            AlignKind::Center,
            pal.ink,
            0.97,
            pal.halo,
        );
        let sub = if ap.is_empty() {
            format!("{delta_tag}  UTC{:+.0}", (*off as f32) / 60.0)
        } else {
            format!("{ap} · {delta_tag}")
        };
        c.draw_text(
            &sub,
            x0 + 4.0,
            h - 32.0,
            cw - 8.0,
            16.0,
            FontFamilyKind::Mono,
            7.8,
            1,
            AlignKind::Center,
            pal.sub_ink,
            0.66,
            pal.halo,
        );
    }
}

fn render_glyph_clock(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, w.min(h) * 0.24, data);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let rad = (w.min(h) * 0.5 - 16.0).max(36.0);
    c.stroke_rr(
        cx - rad,
        cy - rad,
        rad * 2.0,
        rad * 2.0,
        rad,
        pal.ink,
        0.16,
        1.1,
    );
    for tick in 0..60 {
        let ang = (tick as f32) * (std::f32::consts::TAU / 60.0) - std::f32::consts::FRAC_PI_2;
        let major = tick % 5 == 0;
        let r0 = rad - if major { 8.5 } else { 4.2 };
        let r1 = rad - 2.0;
        c.line(
            cx + ang.cos() * r0,
            cy + ang.sin() * r0,
            cx + ang.cos() * r1,
            cy + ang.sin() * r1,
            pal.ink,
            if major { 0.85 } else { 0.28 },
            if major { 1.4 } else { 0.8 },
        );
    }
    let hr_ang = (((data.hour24 % 12) as f32) + (data.minute as f32) / 60.0)
        * (std::f32::consts::TAU / 12.0)
        - std::f32::consts::FRAC_PI_2;
    let min_ang =
        (data.minute as f32) * (std::f32::consts::TAU / 60.0) - std::f32::consts::FRAC_PI_2;
    c.line(
        cx,
        cy,
        cx + hr_ang.cos() * (rad * 0.50),
        cy + hr_ang.sin() * (rad * 0.50),
        pal.ink,
        0.96,
        2.6,
    );
    c.line(
        cx,
        cy,
        cx + min_ang.cos() * (rad * 0.74),
        cy + min_ang.sin() * (rad * 0.74),
        pal.ink,
        0.92,
        1.6,
    );
    c.fill_circle(cx, cy, 3.2, pal.ink, 0.98);
    let (_, _, hm, ap) = format_hm(data.hour24, data.minute, &inst.param);
    let tag = if ap.is_empty() { hm } else { format!("{hm} {ap}") };
    c.draw_text(
        &tag,
        cx - 42.0,
        cy + rad * 0.28,
        84.0,
        14.0,
        FontFamilyKind::Mono,
        8.2,
        2,
        AlignKind::Center,
        pal.sub_ink,
        0.74,
        false,
    );
}

fn render_month_calendar(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let sun_first = inst.param.trim().eq_ignore_ascii_case("sun");
    let grid = month_calendar_grid(data.year, data.month, sun_first);
    let hdr = format!("{}  {}", month_upper(data.month), data.year);
    draw_widget_header(c, w, &hdr, day_upper(data.dow), pal, false);
    let cols_lbl = if sun_first {
        ["SU", "MO", "TU", "WE", "TH", "FR", "SA"]
    } else {
        ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
    };
    let pad = 16.0;
    let cw = (w - pad * 2.0) / 7.0;
    for (idx, &d) in cols_lbl.iter().enumerate() {
        c.draw_text(
            d,
            pad + idx as f32 * cw,
            34.0,
            cw,
            14.0,
            FontFamilyKind::Mono,
            7.5,
            2,
            AlignKind::Center,
            pal.sub_ink,
            0.62,
            false,
        );
    }
    let ch = (h - 58.0) / 6.0;
    for (idx, &day_num) in grid.cells.iter().enumerate() {
        if day_num == 0 {
            continue;
        }
        let col = (idx % 7) as f32;
        let row = (idx / 7) as f32;
        let x = pad + col * cw;
        let y = 50.0 + row * ch;
        let today = u32::from(day_num) == data.day;
        if today {
            let r = cw.min(ch) * 0.42;
            c.fill_circle(x + cw * 0.5, y + ch * 0.5, r, pal.ink, 0.94);
        }
        c.draw_text(
            &day_num.to_string(),
            x,
            y,
            cw,
            ch,
            FontFamilyKind::Mono,
            9.5,
            if today { 3 } else { 1 },
            AlignKind::Center,
            if today { if is_light_ink(pal) { 0x0B0B0D } else { 0xF5F5F7 } } else { pal.ink },
            if today { 0.98 } else { 0.86 },
            false,
        );
    }
}

fn render_now_playing(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
    hits: &mut Vec<HitZone>,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let m = data.media;
    let active = m.is_some_and(|x| x.active && !x.title.trim().is_empty());
    let title = if active {
        m.map(|x| x.title.as_str()).unwrap_or("Nothing Playing")
    } else {
        "Nothing Playing"
    };
    let artist = if active {
        m.map(|x| x.artist.as_str()).unwrap_or("")
    } else if inst.param.trim().is_empty() {
        "Play media to sync SMTC"
    } else {
        inst.param.trim()
    };
    let playing = m.is_some_and(|x| x.playing);
    let prog = m.map(|x| x.progress.clamp(0.0, 1.0)).unwrap_or(0.0);

    c.fill_rr(14.0, 16.0, 44.0, 44.0, 10.0, pal.ink, 0.08);
    c.stroke_rr(14.0, 16.0, 44.0, 44.0, 10.0, pal.ink, 0.16, 1.0);
    c.fill_circle(36.0, 38.0, 11.0, pal.ink, 0.16);
    c.fill_circle(36.0, 38.0, 3.2, pal.ink, 0.78);

    c.draw_text(
        title,
        68.0,
        16.0,
        w - 82.0,
        22.0,
        FontFamilyKind::Ui,
        12.5,
        2,
        AlignKind::Left,
        pal.ink,
        0.96,
        pal.halo,
    );
    c.draw_text(
        artist,
        68.0,
        38.0,
        w - 172.0,
        16.0,
        FontFamilyKind::Ui,
        9.5,
        1,
        AlignKind::Left,
        pal.sub_ink,
        0.78,
        pal.halo,
    );

    let bx = w - 96.0;
    let by = 40.0;
    let btns = [
        (bx, "‹‹", WidgetAction::MediaPrev),
        (bx + 28.0, if playing { "II" } else { "▶" }, WidgetAction::MediaPlayPause),
        (bx + 56.0, "››", WidgetAction::MediaNext),
    ];
    for (x, lbl, act) in btns {
        let hov = pt_in_rect(data.hover_pt, x, by - 4.0, 24.0, 22.0);
        if hov {
            c.fill_rr(x, by - 4.0, 24.0, 22.0, 6.0, pal.ink, 0.14);
        }
        c.draw_text(
            lbl,
            x,
            by - 4.0,
            24.0,
            22.0,
            FontFamilyKind::Mono,
            9.5,
            2,
            AlignKind::Center,
            pal.ink,
            if hov { 1.0 } else { 0.85 },
            false,
        );
        hits.push(HitZone::new(x, by - 4.0, 24.0, 22.0, act));
    }

    let bar_y = h - 22.0;
    let bar_w = w - 28.0;
    c.fill_rr(14.0, bar_y, bar_w, 4.0, 2.0, pal.ink, 0.12);
    if prog > 0.01 {
        c.fill_rr(14.0, bar_y, (bar_w * prog).max(4.0), 4.0, 2.0, pal.ink, 0.90);
    }
}

fn render_weather_card(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let wd = data.weather;
    let city = wd
        .map(|x| x.city.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if inst.param.trim().is_empty() || inst.param.trim().eq_ignore_ascii_case("auto") {
                "LOCAL SKY"
            } else {
                inst.param.trim()
            }
        });
    let temp = wd.map(|x| format!("{:.0}°C", x.temp_c)).unwrap_or_else(|| "--°C".into());
    let cond = wd.map(|x| x.condition.as_str()).unwrap_or("SYNCING");
    let right_meta = wd
        .map(|x| format!("WIND {:.0} km/h  ·  UV {:.0}", x.wind_kmh, x.uv_index))
        .unwrap_or_else(|| "Fetching forecast…".into());

    c.draw_text(
        &city.to_ascii_uppercase(),
        16.0,
        14.0,
        w - 80.0,
        15.0,
        FontFamilyKind::Mono,
        8.5,
        2,
        AlignKind::Left,
        pal.sub_ink,
        0.78,
        pal.halo,
    );
    let glyph = wd.map(|x| x.glyph).unwrap_or(WeatherGlyphKind::Sun);
    let gx = w - 34.0;
    let gy = 30.0;
    match glyph {
        WeatherGlyphKind::Sun => {
            c.fill_circle(gx, gy, 8.0, pal.ink, 0.92);
        }
        WeatherGlyphKind::PartlyCloudy | WeatherGlyphKind::Cloud | WeatherGlyphKind::Fog => {
            c.fill_rr(gx - 12.0, gy - 2.0, 22.0, 10.0, 5.0, pal.ink, 0.85);
            if glyph == WeatherGlyphKind::PartlyCloudy {
                c.fill_circle(gx - 8.0, gy - 5.0, 5.0, pal.ink, 0.65);
            }
        }
        WeatherGlyphKind::Rain | WeatherGlyphKind::Storm | WeatherGlyphKind::Snow => {
            c.fill_rr(gx - 12.0, gy - 6.0, 22.0, 9.0, 4.5, pal.ink, 0.88);
            for dx in [-6.0f32, 0.0, 6.0] {
                c.line(gx + dx, gy + 5.0, gx + dx - 2.0, gy + 11.0, pal.ink, 0.80, 1.4);
            }
        }
    }
    c.draw_text(
        &temp,
        16.0,
        34.0,
        104.0,
        34.0,
        FontFamilyKind::Mono,
        25.0,
        3,
        AlignKind::Left,
        pal.ink,
        0.98,
        pal.halo,
    );
    c.draw_text(
        cond,
        122.0,
        42.0,
        w - 138.0,
        20.0,
        FontFamilyKind::Mono,
        10.5,
        2,
        AlignKind::Left,
        pal.ink,
        0.86,
        pal.halo,
    );
    c.draw_text(
        &right_meta,
        16.0,
        h - 28.0,
        w - 32.0,
        16.0,
        FontFamilyKind::Mono,
        8.2,
        1,
        AlignKind::Left,
        pal.sub_ink,
        0.68,
        pal.halo,
    );
}

fn render_storage_drives(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    draw_widget_header(c, w, "STORAGE DRIVES", &format!("{} MOUNTED", data.drives.len()), pal, false);
    if data.drives.is_empty() {
        c.draw_text(
            "Scanning fixed drives…",
            16.0,
            40.0,
            w - 32.0,
            h - 56.0,
            FontFamilyKind::Mono,
            9.0,
            1,
            AlignKind::Center,
            pal.sub_ink,
            0.58,
            false,
        );
        return;
    }
    let show = data.drives.len().min(3);
    let row_h = ((h - 42.0) / show as f32).min(28.0);
    for (idx, d) in data.drives.iter().take(show).enumerate() {
        let ry = 36.0 + idx as f32 * row_h;
        let free_gb = d.total_gb.saturating_sub(d.used_gb);
        c.draw_text(
            &d.letter,
            16.0,
            ry,
            26.0,
            16.0,
            FontFamilyKind::Mono,
            9.5,
            3,
            AlignKind::Left,
            pal.ink,
            0.94,
            false,
        );
        let bx = 46.0;
        let bw = (w - 156.0).max(60.0);
        c.fill_rr(bx, ry + 5.0, bw, 6.0, 3.0, pal.ink, 0.12);
        let frac = (f32::from(d.used_pct.min(100)) / 100.0).clamp(0.02, 1.0);
        c.fill_rr(bx, ry + 5.0, bw * frac, 6.0, 3.0, pal.ink, 0.90);
        c.draw_text(
            &format!("{free_gb}G free"),
            bx + bw + 8.0,
            ry,
            96.0,
            16.0,
            FontFamilyKind::Mono,
            8.5,
            1,
            AlignKind::Right,
            pal.sub_ink,
            0.78,
            false,
        );
    }
}

fn render_year_countdown(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let (label, target) = parse_countdown_param(&inst.param);
    let days_left = days_until_date(target, (data.year, data.month, data.day));
    let right_hdr = if days_left >= 0 {
        format!("{days_left}D TO {}", label.to_ascii_uppercase())
    } else {
        label.to_ascii_uppercase()
    };
    draw_widget_header(c, w, &format!("YEAR {}", data.year), &right_hdr, pal, false);
    let (yp, mp, _, dp) = year_month_day_progress(data.year, data.month, data.day, data.hour24, data.minute);
    let rows = [("DAY", dp), ("MONTH", mp), ("YEAR", yp)];
    let row_h = ((h - 46.0) / 3.0).min(28.0);
    let bx = 72.0;
    let bw = (w - 134.0).max(64.0);
    for (idx, (lbl, pct)) in rows.into_iter().enumerate() {
        let ry = 38.0 + idx as f32 * row_h;
        c.draw_text(
            lbl,
            16.0,
            ry,
            52.0,
            16.0,
            FontFamilyKind::Mono,
            8.2,
            2,
            AlignKind::Left,
            pal.sub_ink,
            0.80,
            false,
        );
        c.fill_rr(bx, ry + 5.0, bw, 6.0, 3.0, pal.ink, 0.12);
        c.fill_rr(
            bx,
            ry + 5.0,
            (bw * (pct / 100.0)).max(3.0),
            6.0,
            3.0,
            pal.ink,
            0.92,
        );
        c.draw_text(
            &format!("{pct:.0}%"),
            bx + bw + 8.0,
            ry,
            42.0,
            16.0,
            FontFamilyKind::Mono,
            8.5,
            2,
            AlignKind::Right,
            pal.ink,
            0.90,
            false,
        );
    }
}

fn render_word_clock(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let st = word_clock_state(data.hour24, data.minute);
    let pad_x = 18.0;
    let pad_y = 18.0;
    let cell_w = (w - pad_x * 2.0) / 11.0;
    let cell_h = (h - pad_y * 2.0) / 10.0;

    for (r_idx, row_str) in WORD_CLOCK_ROWS.iter().enumerate() {
        for (c_idx, ch) in row_str.chars().enumerate() {
            let active = st.active[r_idx][c_idx];
            let mut tmp = [0u8; 4];
            let s = ch.encode_utf8(&mut tmp);
            let rgb = if active { pal.ink } else { pal.sub_ink };
            let alpha = if active { 0.98 } else { 0.20 };
            c.draw_text(
                s,
                pad_x + (c_idx as f32) * cell_w,
                pad_y + (r_idx as f32) * cell_h,
                cell_w,
                cell_h,
                FontFamilyKind::Mono,
                12.5,
                if active { 3 } else { 1 },
                AlignKind::Center,
                rgb,
                alpha,
                pal.halo && active,
            );
        }
    }
    let scol = signal_col(pal);
    let corners = [
        (10.0, 10.0),
        (w - 10.0, 10.0),
        (w - 10.0, h - 10.0),
        (10.0, h - 10.0),
    ];
    for (i, &(px, py)) in corners.iter().enumerate() {
        let lit = (i as u8) < st.minute_pips;
        c.fill_circle(
            px,
            py,
            2.2,
            if lit { scol } else { pal.sub_ink },
            if lit { 0.96 } else { 0.20 },
        );
    }
}

fn render_sparkline_graph(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
    hits: &mut Vec<HitZone>,
) {
    draw_surface(c, inst, w, h, 18.0, data);
    let scol = signal_col(pal);
    let (title, val_str, pts) = data.sparkline.series(&inst.param);
    c.fill_circle(19.0, 21.0, 2.2, scol, 0.92);
    c.draw_text(
        title,
        26.0,
        12.0,
        w - 110.0,
        18.0,
        FontFamilyKind::Mono,
        9.0,
        2,
        AlignKind::Left,
        pal.sub_ink,
        0.78,
        false,
    );
    c.draw_text(
        &val_str,
        w - 92.0,
        10.0,
        76.0,
        22.0,
        FontFamilyKind::Mono,
        16.5,
        3,
        AlignKind::Right,
        pal.ink,
        0.98,
        pal.halo,
    );

    let px = 14.0;
    let py = 37.0;
    let pw = w - 28.0;
    let ph = h - 49.0;
    let (wrgb, wa) = well_fill(pal);
    let (rrgb, ra) = well_rim(pal);
    c.fill_rr(px, py, pw, ph, 8.0, wrgb, wa);
    c.stroke_rr(px, py, pw, ph, 8.0, rrgb, ra, 0.9);
    for frac in [0.25f32, 0.5, 0.75] {
        let gy = py + ph * frac;
        c.line(px + 2.0, gy, px + pw - 2.0, gy, pal.ink, 0.06, 0.9);
    }
    let max_floor = if inst.param.eq_ignore_ascii_case("net") {
        10.0
    } else {
        100.0
    };
    c.draw_area_sparkline(px + 4.0, py + 4.0, pw - 8.0, ph - 8.0, &pts, scol, max_floor);
    hits.push(HitZone::new(0.0, 0.0, w, 36.0, WidgetAction::SparklineCycle));
}

fn split_bps(bps: f64) -> (String, &'static str) {
    let mbps = bps * 8.0 / 1_000_000.0;
    if mbps >= 100.0 {
        (format!("{mbps:.0}"), "Mbps")
    } else if mbps >= 10.0 {
        (format!("{mbps:.1}"), "Mbps")
    } else if mbps >= 0.1 {
        (format!("{mbps:.2}"), "Mbps")
    } else {
        let kbps = bps * 8.0 / 1_000.0;
        (format!("{kbps:.0}"), "Kbps")
    }
}

fn render_net_speed_ping(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
    hits: &mut Vec<HitZone>,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let col_w = (w - 40.0) * 0.5;
    let scol = signal_col(pal);

    draw_icon_arrow_down(c, 22.0, 20.0, pal.ink, 0.88);
    c.draw_text(
        "DOWN",
        30.0,
        13.0,
        col_w - 14.0,
        14.0,
        FontFamilyKind::Mono,
        8.0,
        2,
        AlignKind::Left,
        pal.sub_ink,
        0.68,
        false,
    );
    let (dn_num, dn_unit) = split_bps(data.sample.net_down_bps);
    let dn_w = (dn_num.len() as f32 * 10.6 + 6.0).min(col_w - 38.0);
    c.draw_text(
        &dn_num,
        18.0,
        30.0,
        dn_w,
        24.0,
        FontFamilyKind::Mono,
        17.5,
        3,
        AlignKind::Left,
        pal.ink,
        0.98,
        pal.halo,
    );
    c.draw_text(
        dn_unit,
        18.0 + dn_w,
        37.0,
        38.0,
        14.0,
        FontFamilyKind::Mono,
        8.5,
        1,
        AlignKind::Left,
        pal.sub_ink,
        0.66,
        false,
    );

    let mid_x = w * 0.5;
    c.line(mid_x, 16.0, mid_x, 58.0, pal.ink, 0.08, 1.0);

    let up_x = mid_x + 12.0;
    draw_icon_arrow_up(c, up_x + 4.0, 20.0, scol, 0.90);
    c.draw_text(
        "UP",
        up_x + 12.0,
        13.0,
        col_w - 14.0,
        14.0,
        FontFamilyKind::Mono,
        8.0,
        2,
        AlignKind::Left,
        pal.sub_ink,
        0.68,
        false,
    );
    let (up_num, up_unit) = split_bps(data.sample.net_up_bps);
    let up_w = (up_num.len() as f32 * 10.6 + 6.0).min(col_w - 38.0);
    c.draw_text(
        &up_num,
        up_x,
        30.0,
        up_w,
        24.0,
        FontFamilyKind::Mono,
        17.5,
        3,
        AlignKind::Left,
        pal.ink,
        0.98,
        pal.halo,
    );
    c.draw_text(
        up_unit,
        up_x + up_w,
        37.0,
        38.0,
        14.0,
        FontFamilyKind::Mono,
        8.5,
        1,
        AlignKind::Left,
        pal.sub_ink,
        0.66,
        false,
    );

    c.line(18.0, 66.0, w - 18.0, 66.0, pal.ink, 0.08, 1.0);
    let (led_col, ping_txt) = match data.ping_ms {
        Some(ms) if ms <= 80 => (0xA7BFA8, format!("PING {ms} ms")),
        Some(ms) if ms <= 180 => (0xD6C3A5, format!("PING {ms} ms")),
        Some(ms) => (0xD71921, format!("PING {ms} ms")),
        None => (pal.sub_ink, "PING -- ms".into()),
    };
    c.fill_circle(21.0, 84.0, 2.4, led_col, 0.94);
    let link_txt = if data.net_info.link_mbps > 0 {
        format!(
            "{} · {}M",
            data.net_info.kind.to_ascii_uppercase(),
            data.net_info.link_mbps
        )
    } else {
        data.net_info.kind.to_ascii_uppercase()
    };
    c.draw_text(
        &ping_txt,
        29.0,
        75.0,
        col_w,
        18.0,
        FontFamilyKind::Mono,
        9.0,
        2,
        AlignKind::Left,
        pal.sub_ink,
        0.80,
        pal.halo,
    );
    c.draw_text(
        &link_txt,
        w - 18.0 - col_w,
        75.0,
        col_w,
        18.0,
        FontFamilyKind::Mono,
        9.0,
        2,
        AlignKind::Right,
        pal.sub_ink,
        0.68,
        pal.halo,
    );
    hits.push(HitZone::new(0.0, 64.0, w, h - 64.0, WidgetAction::PingRefresh));
}

/// Live Desktop System Stats Card with CPU clock GHz, RAM/GPU/Disk telemetry bars,
/// network IO, and an interactive 24-column rolling bar graph.
fn render_stats_bars(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
    hits: &mut Vec<HitZone>,
) {
    draw_surface(c, inst, w, h, 16.0, data);
    let scol = signal_col(pal);
    let s = data.sample;
    let right_hdr = if s.cpu_ghz > 0.05 {
        format!("{:.2} GHz · {:.0}%", s.cpu_ghz, s.cpu_pct)
    } else {
        format!("CPU {:.0}%", s.cpu_pct)
    };
    let (metric_title, _, pts) = data.sparkline.series(&inst.param);
    let hdr_hov = pt_in_rect(data.hover_pt, 0.0, 0.0, w, 30.0);
    draw_widget_header(c, w, "SYSTEM STATS", &right_hdr, pal, hdr_hov);
    hits.push(HitZone::new(0.0, 0.0, w, 32.0, WidgetAction::SparklineCycle));

    let gpu_pct = if s.gpu_available {
        s.gpu_pct.clamp(0.0, 100.0)
    } else {
        0.0
    };
    let gpu_val = if s.gpu_available {
        format!("{gpu_pct:.0}%")
    } else {
        "--".into()
    };
    let disk_pct = if s.ssd_available {
        s.ssd_active_pct.clamp(0.0, 100.0)
    } else if let Some(drv) = data.drives.first() {
        f32::from(drv.used_pct.min(100))
    } else {
        0.0
    };
    let disk_val = if s.ssd_available {
        format!(
            "{disk_pct:.0}% · {} R/W",
            format_rate_bytes(s.ssd_read_bps + s.ssd_write_bps)
        )
    } else if let Some(drv) = data.drives.first() {
        format!("{} {}%", drv.letter, drv.used_pct)
    } else {
        "--".into()
    };

    let cpu_str = if s.cpu_ghz > 0.05 {
        format!("{:.0}% · {:.2}GHz", s.cpu_pct, s.cpu_ghz)
    } else {
        format!("{:.0}%", s.cpu_pct)
    };
    let ram_str = if s.ram_total_bytes > 0 {
        format!(
            "{}/{} · {:.0}%",
            format_gb(s.ram_used_bytes),
            format_gb(s.ram_total_bytes),
            s.ram_pct
        )
    } else {
        format!("{:.0}%", s.ram_pct)
    };

    let rows = [
        ("CPU", s.cpu_pct.clamp(0.0, 100.0), cpu_str),
        ("RAM", s.ram_pct.clamp(0.0, 100.0), ram_str),
        ("GPU", gpu_pct, gpu_val),
        ("DSK", disk_pct, disk_val),
    ];

    let bar_x = 52.0;
    let bar_w = (w - 156.0).max(56.0);
    for (idx, (lbl, pct, val_txt)) in rows.into_iter().enumerate() {
        let ry = 36.0 + (idx as f32) * 21.0;
        c.draw_text(
            lbl,
            16.0,
            ry,
            34.0,
            15.0,
            FontFamilyKind::Mono,
            8.5,
            2,
            AlignKind::Left,
            pal.sub_ink,
            0.84,
            false,
        );
        c.fill_rr(bar_x, ry + 5.0, bar_w, 5.0, 2.5, pal.ink, 0.11);
        let fill_w = (bar_w * (pct / 100.0)).max(if pct > 0.5 { 3.0 } else { 0.0 });
        if fill_w > 0.0 {
            let bcol = if pct >= 88.0 { 0xD71921 } else { scol };
            c.fill_rr(bar_x, ry + 5.0, fill_w, 5.0, 2.5, bcol, 0.94);
        }
        c.draw_text(
            &val_txt,
            bar_x + bar_w + 6.0,
            ry,
            w - (bar_x + bar_w + 22.0),
            15.0,
            FontFamilyKind::Mono,
            8.3,
            1,
            AlignKind::Right,
            pal.ink,
            0.88,
            pal.halo,
        );
    }

    // Net summary + rolling 24-column bar graph
    let net_line = format!(
        "NET  ↓ {}   ↑ {}",
        format_rate_bytes(s.net_down_bps),
        format_rate_bytes(s.net_up_bps)
    );
    c.line(16.0, 124.0, w - 16.0, 124.0, pal.ink, 0.08, 0.75);
    c.draw_text(
        &net_line,
        16.0,
        127.0,
        w - 118.0,
        15.0,
        FontFamilyKind::Mono,
        8.0,
        1,
        AlignKind::Left,
        pal.sub_ink,
        0.74,
        false,
    );
    c.draw_text(
        metric_title,
        w - 102.0,
        127.0,
        86.0,
        15.0,
        FontFamilyKind::Mono,
        7.8,
        2,
        AlignKind::Right,
        scol,
        0.86,
        false,
    );

    let (wrgb, wa) = well_fill(pal);
    let (rrgb, ra) = well_rim(pal);
    let gx = 16.0;
    let gy = 146.0;
    let gw = w - 32.0;
    let gh = (h - gy - 12.0).max(28.0);
    c.fill_rr(gx, gy, gw, gh, 6.0, wrgb, wa);
    c.stroke_rr(gx, gy, gw, gh, 6.0, rrgb, ra, 0.8);

    const BARS: usize = 24;
    let max_floor = if inst.param.eq_ignore_ascii_case("net") {
        10.0
    } else {
        100.0
    };
    let peak = pts.iter().copied().fold(max_floor, f32::max).max(1.0);
    let pad = 4.0;
    let step = (gw - pad * 2.0) / (BARS as f32);
    let bw = (step * 0.66).clamp(3.0, 10.0);
    let inner_h = (gh - 8.0).max(10.0);
    let base_y = gy + gh - 4.0;
    let start_pad = BARS.saturating_sub(pts.len());
    let slice = if pts.len() > BARS {
        &pts[pts.len() - BARS..]
    } else {
        &pts[..]
    };

    for col in 0..BARS {
        let bx = gx + pad + (col as f32) * step + (step - bw) * 0.5;
        let val = if col >= start_pad {
            slice[col - start_pad]
        } else {
            0.0
        };
        let norm = (val / peak).clamp(0.0, 1.0);
        let bh = (norm * inner_h).max(2.0);
        c.fill_rr(
            bx,
            base_y - bh,
            bw,
            bh,
            1.2,
            scol,
            if col == BARS - 1 {
                0.96
            } else {
                (0.26 + norm * 0.64).clamp(0.24, 0.90)
            },
        );
    }
}

fn render_process_monitor(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
    hits: &mut Vec<HitZone>,
) {
    draw_surface(c, inst, w, h, 14.0, data);
    let sort_ram = inst.param.trim().eq_ignore_ascii_case("ram");
    let sort_lbl = if sort_ram { "SORT: RAM" } else { "SORT: CPU" };
    let sort_hov = pt_in_rect(data.hover_pt, w - 92.0, 4.0, 84.0, 26.0);
    draw_widget_header(c, w, "PROCESSES", sort_lbl, pal, sort_hov);
    hits.push(HitZone::new(w - 92.0, 4.0, 84.0, 26.0, WidgetAction::ProcToggleSort));

    if data.processes.is_empty() {
        c.draw_text(
            "Sampling processes…",
            16.0,
            40.0,
            w - 32.0,
            h - 56.0,
            FontFamilyKind::Mono,
            9.5,
            1,
            AlignKind::Center,
            pal.sub_ink,
            0.55,
            false,
        );
        return;
    }

    let show = data.processes.len().min(4);
    let row_h = ((h - 42.0) / (show as f32)).min(34.0);
    let scol = signal_col(pal);
    let max_ram = data
        .processes
        .iter()
        .map(|p| p.ram_mb)
        .max()
        .unwrap_or(512)
        .max(64) as f32;
    for (idx, p) in data.processes.iter().take(show).enumerate() {
        let ry = 35.0 + (idx as f32) * row_h;
        if idx > 0 {
            c.line(16.0, ry, w - 16.0, ry, pal.ink, 0.08, 0.75);
        }
        c.draw_text(
            &p.name,
            16.0,
            ry + 2.0,
            w - 134.0,
            row_h - 6.0,
            FontFamilyKind::Ui,
            10.5,
            2,
            AlignKind::Left,
            pal.ink,
            0.92,
            pal.halo,
        );
        c.draw_text(
            &format!("{:.1}%", p.cpu_pct),
            w - 118.0,
            ry + 2.0,
            50.0,
            row_h - 6.0,
            FontFamilyKind::Mono,
            9.0,
            1,
            AlignKind::Right,
            if sort_ram { pal.sub_ink } else { pal.ink },
            if sort_ram { 0.65 } else { 0.94 },
            false,
        );
        c.draw_text(
            &format!("{}M", p.ram_mb),
            w - 66.0,
            ry + 2.0,
            50.0,
            row_h - 6.0,
            FontFamilyKind::Mono,
            9.0,
            1,
            AlignKind::Right,
            if sort_ram { pal.ink } else { pal.sub_ink },
            if sort_ram { 0.94 } else { 0.65 },
            false,
        );
        let frac = if sort_ram {
            (p.ram_mb as f32 / max_ram).clamp(0.02, 1.0)
        } else {
            (p.cpu_pct / 50.0).clamp(0.02, 1.0)
        };
        c.fill_rr(
            16.0,
            ry + row_h - 3.0,
            (w - 32.0) * frac,
            1.3,
            0.5,
            scol,
            0.65,
        );
    }
}

fn render_github_heatmap(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
    hits: &mut Vec<HitZone>,
) {
    draw_surface(c, inst, w, h, 14.0, data);
    let user = krack_core::widgets::normalize_github_username(&inst.param);
    let is_catalog_sample =
        inst.uid.starts_with("prev_") && user.is_empty() && !data.github_cells.is_empty();
    let (title, badge) = if is_catalog_sample {
        ("GITHUB".to_string(), "CONNECT")
    } else if user.is_empty() {
        ("GITHUB PROFILE".to_string(), "SETUP")
    } else {
        (
            format!("@{}", user.to_ascii_uppercase()),
            if data.github_cells.is_empty() {
                "SYNC"
            } else {
                "REFRESH"
            },
        )
    };
    let ref_hov = pt_in_rect(data.hover_pt, w - 78.0, 4.0, 70.0, 26.0);
    draw_widget_header(c, w, &title, badge, pal, ref_hov);
    hits.push(HitZone::new(w - 78.0, 4.0, 70.0, 26.0, WidgetAction::GithubRefresh));

    let cols = 26usize;
    let rows = 7usize;
    let cell = 7.4;
    let gap = 2.6;
    let grid_w = (cols as f32) * cell + ((cols - 1) as f32) * gap;
    let ox = (w - grid_w) * 0.5;
    let oy = 40.0;
    let need = cols * rows;
    let show_grid_data = !user.is_empty() || is_catalog_sample;
    let start_idx = data.github_cells.len().saturating_sub(need);
    let slice = if show_grid_data {
        &data.github_cells[start_idx..]
    } else {
        &[]
    };
    let alphas = [0.07f32, 0.24, 0.46, 0.72, 0.96];
    let scol = signal_col(pal);

    for col in 0..cols {
        for row in 0..rows {
            let idx = col * rows + row;
            let lvl = slice.get(idx).copied().unwrap_or(0).min(4) as usize;
            let cx = ox + (col as f32) * (cell + gap);
            let cy = oy + (row as f32) * (cell + gap);
            c.fill_rr(cx, cy, cell, cell, 1.2, scol, alphas[lvl]);
        }
    }
    if user.is_empty() && !is_catalog_sample {
        c.fill_rr(ox + 18.0, oy + 20.0, grid_w - 36.0, 28.0, 7.0, 0x0D0D0F, 0.86);
        c.stroke_rr(ox + 18.0, oy + 20.0, grid_w - 36.0, 28.0, 7.0, pal.ink, 0.24, 1.0);
        c.draw_text(
            "Enter GitHub username in Widgets -> Configure",
            ox + 20.0,
            oy + 27.0,
            grid_w - 40.0,
            14.0,
            FontFamilyKind::Ui,
            7.8,
            1,
            AlignKind::Center,
            pal.ink,
            0.88,
            false,
        );
    }
    let lx = w - 16.0 - 5.0 * 9.0;
    c.draw_text(
        "LESS",
        lx - 32.0,
        h - 20.0,
        28.0,
        12.0,
        FontFamilyKind::Mono,
        6.8,
        1,
        AlignKind::Right,
        pal.sub_ink,
        0.58,
        false,
    );
    for (i, &a) in alphas.iter().enumerate() {
        c.fill_rr(lx + (i as f32) * 8.5, h - 17.5, 6.0, 6.0, 1.0, scol, a);
    }
    let days_label = if user.is_empty() && !is_catalog_sample {
        "NOT CONNECTED".to_string()
    } else {
        format!("{} DAYS", slice.len())
    };
    c.draw_text(
        &days_label,
        16.0,
        h - 20.0,
        100.0,
        12.0,
        FontFamilyKind::Mono,
        6.8,
        1,
        AlignKind::Left,
        pal.sub_ink,
        0.52,
        false,
    );
}

fn render_cpu_core_grid(
    c: &mut PremulWidgetCanvas,
    inst: &WidgetInstance,
    w: f32,
    h: f32,
    data: &WidgetRenderData<'_>,
    pal: &Palette,
) {
    draw_surface(c, inst, w, h, 14.0, data);
    let cores = data.cpu_cores;
    let avg = if cores.is_empty() {
        data.sample.cpu_pct
    } else {
        cores.iter().sum::<f32>() / (cores.len() as f32)
    };
    let title = if inst.param.trim().is_empty() {
        "CORES"
    } else {
        inst.param.trim()
    };
    let right_txt = if data.sample.cpu_ghz > 0.05 {
        format!("{:.2}GHz · {}T · {avg:.0}%", data.sample.cpu_ghz, cores.len())
    } else {
        format!("{}T · {avg:.0}%", cores.len())
    };
    draw_widget_header(c, w, title, &right_txt, pal, false);
    if cores.is_empty() {
        c.draw_text(
            "Sampling cores…",
            16.0,
            40.0,
            w - 32.0,
            h - 56.0,
            FontFamilyKind::Mono,
            9.5,
            1,
            AlignKind::Center,
            pal.sub_ink,
            0.55,
            false,
        );
        return;
    }

    let scol = signal_col(pal);
    let inner_w = w - 32.0;
    let rows = if cores.len() > 16 { 2usize } else { 1usize };
    let per_row = cores.len().div_ceil(rows);
    let row_gap = 12.0;
    let bar_zone_h =
        ((h - 46.0 - if rows == 2 { row_gap } else { 0.0 }) / (rows as f32)).max(24.0);

    for r in 0..rows {
        let slice_start = r * per_row;
        let slice_end = (slice_start + per_row).min(cores.len());
        let cnt = slice_end - slice_start;
        if cnt == 0 {
            continue;
        }
        let step = inner_w / (cnt as f32);
        let bw = (step * 0.64).clamp(3.0, 14.0);
        let base_y = 38.0 + (r as f32) * (bar_zone_h + row_gap) + bar_zone_h;
        c.line(16.0, base_y, w - 16.0, base_y, pal.ink, 0.14, 0.75);
        for (i, &pct) in cores[slice_start..slice_end].iter().enumerate() {
            let bx = 16.0 + (i as f32) * step + (step - bw) * 0.5;
            c.fill_rr(bx, base_y - bar_zone_h, bw, bar_zone_h - 1.0, 1.0, pal.ink, 0.07);
            let bh = ((pct.clamp(2.0, 100.0) / 100.0) * (bar_zone_h - 1.0)).max(2.0);
            c.fill_rr(
                bx,
                base_y - bh,
                bw,
                bh,
                1.0,
                scol,
                (0.32 + (pct / 100.0) * 0.66).clamp(0.30, 0.98),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widget_providers::{HardwareSpecs, SparklineHistory};
    use krack_core::telemetry::DriveSpaceSample;

    #[test]
    fn stats_bars_and_curated_widgets_render_without_panics() {
        let mut canvas = PremulWidgetCanvas::new();
        let mut sample = TelemetrySample::default();
        sample.cpu_pct = 38.0;
        sample.cpu_ghz = 4.25;
        sample.ram_pct = 62.0;
        sample.ram_used_bytes = 20 * 1024 * 1024 * 1024;
        sample.ram_total_bytes = 32 * 1024 * 1024 * 1024;
        sample.gpu_available = true;
        sample.gpu_pct = 29.0;
        sample.ssd_available = true;
        sample.ssd_active_pct = 18.0;
        sample.ssd_read_bps = 4_200_000.0;
        sample.net_down_bps = 12_500_000.0;
        sample.net_up_bps = 1_400_000.0;
        sample.ssd_drives = vec![DriveSpaceSample {
            letter: 'C',
            free_bytes: 400_000_000_000,
            total_bytes: 1_000_000_000_000,
        }];

        let mut spark = SparklineHistory::default();
        for i in 0..20 {
            spark.cpu.push_back(20.0 + (i as f32) * 2.5);
            spark.gpu.push_back(15.0 + (i as f32) * 1.5);
            spark.ram.push_back(60.0);
        }
        let hw = HardwareSpecs::default();
        let net = NetAdapterInfo::default();
        let gh = [0u8, 1, 2, 3, 4].repeat(37);
        let cores = [25.0, 42.0, 18.0, 64.0, 31.0, 19.0, 52.0, 29.0];

        let data = WidgetRenderData {
            year: 2026,
            month: 12,
            day: 30,
            dow: 3,
            hour24: 15,
            minute: 12,
            second: 8,
            utc_hour: 9,
            utc_minute: 42,
            sample: &sample,
            sparkline: &spark,
            hw_specs: &hw,
            uptime_secs: 3600,
            net_info: &net,
            ping_ms: Some(14),
            drives: &[],
            media: None,
            weather: None,
            light_theme: false,
            wallpaper_is_light: false,
            is_hovered: false,
            is_dragging: false,
            effective_locked: true,
            hover_pt: None,
            processes: &[],
            github_cells: &gh,
            cpu_cores: &cores,
            scale_hud_pct: None,
        };

        let entry = krack_core::widgets::find_catalog("stats_bars").expect("stats_bars");
        let inst = WidgetInstance::from_catalog(entry, "sb_test".into(), 0, 0);
        let dib = WidgetDib::new(entry.default_w as i32, entry.default_h as i32).expect("dib");
        assert!(canvas.begin(&dib, 1.0));
        let hits = render_widget(&mut canvas, &inst, f32::from(entry.default_w), f32::from(entry.default_h), &data);
        canvas.end();
        assert!(!hits.is_empty());
        let bgra = dib.copy_bgra();
        let lit = bgra.chunks_exact(4).filter(|px| px[3] > 20).count();
        assert!(lit > 1000);
    }
}
