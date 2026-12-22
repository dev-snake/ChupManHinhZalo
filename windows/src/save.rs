//! Ghép Ảnh kết quả bằng WIC, hộp thoại Lưu và ghi PNG (REQ-68, REQ-75..79, REQ-84, AD-7).

use crate::annot::{self, Ctx, Mark};
use crate::capture::Frozen;
use crate::geom::Rect;
use crate::output::{self, Image};
use crate::theme;
use windows::core::{Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{GENERIC_WRITE, HWND};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;

fn wic() -> Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

pub struct Scene<'a> {
    pub frozen: &'a Frozen,
    pub rect: Rect,
    pub marks: Vec<&'a Mark>,
    pub d2d: &'a ID2D1Factory,
    pub dw: &'a IDWriteFactory,
    pub text: &'a IDWriteTextFormat,
    pub block: f32,
    pub pad: f32,
}

/// Ảnh kết quả: phần ảnh đóng băng trong Vùng chọn cùng mọi Dấu vẽ (REQ-68).
pub fn render(s: &Scene) -> Result<Image> {
    let base = output::crop(s.frozen, &s.rect);
    if s.marks.is_empty() {
        return Ok(base);
    }
    unsafe {
        let factory = wic()?;
        let bmp = factory.CreateBitmap(
            base.w,
            base.h,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapCacheOnLoad,
        )?;
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let rt = s.d2d.CreateWicBitmapRenderTarget(&bmp, &props)?;
        let bprops = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_IGNORE,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        let src = rt.CreateBitmap(
            D2D_SIZE_U {
                width: base.w,
                height: base.h,
            },
            Some(base.bgra.as_ptr() as _),
            base.w * 4,
            &bprops,
        )?;
        rt.BeginDraw();
        let full = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: base.w as f32,
            bottom: base.h as f32,
        };
        rt.DrawBitmap(
            &src,
            Some(&full),
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            None,
        );
        let m = windows_numerics::Matrix3x2::translation(-s.rect.l as f32, -s.rect.t as f32);
        rt.SetTransform(&m);
        let ctx = Ctx {
            rt: &rt,
            d2d: s.d2d,
            dw: s.dw,
            text: s.text,
            block: s.block,
            pad: s.pad,
        };
        annot::draw_all(&ctx, &s.marks);
        rt.EndDraw(None, None)?;
        let lock = bmp.Lock(
            &WICRect {
                X: 0,
                Y: 0,
                Width: base.w as i32,
                Height: base.h as i32,
            },
            WICBitmapLockRead.0 as u32,
        )?;
        let stride = lock.GetStride()? as usize;
        let mut size = 0u32;
        let mut ptr = std::ptr::null_mut();
        lock.GetDataPointer(&mut size, &mut ptr)?;
        let data = std::slice::from_raw_parts(ptr, size as usize);
        let row = (base.w * 4) as usize;
        let mut bgra = Vec::with_capacity(row * base.h as usize);
        for y in 0..base.h as usize {
            bgra.extend_from_slice(&data[y * stride..y * stride + row]);
        }
        bgra.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
        Ok(Image {
            bgra,
            w: base.w,
            h: base.h,
        })
    }
}

/// Hộp thoại "Save as" ở Documents với tên `screenshot_<giây Unix>` (REQ-75, REQ-76). None khi Cancel.
pub fn ask_path(owner: HWND) -> Option<String> {
    unsafe {
        let dlg: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let name = HSTRING::from(theme::SAVE_FILTER);
        let spec = HSTRING::from("*.png");
        let types = [COMDLG_FILTERSPEC {
            pszName: PCWSTR(name.as_ptr()),
            pszSpec: PCWSTR(spec.as_ptr()),
        }];
        let _ = dlg.SetFileTypes(&types);
        let _ = dlg.SetDefaultExtension(&HSTRING::from("png"));
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = dlg.SetFileName(&HSTRING::from(theme::default_file_name(secs)));
        if let Ok(folder) =
            SHGetKnownFolderItem::<IShellItem>(&FOLDERID_Documents, KF_FLAG_DEFAULT, None)
        {
            let _ = dlg.SetFolder(&folder);
        }
        dlg.Show(Some(owner)).ok()?;
        let item = dlg.GetResult().ok()?;
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

/// Ghi PNG 24 bit, độ phân giải bằng DPI màn hình (REQ-77, AD-7).
pub fn write_png(path: &str, img: &Image, dpi: u32) -> Result<()> {
    unsafe {
        let factory = wic()?;
        let src = factory.CreateBitmapFromMemory(
            img.w,
            img.h,
            &GUID_WICPixelFormat32bppBGRA,
            img.w * 4,
            &img.bgra,
        )?;
        let conv = factory.CreateFormatConverter()?;
        conv.Initialize(
            &src,
            &GUID_WICPixelFormat24bppBGR,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromFilename(&HSTRING::from(path), GENERIC_WRITE.0)?;
        let enc = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        enc.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        enc.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or_else(windows::core::Error::empty)?;
        frame.Initialize(None)?;
        frame.SetSize(img.w, img.h)?;
        frame.SetResolution(dpi as f64, dpi as f64)?;
        let mut fmt = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut fmt)?;
        frame.WriteSource(&conv, std::ptr::null())?;
        frame.Commit()?;
        enc.Commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_name_uses_unix_seconds() {
        assert_eq!(
            crate::theme::default_file_name(1797780106),
            "screenshot_1797780106"
        );
        assert_eq!(
            crate::theme::save_failed("Access is denied"),
            "Không lưu được tệp: Access is denied."
        );
    }
}
