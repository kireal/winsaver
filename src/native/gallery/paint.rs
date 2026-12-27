//! Direct2D/DirectWrite resources are created only for the settings window.
use windows::{
    Win32::Graphics::{
        Direct2D::{Common::*, *},
        DirectWrite::*,
        Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
    },
    core::{Result, w},
};
use windows_numerics::Vector2;
use winsaver::gpu::{Target, View};

pub use windows::Win32::Graphics::DirectWrite::{
    DWRITE_TEXT_ALIGNMENT_CENTER as CENTER, DWRITE_TEXT_ALIGNMENT_LEADING as LEFT,
    DWRITE_TEXT_ALIGNMENT_TRAILING as RIGHT,
};

#[derive(Clone, Copy)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);

impl Rect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.0 && x < self.0 + self.2 && y >= self.1 && y < self.1 + self.3
    }

    pub fn inset(self, inset: f32) -> Self {
        Self(
            self.0 + inset,
            self.1 + inset,
            self.2 - inset * 2.,
            self.3 - inset * 2.,
        )
    }

    pub fn view(self, scale: f32) -> View {
        let px = |v: f32| (v * scale).round() as u32;
        View {
            x: px(self.0),
            y: px(self.1),
            width: px(self.2),
            height: px(self.3),
        }
    }

    fn shape(self, r: f32) -> D2D1_ROUNDED_RECT {
        D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: self.0,
                top: self.1,
                right: self.0 + self.2,
                bottom: self.1 + self.3,
            },
            radiusX: r,
            radiusY: r,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Font {
    Caption,
    Label,
    Body,
    Semibold,
    Section,
    Heading,
    Title,
}

pub struct Paint {
    rt: ID2D1RenderTarget,
    brush: ID2D1SolidColorBrush,
    fonts: [IDWriteTextFormat; 7],
}

impl Paint {
    pub fn new(target: &Target, scale: f32) -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let rt = factory.CreateDxgiSurfaceRenderTarget(
                &target.dxgi()?,
                &D2D1_RENDER_TARGET_PROPERTIES {
                    dpiX: scale * 96.,
                    dpiY: scale * 96.,
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_IGNORE,
                    },
                    ..Default::default()
                },
            )?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = rt.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let font = |size, semibold| -> Result<IDWriteTextFormat> {
                let weight = if semibold {
                    DWRITE_FONT_WEIGHT_SEMI_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                };
                let format = dwrite.CreateTextFormat(
                    w!("Segoe UI"),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    w!("en-us"),
                )?;
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                Ok(format)
            };
            let fonts = [
                font(12., true)?,
                font(13., true)?,
                font(14., false)?,
                font(14., true)?,
                font(17., true)?,
                font(22., true)?,
                font(29., true)?,
            ];
            Ok(Self { rt, brush, fonts })
        }
    }

    pub fn begin(&self) {
        unsafe {
            self.rt.BeginDraw();
        }
    }

    pub fn end(&self) -> Result<()> {
        unsafe { self.rt.EndDraw(None, None) }
    }

    fn color(&self, hex: u32) -> &ID2D1SolidColorBrush {
        let c = |n| (n & 255u32) as f32 / 255.;
        unsafe {
            self.brush.SetColor(&D2D1_COLOR_F {
                r: c(hex >> 16),
                g: c(hex >> 8),
                b: c(hex),
                a: 1.,
            });
        }
        &self.brush
    }

    pub fn fill(&self, rect: Rect, r: f32, color: u32) {
        unsafe {
            self.rt
                .FillRoundedRectangle(&rect.shape(r), self.color(color));
        }
    }

    pub fn border(&self, rect: Rect, r: f32, color: u32, width: f32) {
        unsafe {
            self.rt
                .DrawRoundedRectangle(&rect.shape(r), self.color(color), width, None);
        }
    }

    pub fn circle(&self, x: f32, y: f32, r: f32, color: u32) {
        unsafe {
            self.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2::new(x, y),
                    radiusX: r,
                    radiusY: r,
                },
                self.color(color),
            );
        }
    }

    pub fn line(&self, from: (f32, f32), to: (f32, f32), color: u32, width: f32) {
        unsafe {
            self.rt.DrawLine(
                Vector2::new(from.0, from.1),
                Vector2::new(to.0, to.1),
                self.color(color),
                width,
                None,
            );
        }
    }

    pub fn text(
        &self,
        text: &str,
        area: Rect,
        font: Font,
        align: DWRITE_TEXT_ALIGNMENT,
        color: u32,
    ) {
        let format = &self.fonts[font as usize];
        unsafe {
            let _ = format.SetTextAlignment(align);
            self.rt.DrawText(
                &text.encode_utf16().collect::<Vec<_>>(),
                format,
                &area.shape(0.).rect,
                self.color(color),
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}
