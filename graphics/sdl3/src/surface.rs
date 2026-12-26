#![allow(missing_docs)]
//! Safe SDL3 surface wrapper.

use crate::error::{get_error, Error};
use crate::iostream::IOStream;
use crate::pixels::{Palette, PixelFormat, PixelMasks};
use crate::rect::Rect;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::path::Path;

type RawSurface = crate::sdl3_surface::Surface;

/// A borrowed or view reference to an SDL surface.
pub struct SurfaceRef {
    _raw: (),
}

impl AsRef<SurfaceRef> for SurfaceRef {
    fn as_ref(&self) -> &SurfaceRef {
        return self;
    }
}

/// An owned SDL surface.
pub struct Surface<'a> {
    raw: *mut RawSurface,
    _marker: PhantomData<&'a mut ()>,
}

impl Drop for Surface<'_> {
    #[doc(alias = "SDL_DestroySurface")]
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe {
                crate::sdl3_surface::DestroySurface(self.raw);
            }
        }
        return;
    }
}

impl Deref for Surface<'_> {
    type Target = SurfaceRef;
    fn deref(&self) -> &SurfaceRef {
        return unsafe { &*(self.raw as *const () as *const SurfaceRef) };
    }
}

impl DerefMut for Surface<'_> {
    fn deref_mut(&mut self) -> &mut SurfaceRef {
        return unsafe { &mut *(self.raw as *mut () as *mut SurfaceRef) };
    }
}

impl AsRef<SurfaceRef> for Surface<'_> {
    fn as_ref(&self) -> &SurfaceRef {
        return unsafe { &*(self.raw as *const () as *const SurfaceRef) };
    }
}

impl AsMut<SurfaceRef> for Surface<'_> {
    fn as_mut(&mut self) -> &mut SurfaceRef {
        return unsafe { &mut *(self.raw as *mut () as *mut SurfaceRef) };
    }
}

impl<'a> Surface<'a> {
    /// Wraps a raw SDL surface pointer and takes ownership.
    ///
    /// # Safety
    /// `raw` must be a valid SDL_Surface pointer that can be destroyed.
    pub unsafe fn from_ll<'b>(raw: *mut RawSurface) -> Surface<'b> {
        return Surface {
            raw,
            _marker: PhantomData,
        };
    }

    /// Wraps a raw SDL surface pointer and takes ownership.
    ///
    /// # Safety
    /// `raw` must be a valid SDL_Surface pointer that can be destroyed.
    pub unsafe fn from_raw<'b>(raw: *mut RawSurface) -> Surface<'b> {
        return unsafe { Surface::from_ll(raw) };
    }

    /// Creates a new surface using a pixel format.
    #[doc(alias = "SDL_CreateSurface")]
    pub fn new(width: u32, height: u32, format: PixelFormat) -> Result<Surface<'static>, Error> {
        if width >= (1u32 << 31) || height >= (1u32 << 31) {
            return Err(Error("Image is too large.".to_owned()));
        }
        let raw = unsafe {
            crate::sdl3_surface::CreateSurface(width as i32, height as i32, format.into_raw())
        };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(unsafe { Surface::from_ll(raw) });
    }

    /// Creates a new surface using channel masks.
    #[doc(alias = "SDL_CreateSurface")]
    pub fn from_pixelmasks(
        width: u32,
        height: u32,
        masks: &PixelMasks,
    ) -> Result<Surface<'static>, Error> {
        let format = PixelFormat::from_masks(*masks);
        if format == PixelFormat::UNKNOWN && masks.bpp != 0 {
            let raw = unsafe {
                crate::sdl3_surface::CreateSurface(
                    width as i32,
                    height as i32,
                    crate::sdl3_pixels::GetPixelFormatForMasks(
                        masks.bpp as i32,
                        masks.rmask,
                        masks.gmask,
                        masks.bmask,
                        masks.amask,
                    ),
                )
            };
            if raw.is_null() {
                return Err(get_error());
            }
            return Ok(unsafe { Surface::from_ll(raw) });
        }
        return Surface::new(width, height, format);
    }

    /// Creates a surface from an existing mutable pixel buffer.
    #[doc(alias = "SDL_CreateSurfaceFrom")]
    pub fn from_data(
        data: &'a mut [u8],
        width: u32,
        height: u32,
        pitch: u32,
        format: PixelFormat,
    ) -> Result<Surface<'a>, Error> {
        if width >= (1u32 << 31) || height >= (1u32 << 31) {
            return Err(Error("Image is too large.".to_owned()));
        }
        if pitch >= (1u32 << 31) {
            return Err(Error("Pitch is too large.".to_owned()));
        }
        let raw = unsafe {
            crate::sdl3_surface::CreateSurfaceFrom(
                width as i32,
                height as i32,
                format.into_raw(),
                data.as_mut_ptr() as *mut crate::c_void,
                pitch as i32,
            )
        };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(unsafe { Surface::from_ll(raw) });
    }

    /// Creates a surface from a pixel buffer using channel masks.
    #[doc(alias = "SDL_CreateSurfaceFrom")]
    pub fn from_data_pixelmasks(
        data: &'a mut [u8],
        width: u32,
        height: u32,
        pitch: u32,
        masks: &PixelMasks,
    ) -> Result<Surface<'a>, Error> {
        let format = PixelFormat::from_masks(*masks);
        if format == PixelFormat::UNKNOWN && masks.bpp != 0 {
            if width >= (1u32 << 31) || height >= (1u32 << 31) {
                return Err(Error("Image is too large.".to_owned()));
            }
            if pitch >= (1u32 << 31) {
                return Err(Error("Pitch is too large.".to_owned()));
            }
            let raw = unsafe {
                crate::sdl3_surface::CreateSurfaceFrom(
                    width as i32,
                    height as i32,
                    crate::sdl3_pixels::GetPixelFormatForMasks(
                        masks.bpp as i32,
                        masks.rmask,
                        masks.gmask,
                        masks.bmask,
                        masks.amask,
                    ),
                    data.as_mut_ptr() as *mut crate::c_void,
                    pitch as i32,
                )
            };
            if raw.is_null() {
                return Err(get_error());
            }
            return Ok(unsafe { Surface::from_ll(raw) });
        }
        return Surface::from_data(data, width, height, pitch, format);
    }

    /// Returns the raw SDL surface pointer.
    pub fn raw(&self) -> *mut RawSurface {
        return self.raw;
    }

    /// Returns the surface width in pixels.
    pub fn width(&self) -> u32 {
        return self.as_ref().width();
    }

    /// Returns the surface height in pixels.
    pub fn height(&self) -> u32 {
        return self.as_ref().height();
    }

    /// Returns the surface pitch in bytes.
    pub fn pitch(&self) -> u32 {
        return self.as_ref().pitch();
    }

    /// Returns the surface dimensions.
    pub fn size(&self) -> (u32, u32) {
        return self.as_ref().size();
    }

    /// Returns the surface bounds as a rectangle.
    pub fn rect(&self) -> Rect {
        return self.as_ref().rect();
    }

    /// Returns the surface pixel format.
    pub fn pixel_format(&self) -> PixelFormat {
        return self.as_ref().pixel_format();
    }

    /// Alias for [`Surface::pixel_format`].
    pub fn pixel_format_enum(&self) -> PixelFormat {
        return self.pixel_format();
    }

    /// Locks the surface and exposes immutable pixel bytes.
    #[doc(alias = "SDL_LockSurface")]
    pub fn with_lock<R, F: FnOnce(&[u8]) -> R>(&self, f: F) -> R {
        return self.as_ref().with_lock(f);
    }

    /// Locks the surface and exposes mutable pixel bytes.
    #[doc(alias = "SDL_LockSurface")]
    pub fn with_lock_mut<R, F: FnOnce(&mut [u8]) -> R>(&mut self, f: F) -> R {
        return self.as_mut().with_lock_mut(f);
    }

    /// Returns true when the surface must be locked before accessing pixels.
    ///
    /// # Safety
    /// The surface pointer must be valid.
    pub unsafe fn must_lock(&self) -> bool {
        return self.as_ref().must_lock();
    }

    /// Loads a BMP image from a stream.
    #[doc(alias = "SDL_LoadBMP_IO")]
    pub fn load_bmp_rw(iostream: &mut IOStream) -> Result<Surface<'static>, Error> {
        let raw = unsafe { crate::sdl3_surface::LoadBMP_IO(iostream.raw(), false) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(unsafe { Surface::from_ll(raw) });
    }

    /// Loads a BMP image from a file path.
    pub fn load_bmp<P: AsRef<Path>>(path: P) -> Result<Surface<'static>, Error> {
        let mut file = match IOStream::from_file(path, "rb") {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Surface::load_bmp_rw(&mut file);
    }

    /// Loads a PNG image from a stream.
    #[doc(alias = "SDL_LoadPNG_IO")]
    pub fn load_png_io(iostream: &mut IOStream) -> Result<Surface<'static>, Error> {
        let raw = unsafe { crate::sdl3_surface::LoadPNG_IO(iostream.raw(), false) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(unsafe { Surface::from_ll(raw) });
    }

    /// Loads a PNG image from a file path.
    pub fn load_png<P: AsRef<Path>>(path: P) -> Result<Surface<'static>, Error> {
        let mut file = match IOStream::from_file(path, "rb") {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Surface::load_png_io(&mut file);
    }

    /// Loads a surface from a stream.
    #[doc(alias = "SDL_LoadSurface_IO")]
    pub fn load_surface_io(iostream: &mut IOStream) -> Result<Surface<'static>, Error> {
        let raw = unsafe { crate::sdl3_surface::LoadSurface_IO(iostream.raw(), false) };
        if raw.is_null() {
            return Err(get_error());
        }
        return Ok(unsafe { Surface::from_ll(raw) });
    }

    /// Loads a surface from a file path.
    pub fn load_surface<P: AsRef<Path>>(path: P) -> Result<Surface<'static>, Error> {
        let mut file = match IOStream::from_file(path, "rb") {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        return Surface::load_surface_io(&mut file);
    }

    /// Sets the surface palette.
    #[doc(alias = "SDL_SetSurfacePalette")]
    pub fn set_palette(&mut self, palette: &Palette) -> Result<(), Error> {
        let ok = unsafe { crate::sdl3_surface::SetSurfacePalette(self.raw, palette.raw()) };
        if !ok {
            return Err(get_error());
        }
        return Ok(());
    }

    /// Enables or disables RLE acceleration.
    #[allow(non_snake_case)]
    #[doc(alias = "SDL_SetSurfaceRLE")]
    pub fn enable_RLE(&mut self) {
        unsafe {
            crate::sdl3_surface::SetSurfaceRLE(self.raw, true);
        }
        return;
    }

    /// Disables RLE acceleration.
    #[allow(non_snake_case)]
    pub fn disable_RLE(&mut self) {
        unsafe {
            crate::sdl3_surface::SetSurfaceRLE(self.raw, false);
        }
        return;
    }
}

impl SurfaceRef {
    /// Views raw surface memory as a surface reference.
    ///
    /// # Safety
    /// `raw` must point to a valid SDL_Surface.
    pub unsafe fn from_ll<'a>(raw: *const RawSurface) -> &'a SurfaceRef {
        return unsafe { &*(raw as *const () as *const SurfaceRef) };
    }

    /// Views raw surface memory as a mutable surface reference.
    ///
    /// # Safety
    /// `raw` must point to a valid SDL_Surface.
    pub unsafe fn from_ll_mut<'a>(raw: *mut RawSurface) -> &'a mut SurfaceRef {
        return unsafe { &mut *(raw as *mut () as *mut SurfaceRef) };
    }

    /// Returns the raw SDL surface pointer.
    pub fn raw(&self) -> *mut RawSurface {
        return self as *const SurfaceRef as *mut SurfaceRef as *mut () as *mut RawSurface;
    }

    fn raw_ref(&self) -> &RawSurface {
        return unsafe { &*(self as *const SurfaceRef as *const () as *const RawSurface) };
    }

    pub fn width(&self) -> u32 {
        return self.raw_ref().w as u32;
    }

    pub fn height(&self) -> u32 {
        return self.raw_ref().h as u32;
    }

    pub fn pitch(&self) -> u32 {
        return self.raw_ref().pitch as u32;
    }

    pub fn size(&self) -> (u32, u32) {
        return (self.width(), self.height());
    }

    pub fn rect(&self) -> Rect {
        return Rect::new(0, 0, self.width(), self.height());
    }

    pub fn pixel_format(&self) -> PixelFormat {
        return PixelFormat::from_ll(self.raw_ref().format);
    }

    pub fn pixel_format_enum(&self) -> PixelFormat {
        return self.pixel_format();
    }

    #[doc(alias = "SDL_LockSurface")]
    pub fn with_lock<R, F: FnOnce(&[u8]) -> R>(&self, f: F) -> R {
        let raw = self.raw();
        let locked = unsafe { crate::sdl3_surface::LockSurface(raw) };
        if !locked {
            panic!("could not lock surface");
        }
        let raw_ref = self.raw_ref();
        let len = raw_ref.pitch as usize * raw_ref.h as usize;
        let pixels = unsafe { std::slice::from_raw_parts(raw_ref.pixels as *const u8, len) };
        let result = f(pixels);
        unsafe {
            crate::sdl3_surface::UnlockSurface(raw);
        }
        return result;
    }

    #[doc(alias = "SDL_LockSurface")]
    pub fn with_lock_mut<R, F: FnOnce(&mut [u8]) -> R>(&mut self, f: F) -> R {
        let raw = self.raw();
        let locked = unsafe { crate::sdl3_surface::LockSurface(raw) };
        if !locked {
            panic!("could not lock surface");
        }
        let raw_ref = self.raw_ref();
        let len = raw_ref.pitch as usize * raw_ref.h as usize;
        let pixels = unsafe { std::slice::from_raw_parts_mut(raw_ref.pixels as *mut u8, len) };
        let result = f(pixels);
        unsafe {
            crate::sdl3_surface::UnlockSurface(raw);
        }
        return result;
    }

    /// Returns the pixel buffer when no locking is required.
    ///
    /// # Safety
    /// The surface must remain alive and otherwise unmodified while the slice is used.
    pub unsafe fn without_lock(&self) -> Option<&[u8]> {
        if unsafe { self.must_lock() } {
            return None;
        }
        let raw_ref = self.raw_ref();
        if raw_ref.pixels.is_null() {
            return None;
        }
        let len = raw_ref.pitch as usize * raw_ref.h as usize;
        return Some(unsafe { std::slice::from_raw_parts(raw_ref.pixels as *const u8, len) });
    }

    /// Returns the mutable pixel buffer when no locking is required.
    ///
    /// # Safety
    /// The surface must remain alive and unexposed while the slice is used.
    pub unsafe fn without_lock_mut(&mut self) -> Option<&mut [u8]> {
        if unsafe { self.must_lock() } {
            return None;
        }
        let raw_ref = self.raw_ref();
        if raw_ref.pixels.is_null() {
            return None;
        }
        let len = raw_ref.pitch as usize * raw_ref.h as usize;
        return Some(unsafe { std::slice::from_raw_parts_mut(raw_ref.pixels as *mut u8, len) });
    }

    /// Returns true when the surface needs locking.
    ///
    /// # Safety
    /// The surface pointer must be valid.
    pub unsafe fn must_lock(&self) -> bool {
        return unsafe { crate::sdl3_surface::MUSTLOCK(self.raw()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_ref_reads_raw_fields() {
        let raw = RawSurface {
            flags: crate::sdl3_surface::SurfaceFlags(0),
            format: crate::sdl3_pixels::PixelFormat::ABGR8888,
            w: 64,
            h: 32,
            pitch: 256,
            pixels: core::ptr::null_mut(),
            refcount: 1,
            reserved: core::ptr::null_mut(),
        };
        let surface_ref = unsafe { SurfaceRef::from_ll(&raw as *const RawSurface) };
        assert_eq!(surface_ref.width(), 64, "surface width");
        assert_eq!(surface_ref.height(), 32, "surface height");
        assert_eq!(surface_ref.pitch(), 256, "surface pitch");
        assert_eq!(surface_ref.size(), (64, 32), "surface size");
        assert_eq!(
            surface_ref.pixel_format(),
            PixelFormat::RGBA32,
            "surface pixel format"
        );
        assert!(!unsafe { surface_ref.must_lock() }, "no lock needed");
        assert_eq!(surface_ref.rect(), Rect::new(0, 0, 64, 32), "surface rect");
    }
}
