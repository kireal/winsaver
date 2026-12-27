//! Direct3D 11 renderer. The immediate context is owned by the window thread.
//! No pixel readback, offscreen textures or full-screen effects in the saver.
use crate::Stroke;
#[cfg(test)]
mod tests;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
    },
    core::{Interface, Result, s},
};

const FORMAT: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;
const SAMPLES: DXGI_SAMPLE_DESC = DXGI_SAMPLE_DESC {
    Count: 1,
    Quality: 0,
};
const CAPACITY: usize = 16384;
const VS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/strokes.vs"));
const PS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/strokes.ps"));

pub struct Renderer {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    layout: ID3D11InputLayout,
    vertices: ID3D11Buffer,
    constants: ID3D11Buffer,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    pub software: bool,
}

pub struct Target {
    texture: ID3D11Texture2D,
    view: ID3D11RenderTargetView,
    pub width: u32,
    pub height: u32,
}

pub struct Surface {
    chain: IDXGISwapChain1,
    target: Option<Target>,
}

#[derive(Clone, Copy)]
pub struct View {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Target {
    pub fn full(&self) -> View {
        View {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
        }
    }

    pub fn dxgi(&self) -> Result<IDXGISurface> {
        self.texture.cast()
    }
}

impl Renderer {
    pub fn new() -> Result<Self> {
        Self::with_driver(D3D_DRIVER_TYPE_HARDWARE)
            .or_else(|_| Self::with_driver(D3D_DRIVER_TYPE_WARP))
    }

    fn with_driver(driver: D3D_DRIVER_TYPE) -> Result<Self> {
        unsafe {
            let mut device = None;
            let mut context = None;
            D3D11CreateDevice(
                None,
                driver,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[
                    D3D_FEATURE_LEVEL_11_0,
                    D3D_FEATURE_LEVEL_10_1,
                    D3D_FEATURE_LEVEL_10_0,
                ]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let device = device.unwrap();
            let context = context.unwrap();

            let mut vs = None;
            let mut ps = None;
            device.CreateVertexShader(VS, None, Some(&mut vs))?;
            device.CreatePixelShader(PS, None, Some(&mut ps))?;
            let element = |name, format, offset| D3D11_INPUT_ELEMENT_DESC {
                SemanticName: name,
                Format: format,
                AlignedByteOffset: offset,
                InputSlotClass: D3D11_INPUT_PER_INSTANCE_DATA,
                InstanceDataStepRate: 1,
                ..Default::default()
            };
            let mut layout = None;
            device.CreateInputLayout(
                &[
                    element(s!("POSITION"), DXGI_FORMAT_R32G32B32A32_FLOAT, 0),
                    element(s!("TEXCOORD"), DXGI_FORMAT_R32G32_FLOAT, 16),
                    element(s!("COLOR"), DXGI_FORMAT_R8G8B8A8_UNORM, 24),
                ],
                VS,
                Some(&mut layout),
            )?;

            let buffer = |bytes, bind: D3D11_BIND_FLAG| -> Result<ID3D11Buffer> {
                let mut result = None;
                device.CreateBuffer(
                    &D3D11_BUFFER_DESC {
                        Usage: D3D11_USAGE_DYNAMIC,
                        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                        ByteWidth: bytes,
                        BindFlags: bind.0 as u32,
                        ..Default::default()
                    },
                    None,
                    Some(&mut result),
                )?;
                Ok(result.unwrap())
            };
            let vertices = buffer(
                (CAPACITY * size_of::<Stroke>()) as u32,
                D3D11_BIND_VERTEX_BUFFER,
            )?;
            let constants = buffer(16, D3D11_BIND_CONSTANT_BUFFER)?;

            // Per-channel maximum makes overlapping strands luminous without
            // letting an arbitrary number of crossings exceed the SDR ceiling.
            let mut blend = None;
            let mut desc = D3D11_BLEND_DESC::default();
            desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_ONE,
                BlendOp: D3D11_BLEND_OP_MAX,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_ZERO,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            device.CreateBlendState(&desc, Some(&mut blend))?;
            let mut raster = None;
            device.CreateRasterizerState(
                &D3D11_RASTERIZER_DESC {
                    FillMode: D3D11_FILL_SOLID,
                    CullMode: D3D11_CULL_NONE,
                    DepthClipEnable: true.into(),
                    ..Default::default()
                },
                Some(&mut raster),
            )?;
            Ok(Self {
                device,
                context,
                vertices,
                constants,
                vs: vs.unwrap(),
                ps: ps.unwrap(),
                layout: layout.unwrap(),
                blend: blend.unwrap(),
                raster: raster.unwrap(),
                software: driver == D3D_DRIVER_TYPE_WARP,
            })
        }
    }

    pub fn adapter_name(&self) -> Result<String> {
        unsafe {
            let info = self.device.cast::<IDXGIDevice>()?.GetAdapter()?.GetDesc()?;
            Ok(String::from_utf16_lossy(&info.Description)
                .trim_end_matches('\0')
                .to_string())
        }
    }

    fn target(&self, texture: ID3D11Texture2D) -> Result<Target> {
        unsafe {
            let mut view = None;
            self.device
                .CreateRenderTargetView(&texture, None, Some(&mut view))?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            texture.GetDesc(&mut desc);
            Ok(Target {
                texture,
                view: view.unwrap(),
                width: desc.Width,
                height: desc.Height,
            })
        }
    }

    pub fn offscreen(&self, width: u32, height: u32) -> Result<Target> {
        unsafe {
            let mut texture = None;
            self.device.CreateTexture2D(
                &D3D11_TEXTURE2D_DESC {
                    Width: width,
                    Height: height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: FORMAT,
                    SampleDesc: SAMPLES,
                    BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut texture),
            )?;
            self.target(texture.unwrap())
        }
    }

    /// Create a double-buffered, windowed flip chain. The caller owns the HWND
    /// and is responsible for dropping the surface before destroying the window.
    pub fn surface(&self, hwnd: HWND, width: u32, height: u32) -> Result<Surface> {
        unsafe {
            let factory: IDXGIFactory2 = self
                .device
                .cast::<IDXGIDevice>()?
                .GetAdapter()?
                .GetParent()?;
            let chain = factory.CreateSwapChainForHwnd(
                &self.device,
                hwnd,
                &DXGI_SWAP_CHAIN_DESC1 {
                    Width: width,
                    Height: height,
                    Format: FORMAT,
                    SampleDesc: SAMPLES,
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                    Scaling: DXGI_SCALING_STRETCH,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    ..Default::default()
                },
                None,
                None,
            )?;
            factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER)?;
            let target = Some(self.target(chain.GetBuffer(0)?)?);
            Ok(Surface { chain, target })
        }
    }

    pub fn clear(&self, target: &Target) {
        unsafe {
            self.context
                .ClearRenderTargetView(&target.view, &[0., 0., 0., 1.])
        };
    }

    /// Restore an equally sized, cached background in the gallery.
    pub fn copy(&self, target: &Target, source: &Target) {
        assert_eq!((target.width, target.height), (source.width, source.height));
        unsafe {
            self.context.CopyResource(&target.texture, &source.texture);
        }
    }

    /// Draw to a sub-rectangle. Stroke positions are relative to the rectangle.
    pub fn draw(
        &self,
        target: &Target,
        area: View,
        strokes: &[Stroke],
        brightness: f32,
    ) -> Result<()> {
        if strokes.is_empty() || area.width == 0 || area.height == 0 || brightness <= 0. {
            return Ok(());
        }
        let (w, h) = (area.width as f32, area.height as f32);
        let constants = [2. / w, -2. / h, brightness.min(1.), 0.];
        let ctx = &self.context;
        unsafe {
            self.upload(&self.constants, &constants)?;
            ctx.OMSetRenderTargets(Some(&[Some(target.view.clone())]), None);
            ctx.OMSetBlendState(&self.blend, None, u32::MAX);
            ctx.RSSetState(&self.raster);
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: area.x as f32,
                TopLeftY: area.y as f32,
                Width: w,
                Height: h,
                MinDepth: 0.,
                MaxDepth: 1.,
            }]));
            ctx.VSSetShader(&self.vs, None);
            ctx.PSSetShader(&self.ps, None);
            ctx.VSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            ctx.IASetInputLayout(&self.layout);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            let stride = size_of::<Stroke>() as u32;
            ctx.IASetVertexBuffers(
                0,
                1,
                Some(&Some(self.vertices.clone())),
                Some(&stride),
                Some(&0),
            );
            for chunk in strokes.chunks(CAPACITY) {
                self.upload(&self.vertices, chunk)?;
                ctx.DrawInstanced(4, chunk.len() as u32, 0, 0);
            }
            ctx.OMSetRenderTargets(None, None);
        }
        Ok(())
    }

    // SAFETY: private callers pass only packed POD data and respect the buffer capacity.
    unsafe fn upload<T>(&self, buffer: &ID3D11Buffer, data: &[T]) -> Result<()> {
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe {
            self.context
                .Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut map))?;
            std::ptr::copy_nonoverlapping(data.as_ptr(), map.pData.cast(), data.len());
            self.context.Unmap(buffer, 0);
        }
        Ok(())
    }

    /// Staging textures are reserved for the separate frame inspection tool.
    pub fn reader(&self, target: &Target) -> Result<Reader> {
        unsafe {
            let mut staging = None;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            target.texture.GetDesc(&mut desc);
            desc.BindFlags = 0;
            desc.Usage = D3D11_USAGE_STAGING;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            self.device
                .CreateTexture2D(&desc, None, Some(&mut staging))?;
            Ok(Reader {
                context: self.context.clone(),
                staging: staging.unwrap(),
                source: target.texture.clone(),
                width: desc.Width as usize,
                height: desc.Height as usize,
                data: vec![0; desc.Width as usize * desc.Height as usize * 4],
            })
        }
    }
}

impl Surface {
    pub fn target(&self) -> &Target {
        self.target
            .as_ref()
            .expect("surface must be recreated after failed resize")
    }

    pub fn resize(&mut self, renderer: &Renderer, width: u32, height: u32) -> Result<()> {
        unsafe {
            self.target = None;
            self.chain.ResizeBuffers(
                0,
                width,
                height,
                DXGI_FORMAT_UNKNOWN,
                DXGI_SWAP_CHAIN_FLAG(0),
            )?;
            self.target = Some(renderer.target(self.chain.GetBuffer(0)?)?);
        }
        Ok(())
    }

    pub fn present(&self) -> Result<()> {
        unsafe { self.chain.Present(1, DXGI_PRESENT(0)).ok() }
    }
}

pub struct Reader {
    context: ID3D11DeviceContext,
    source: ID3D11Texture2D,
    staging: ID3D11Texture2D,
    width: usize,
    height: usize,
    data: Vec<u8>,
}

impl Reader {
    /// Copy one image into a reusable, packed BGRA8 buffer in top-down order.
    pub fn read(&mut self) -> Result<&[u8]> {
        unsafe {
            self.context.CopyResource(&self.staging, &self.source);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            for y in 0..self.height {
                std::ptr::copy_nonoverlapping(
                    map.pData.cast::<u8>().add(y * map.RowPitch as usize),
                    self.data.as_mut_ptr().add(y * self.width * 4),
                    self.width * 4,
                );
            }
            self.context.Unmap(&self.staging, 0);
        }
        Ok(&self.data)
    }
}
