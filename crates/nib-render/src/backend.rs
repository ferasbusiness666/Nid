//! Direct2D / DirectWrite backend (Windows only).
//!
//! Phase 0: an `ID2D1HwndRenderTarget` bound to the main window plus one
//! hardcoded, multi-styled `IDWriteTextLayout` proving the text pipeline.
//! The HWND render target is the simplest correct bootstrap; if later phases
//! need finer presentation control (flip-model swapchain via
//! `ID2D1DeviceContext`) the upgrade is contained inside this module.

use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, HWND};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D_SIZE_U};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, ID2D1Factory,
    ID2D1HwndRenderTarget, ID2D1SolidColorBrush,
};
use windows_numerics::Vector2;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_ITALIC,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_RANGE, DWriteCreateFactory, IDWriteFactory,
    IDWriteTextLayout,
};
use windows::core::{Result, w};

use crate::utf16_range;

const BG: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.114, g: 0.118, b: 0.137, a: 1.0 }; // #1D1E23
const FG: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.906, g: 0.910, b: 0.925, a: 1.0 }; // #E7E8EC
const ACCENT: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.478, g: 0.525, b: 0.965, a: 1.0 }; // #7A86F6

/// Page margin around the demo text, in DIPs.
const MARGIN: f32 = 48.0;

const DEMO_TEXT: &str = "Nib\nDirect2D and DirectWrite are online.\n\nThis one layout carries mixed styles — a larger semibold accent title, bold, italic, and accent color — the same per-range mechanism document runs will use from Phase 1 on.";

pub struct Renderer {
    hwnd: HWND,
    d2d: ID2D1Factory,
    // Held for later phases (font enumeration, layout creation per document);
    // Phase 0 only uses it once to build the demo layout.
    _dwrite: IDWriteFactory,
    demo: DemoScene,
    /// Pixel size of the target surface (client area).
    size_px: (u32, u32),
    /// Current monitor DPI; 96 == 100 %.
    dpi: f32,
    target: Option<TargetResources>,
}

/// Everything whose lifetime is tied to one `ID2D1HwndRenderTarget`.
/// Dropped wholesale and rebuilt when Direct2D reports a lost device
/// (`D2DERR_RECREATE_TARGET`).
struct TargetResources {
    target: ID2D1HwndRenderTarget,
    fg: ID2D1SolidColorBrush,
}

/// The Phase 0 hardcoded styled string. Device-independent: the layout
/// survives render-target loss; only its accent-color drawing effects need
/// re-binding to fresh brushes (see `ensure_target`).
struct DemoScene {
    layout: IDWriteTextLayout,
    accent_ranges: Vec<DWRITE_TEXT_RANGE>,
}

impl DemoScene {
    fn new(dwrite: &IDWriteFactory) -> Result<Self> {
        unsafe {
            let format = dwrite.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                22.0,
                w!("en-us"),
            )?;

            let text_utf16: Vec<u16> = DEMO_TEXT.encode_utf16().collect();
            let layout = dwrite.CreateTextLayout(&text_utf16, &format, 1024.0, 768.0)?;

            let range = |needle: &str| -> DWRITE_TEXT_RANGE {
                let (start, len) = utf16_range(DEMO_TEXT, needle)
                    .expect("demo style target must exist in DEMO_TEXT");
                DWRITE_TEXT_RANGE { startPosition: start, length: len }
            };

            let title = range("Nib");
            layout.SetFontSize(44.0, title)?;
            layout.SetFontWeight(DWRITE_FONT_WEIGHT_SEMI_BOLD, title)?;
            layout.SetFontWeight(DWRITE_FONT_WEIGHT_BOLD, range("bold"))?;
            layout.SetFontStyle(DWRITE_FONT_STYLE_ITALIC, range("italic"))?;

            Ok(Self {
                layout,
                accent_ranges: vec![title, range("accent color")],
            })
        }
    }
}

impl Renderer {
    pub fn new(hwnd: HWND, dpi: f32, width_px: u32, height_px: u32) -> Result<Self> {
        let renderer = unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let demo = DemoScene::new(&dwrite)?;
            Self {
                hwnd,
                d2d,
                _dwrite: dwrite,
                demo,
                size_px: (width_px, height_px),
                dpi: if dpi > 0.0 { dpi } else { 96.0 },
                target: None,
            }
        };
        renderer.update_layout_box();
        Ok(renderer)
    }

    pub fn resize(&mut self, width_px: u32, height_px: u32) {
        if width_px == 0 || height_px == 0 {
            return; // minimized — keep the last surface, skip layout churn
        }
        self.size_px = (width_px, height_px);
        if let Some(res) = &self.target {
            let size = D2D_SIZE_U { width: width_px, height: height_px };
            if unsafe { res.target.Resize(&size) }.is_err() {
                self.target = None; // rebuild lazily on next render
            }
        }
        self.update_layout_box();
    }

    pub fn set_dpi(&mut self, dpi: f32) {
        if dpi <= 0.0 {
            return;
        }
        self.dpi = dpi;
        if let Some(res) = &self.target {
            unsafe { res.target.SetDpi(dpi, dpi) };
        }
        self.update_layout_box();
    }

    pub fn render(&mut self) -> Result<()> {
        if self.size_px.0 == 0 || self.size_px.1 == 0 {
            return Ok(());
        }
        self.ensure_target()?;
        let res = self.target.as_ref().expect("ensure_target populated target");
        unsafe {
            res.target.BeginDraw();
            res.target.Clear(Some(&BG));
            res.target.DrawTextLayout(
                Vector2 { X: MARGIN, Y: MARGIN },
                &self.demo.layout,
                &res.fg,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            );
            match res.target.EndDraw(None, None) {
                Ok(()) => Ok(()),
                Err(e) if e.code() == D2DERR_RECREATE_TARGET => {
                    // Device lost (driver reset, remote session change…):
                    // drop device resources, rebuild on the next WM_PAINT.
                    self.target = None;
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
    }

    fn ensure_target(&mut self) -> Result<()> {
        if self.target.is_some() {
            return Ok(());
        }
        unsafe {
            let props = D2D1_RENDER_TARGET_PROPERTIES::default();
            let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd: self.hwnd,
                pixelSize: D2D_SIZE_U { width: self.size_px.0, height: self.size_px.1 },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            let target = self.d2d.CreateHwndRenderTarget(&props, &hwnd_props)?;
            target.SetDpi(self.dpi, self.dpi);
            let fg = target.CreateSolidColorBrush(&FG, None)?;
            let accent = target.CreateSolidColorBrush(&ACCENT, None)?;
            // (Re-)bind color effects: brushes belong to exactly one render
            // target generation, so a fresh target needs fresh effects. The
            // layout keeps the brush alive via its own COM reference.
            for range in &self.demo.accent_ranges {
                self.demo.layout.SetDrawingEffect(&accent, *range)?;
            }
            self.target = Some(TargetResources { target, fg });
        }
        Ok(())
    }

    /// Keep the text layout's wrap box in sync with the client area,
    /// converting pixels to DIPs at the current DPI.
    fn update_layout_box(&self) {
        let to_dip = 96.0 / self.dpi;
        let w = (self.size_px.0 as f32 * to_dip - 2.0 * MARGIN).max(64.0);
        let h = (self.size_px.1 as f32 * to_dip - 2.0 * MARGIN).max(64.0);
        unsafe {
            let _ = self.demo.layout.SetMaxWidth(w);
            let _ = self.demo.layout.SetMaxHeight(h);
        }
    }
}
