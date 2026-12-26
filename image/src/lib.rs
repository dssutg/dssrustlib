//! # image
//! The crate carries image headers, option flags, error enums and pixel conversion/blending helpers. Codec crates in this workspace are standalone and inline the base types instead of depending on this crate.
//! Allocator arguments are replaced by owned `Vec` buffers, and pointer-returning pixel views return owned vectors.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::collapsible_if,
    clippy::field_reassign_with_default,
    clippy::large_enum_variant,
    clippy::len_zero,
    clippy::manual_div_ceil,
    clippy::manual_is_multiple_of,
    clippy::manual_range_contains,
    clippy::manual_swap,
    clippy::needless_late_init,
    clippy::needless_range_loop,
    clippy::needless_return,
    clippy::op_ref,
    clippy::ptr_arg,
    clippy::question_mark,
    clippy::redundant_field_names,
    clippy::redundant_pattern_matching,
    clippy::single_match,
    clippy::upper_case_acronyms
)]

mod base;

pub use base::*;

use std::sync::{Mutex, OnceLock};

/// A loader accepting an in-memory byte slice.
pub type Loader_Proc = fn(data: &[u8], options: Options) -> Result<Image, Error>;

/// A loader accepting a streaming context.
pub type Context_Loader_Proc =
    for<'a> fn(ctx: &mut Context<'a>, options: Options) -> Result<Image, Error>;

/// A destroyer called for an image created by a registered loader.
pub type Destroy_Proc = fn(img: &mut Image);

/// A byte-slice backed context matching the subset of `compress.Context` used by image loaders.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    /// The unread bytes remaining in the input.
    pub window: &'a [u8],
    ///
    pub original: &'a [u8],
    ///
    pub offset: usize,
}

/// Creates a memory context over a byte slice.
pub fn init_context_from_slice(data: &[u8]) -> Context<'_> {
    return Context {
        window: data,
        original: data,
        offset: 0,
    };
}

/// Releases any resources associated with a context.
pub fn destroy_context(_ctx: &mut Context<'_>) {
    return;
}

/// A registered loader set.
#[derive(Clone, Copy)]
struct Registry {
    loaders: [std::option::Option<Loader_Proc>; 24],
    context_loaders: [std::option::Option<Context_Loader_Proc>; 24],
    destroyers: [std::option::Option<Destroy_Proc>; 24],
}

impl Default for Registry {
    fn default() -> Self {
        return Registry {
            loaders: [None; 24],
            context_loaders: [None; 24],
            destroyers: [None; 24],
        };
    }
}

fn registry() -> &'static Mutex<Registry> {
    static CELL: OnceLock<Mutex<Registry>> = OnceLock::new();
    match CELL.get() {
        Some(value) => return value,
        None => {
            let fresh = Mutex::new(Registry::default());
            let result = CELL.set(fresh);
            match result {
                Ok(()) => {}
                Err(_) => {}
            }
            match CELL.get() {
                Some(value) => return value,
                None => panic!("image registry initialization failed"),
            }
        }
    }
}

fn which_index(kind: Which_File_Type) -> usize {
    return match kind {
        Which_File_Type::Unknown => 0,
        Which_File_Type::BMP => 1,
        Which_File_Type::BNG => 2,
        Which_File_Type::DjVu => 3,
        Which_File_Type::EXR => 4,
        Which_File_Type::FLIF => 5,
        Which_File_Type::GIF => 6,
        Which_File_Type::HDR => 7,
        Which_File_Type::ICNS => 8,
        Which_File_Type::JPEG => 9,
        Which_File_Type::JPEG_2000 => 10,
        Which_File_Type::JPEG_XL => 11,
        Which_File_Type::NetPBM => 12,
        Which_File_Type::PIC => 13,
        Which_File_Type::PNG => 14,
        Which_File_Type::PSD => 15,
        Which_File_Type::QOI => 16,
        Which_File_Type::SGI_RGB => 17,
        Which_File_Type::Sun_Rast => 18,
        Which_File_Type::TGA => 19,
        Which_File_Type::TIFF => 20,
        Which_File_Type::WebP => 21,
        Which_File_Type::XBM => 22,
    };
}

/// Registers a loader, destroyer and optional context loader for a format.
pub fn register(
    kind: Which_File_Type,
    loader: Loader_Proc,
    destroyer: Destroy_Proc,
    context_loader: std::option::Option<Context_Loader_Proc>,
) {
    let index = which_index(kind);
    let cell = registry();
    let mut guard = match cell.lock() {
        Ok(value) => value,
        Err(_) => panic!("image registry lock poisoned"),
    };
    match guard.loaders[index] {
        Some(_) => panic!("image loader already registered for this format"),
        None => {}
    }
    match guard.destroyers[index] {
        Some(_) => panic!("image destroyer already registered for this format"),
        None => {}
    }
    guard.loaders[index] = Some(loader);
    guard.context_loaders[index] = context_loader;
    guard.destroyers[index] = Some(destroyer);
    return;
}

fn check_loaders_registered(guard: &Registry) -> Error {
    let mut index = 0usize;
    while index < 24 {
        match guard.loaders[index] {
            Some(_) => return Error::Unsupported_Format,
            None => {}
        }
        index += 1;
    }
    panic!("image.load called when no image loaders are registered. Register a loader by first importing a subpackage, or with image.register");
}

fn lookup_loader(kind: Which_File_Type) -> Result<Loader_Proc, Error> {
    let index = which_index(kind);
    let cell = registry();
    let guard = match cell.lock() {
        Ok(value) => value,
        Err(_) => panic!("image registry lock poisoned"),
    };
    match guard.loaders[index] {
        Some(loader) => return Ok(loader),
        None => return Err(check_loaders_registered(&guard)),
    }
}

/// Loads an image from raw bytes using the registered loader for its format.
pub fn load_from_bytes(data: &[u8], options: Options) -> Result<Image, Error> {
    let kind = which_bytes(data);
    let loader = match lookup_loader(kind) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return loader(data, options);
}

/// Loads an image from a streaming context using the registered loader.
pub fn load_from_context(ctx: &mut Context<'_>, options: Options) -> Result<Image, Error> {
    let kind = which_bytes(ctx.window);
    let index = which_index(kind);
    let cell = registry();
    let (loader, context_loader) = {
        let guard = match cell.lock() {
            Ok(value) => value,
            Err(_) => panic!("image registry lock poisoned"),
        };
        match guard.loaders[index] {
            Some(loader) => (loader, guard.context_loaders[index]),
            None => return Err(check_loaders_registered(&guard)),
        }
    };
    match context_loader {
        Some(func) => return func(ctx, options),
        None => {}
    }
    let data = ctx.window;
    let original_length = ctx.original.len();
    ctx.window = &ctx.original[original_length..];
    ctx.offset = original_length;
    return loader(data, options);
}

/// Loads an image from a file using the registered loader for its format.
pub fn load_from_file(filename: &str, options: Options) -> Result<Image, Error> {
    let data = match std::fs::read(filename) {
        Ok(value) => value,
        Err(_) => return Err(Error::Unable_To_Read_File),
    };
    return load_from_bytes(&data, options);
}

/// Input source for the `load` overload group.
pub enum Load_Input<'a> {
    /// Load from an in-memory byte slice.
    Bytes(&'a [u8]),
    /// Load from a file path.
    File(&'a str),
    /// Load from a streaming context.
    Context(&'a mut Context<'a>),
}

/// Loads an image from a byte slice, file path or context.
pub fn load(input: Load_Input, options: Options) -> Result<Image, Error> {
    return match input {
        Load_Input::Bytes(data) => load_from_bytes(data, options),
        Load_Input::File(filename) => load_from_file(filename, options),
        Load_Input::Context(ctx) => load_from_context(ctx, options),
    };
}

/// Destroys an image, invoking its registered destroyer when present.
pub fn destroy(img: &mut Image) {
    let index = which_index(img.which);
    let cell = registry();
    let destroyer = {
        let guard = match cell.lock() {
            Ok(value) => value,
            Err(_) => panic!("image registry lock poisoned"),
        };
        guard.destroyers[index]
    };
    match destroyer {
        Some(func) => {
            func(img);
            return;
        }
        None => {
            img.pixels.clear();
            img.metadata = Image_Metadata::None;
            return;
        }
    }
}

/// Detects an image format from its leading bytes.
pub fn which_bytes(data: &[u8]) -> Which_File_Type {
    let mut header = [0u8; 128];
    let copy_len = if data.len() < 128 { data.len() } else { 128 };
    header[0..copy_len].copy_from_slice(&data[0..copy_len]);
    if &header[0..2] == b"BM" {
        return Which_File_Type::BMP;
    }
    if &header[0..7] == &BNG_Magic {
        return Which_File_Type::BNG;
    }
    if &header[0..8] == b"AT&TFORM" {
        if &header[12..16] == b"DJVU" || &header[12..16] == b"DJVM" {
            return Which_File_Type::DjVu;
        }
    }
    if &header[0..4] == &[0x76, 0x2f, 0x31, 0x01] {
        return Which_File_Type::EXR;
    }
    if &header[0..6] == b"GIF87a" || &header[0..6] == b"GIF89a" {
        return Which_File_Type::GIF;
    }
    if &header[6..10] == b"JFIF" || &header[6..10] == b"Exif" {
        return Which_File_Type::JPEG;
    }
    if &header[0..3] == &[0xff, 0xd8, 0xff] {
        let marker = header[3];
        if marker == 0xdb
            || marker == 0xee
            || marker == 0xe1
            || marker == 0xe0
            || marker == 0xfe
            || marker == 0xed
            || marker == 0xc0
            || marker == 0xc1
            || marker == 0xc2
            || marker == 0xc3
            || marker == 0xc4
            || marker == 0xdd
            || marker == 0xc9
            || marker == 0xca
            || marker == 0xcb
            || marker == 0xcc
            || marker == 0xde
        {
            return Which_File_Type::JPEG;
        }
        if &header[0..12]
            == &[
                0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10, 0x4a, 0x46, 0x49, 0x46, 0x00, 0x01,
            ]
        {
            return Which_File_Type::JPEG;
        }
    }
    if &header[0..4] == &[0xff, 0x4f, 0xff, 0x51]
        || &header[0..12]
            == &[
                0x00, 0x00, 0x00, 0x0c, 0x6a, 0x50, 0x20, 0x20, 0x0d, 0x0a, 0x87, 0x0a,
            ]
    {
        return Which_File_Type::JPEG_2000;
    }
    if &header[0..12]
        == &[
            0x00, 0x00, 0x00, 0x0c, 0x4a, 0x58, 0x4c, 0x20, 0x0d, 0x0a, 0x87, 0x0a,
        ]
    {
        return Which_File_Type::JPEG_XL;
    }
    if header[0] == b'P' {
        let third = header[2];
        if third == b' ' || third == b'\t' || third == b'\n' || third == b'\r' {
            let second = header[1];
            if second == b'1' || second == b'4' || second == b'2' || second == b'5' {
                return Which_File_Type::NetPBM;
            }
            if second == b'3'
                || second == b'6'
                || second == b'7'
                || second == b'F'
                || second == b'f'
            {
                return Which_File_Type::NetPBM;
            }
        }
    }
    if &header[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Which_File_Type::PNG;
    }
    if &header[0..4] == b"qoif" {
        return Which_File_Type::QOI;
    }
    if &header[0..2] == &[0x01, 0xda] {
        return Which_File_Type::SGI_RGB;
    }
    if &header[0..4] == &[0x59, 0xa6, 0x6a, 0x95] {
        return Which_File_Type::Sun_Rast;
    }
    if &header[0..4] == &[0x4d, 0x4d, 0x2a, 0x00] || &header[0..4] == &[0x49, 0x49, 0x00, 0x2a] {
        return Which_File_Type::TIFF;
    }
    if &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        return Which_File_Type::WebP;
    }
    if &header[0..8] == b"#define " {
        return Which_File_Type::XBM;
    }
    if &header[0..11] == b"#?RADIANCE\n" || &header[0..7] == b"#?RGBE\n" {
        return Which_File_Type::HDR;
    }
    if &header[0..4] == &[0x38, 0x42, 0x50, 0x53] {
        return Which_File_Type::PSD;
    }
    if &header[0..4] == &[0x53, 0x80, 0xf6, 0x34] && &header[88..92] == b"PICT" {
        return Which_File_Type::PIC;
    }
    if &header[0..4] == &[0x69, 0x63, 0x6e, 0x73] {
        return Which_File_Type::ICNS;
    }
    if &header[0..4] == &[0x46, 0x4c, 0x49, 0x46] {
        return Which_File_Type::FLIF;
    }
    if test_tga(&header) {
        return Which_File_Type::TGA;
    }
    return Which_File_Type::Unknown;
}

fn test_tga(header: &[u8; 128]) -> bool {
    let color_type = header[1];
    if color_type > 1 {
        return false;
    }
    let image_type = header[2];
    if color_type == 1 {
        if image_type != 1 && image_type != 9 {
            return false;
        }
        let colormap_depth = header[7];
        if colormap_depth != 8
            && colormap_depth != 15
            && colormap_depth != 16
            && colormap_depth != 24
            && colormap_depth != 32
        {
            return false;
        }
    } else {
        if image_type != 2 && image_type != 3 && image_type != 10 && image_type != 11 {
            return false;
        }
    }
    let mut position = 12usize;
    let width = u16::from_le_bytes([header[position], header[position + 1]]);
    position += 2;
    let height = u16::from_le_bytes([header[position], header[position + 1]]);
    position += 2;
    if width < 1 || height < 1 {
        return false;
    }
    let bpp = header[position];
    if color_type == 1 && bpp != 8 && bpp != 16 {
        return false;
    }
    if bpp != 8 && bpp != 15 && bpp != 16 && bpp != 24 && bpp != 32 {
        return false;
    }
    return true;
}

/// Detects an image format from a file's leading bytes.
pub fn which_file(path: &str) -> Which_File_Type {
    let mut file = match std::fs::File::open(path) {
        Ok(value) => value,
        Err(_) => return Which_File_Type::Unknown,
    };
    let mut header = [0u8; 128];
    let _ = std::io::Read::read(&mut file, &mut header);
    return which_bytes(&header);
}

/// Detection input for the `which` overload group.
pub enum Which_Input<'a> {
    /// Detect from leading bytes.
    Bytes(&'a [u8]),
    /// Detect from a file path.
    File(&'a str),
}

/// Detects an image format from bytes or a file path.
pub fn which(input: Which_Input) -> Which_File_Type {
    return match input {
        Which_Input::Bytes(data) => which_bytes(data),
        Which_Input::File(path) => which_file(path),
    };
}

/// A pixel element accepted by `pixels_to_image`.
pub trait Pixel_Element: Copy {
    /// Number of channels in each pixel.
    const CHANNELS: isize;
    /// Bits per channel.
    const DEPTH: isize;
    /// Appends this pixel's native bytes to `out`.
    fn append_pixel(&self, out: &mut Vec<u8>);
}

impl Pixel_Element for [u8; 1] {
    const CHANNELS: isize = 1;
    const DEPTH: isize = 8;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        out.push(self[0]);
        return;
    }
}

impl Pixel_Element for [u8; 2] {
    const CHANNELS: isize = 2;
    const DEPTH: isize = 8;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        out.push(self[0]);
        out.push(self[1]);
        return;
    }
}

impl Pixel_Element for [u8; 3] {
    const CHANNELS: isize = 3;
    const DEPTH: isize = 8;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        out.push(self[0]);
        out.push(self[1]);
        out.push(self[2]);
        return;
    }
}

impl Pixel_Element for [u8; 4] {
    const CHANNELS: isize = 4;
    const DEPTH: isize = 8;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        out.push(self[0]);
        out.push(self[1]);
        out.push(self[2]);
        out.push(self[3]);
        return;
    }
}

impl Pixel_Element for [u16; 1] {
    const CHANNELS: isize = 1;
    const DEPTH: isize = 16;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        let bytes = self[0].to_ne_bytes();
        out.extend_from_slice(&bytes);
        return;
    }
}

impl Pixel_Element for [u16; 2] {
    const CHANNELS: isize = 2;
    const DEPTH: isize = 16;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        let bytes0 = self[0].to_ne_bytes();
        let bytes1 = self[1].to_ne_bytes();
        out.extend_from_slice(&bytes0);
        out.extend_from_slice(&bytes1);
        return;
    }
}

impl Pixel_Element for [u16; 3] {
    const CHANNELS: isize = 3;
    const DEPTH: isize = 16;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        let bytes0 = self[0].to_ne_bytes();
        let bytes1 = self[1].to_ne_bytes();
        let bytes2 = self[2].to_ne_bytes();
        out.extend_from_slice(&bytes0);
        out.extend_from_slice(&bytes1);
        out.extend_from_slice(&bytes2);
        return;
    }
}

impl Pixel_Element for [u16; 4] {
    const CHANNELS: isize = 4;
    const DEPTH: isize = 16;
    fn append_pixel(&self, out: &mut Vec<u8>) {
        let bytes0 = self[0].to_ne_bytes();
        let bytes1 = self[1].to_ne_bytes();
        let bytes2 = self[2].to_ne_bytes();
        let bytes3 = self[3].to_ne_bytes();
        out.extend_from_slice(&bytes0);
        out.extend_from_slice(&bytes1);
        out.extend_from_slice(&bytes2);
        out.extend_from_slice(&bytes3);
        return;
    }
}

/// Wraps a typed pixel slice in an `Image`.
pub fn pixels_to_image<T: Pixel_Element>(
    pixels: &[T],
    width: isize,
    height: isize,
) -> (Image, bool) {
    if width < 0 || height < 0 || (width as i128) * (height as i128) != pixels.len() as i128 {
        return (Image::default(), false);
    }
    let bytes_per_pixel = (T::CHANNELS * (T::DEPTH / 8)) as usize;
    let mut bytes = Vec::with_capacity(pixels.len() * bytes_per_pixel);
    for pixel in pixels {
        pixel.append_pixel(&mut bytes);
    }
    let image = Image {
        width: width,
        height: height,
        channels: T::CHANNELS,
        depth: T::DEPTH,
        pixels: bytes,
        background: None,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    return (image, true);
}

fn typed_view_check(img: &Image, channels: isize, depth: isize) -> bool {
    if img.channels != channels || img.depth != depth {
        return false;
    }
    if dimensions_too_large(img.width, img.height) {
        return false;
    }
    let expected = compute_buffer_size(img.width, img.height, channels, depth, 0);
    if expected < 0 || expected != img.pixels.len() as isize {
        return false;
    }
    return true;
}

/// Reinterprets an 8-bit grayscale image as gray pixels.
pub fn to_gray(img: &Image) -> std::option::Option<Vec<G_Pixel>> {
    if !typed_view_check(img, 1, 8) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(G_Pixel { r: img.pixels[i] });
    }
    return Some(out);
}

/// Reinterprets an 8-bit grayscale plus alpha image as GA pixels.
pub fn to_ga(img: &Image) -> std::option::Option<Vec<GA_Pixel>> {
    if !typed_view_check(img, 2, 8) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(GA_Pixel {
            r: img.pixels[i * 2],
            g: img.pixels[i * 2 + 1],
        });
    }
    return Some(out);
}

/// Reinterprets an 8-bit RGB image as RGB pixels.
pub fn to_rgb(img: &Image) -> std::option::Option<Vec<RGB_Pixel>> {
    if !typed_view_check(img, 3, 8) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(RGB_Pixel {
            r: img.pixels[i * 3],
            g: img.pixels[i * 3 + 1],
            b: img.pixels[i * 3 + 2],
        });
    }
    return Some(out);
}

/// Reinterprets an 8-bit RGBA image as RGBA pixels.
pub fn to_rgba(img: &Image) -> std::option::Option<Vec<RGBA_Pixel>> {
    if !typed_view_check(img, 4, 8) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(RGBA_Pixel {
            r: img.pixels[i * 4],
            g: img.pixels[i * 4 + 1],
            b: img.pixels[i * 4 + 2],
            a: img.pixels[i * 4 + 3],
        });
    }
    return Some(out);
}

/// Reinterprets a 16-bit grayscale image as gray pixels.
pub fn to_gray16(img: &Image) -> std::option::Option<Vec<G_Pixel_16>> {
    if !typed_view_check(img, 1, 16) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(G_Pixel_16 {
            r: read_u16_ne(&img.pixels, i * 2),
        });
    }
    return Some(out);
}

/// Reinterprets a 16-bit grayscale plus alpha image as GA16 pixels.
pub fn to_ga16(img: &Image) -> std::option::Option<Vec<GA_Pixel_16>> {
    if !typed_view_check(img, 2, 16) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(GA_Pixel_16 {
            r: read_u16_ne(&img.pixels, i * 4),
            g: read_u16_ne(&img.pixels, i * 4 + 2),
        });
    }
    return Some(out);
}

/// Reinterprets a 16-bit RGB image as RGB16 pixels.
pub fn to_rgb16(img: &Image) -> std::option::Option<Vec<RGB_Pixel_16>> {
    if !typed_view_check(img, 3, 16) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(RGB_Pixel_16 {
            r: read_u16_ne(&img.pixels, i * 6),
            g: read_u16_ne(&img.pixels, i * 6 + 2),
            b: read_u16_ne(&img.pixels, i * 6 + 4),
        });
    }
    return Some(out);
}

/// Reinterprets a 16-bit RGBA image as RGBA16 pixels.
pub fn to_rgba16(img: &Image) -> std::option::Option<Vec<RGBA_Pixel_16>> {
    if !typed_view_check(img, 4, 16) {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(RGBA_Pixel_16 {
            r: read_u16_ne(&img.pixels, i * 8),
            g: read_u16_ne(&img.pixels, i * 8 + 2),
            b: read_u16_ne(&img.pixels, i * 8 + 4),
            a: read_u16_ne(&img.pixels, i * 8 + 6),
        });
    }
    return Some(out);
}

/// Extracts a single channel from a valid image into a new one-channel image.
pub fn return_single_channel(img: &Image, channel: Channel) -> std::option::Option<Image> {
    if !is_valid_image(img) {
        return None;
    }
    let mut idx = channel.0 as isize;
    if img.channels == 2 && idx == 4 {
        idx = 2;
    }
    if idx < 1 || idx > img.channels {
        return None;
    }
    let buffer_size = compute_buffer_size(img.width, img.height, 1, img.depth, 0);
    if buffer_size < 0 {
        return None;
    }
    let count = (img.width * img.height) as usize;
    let mut out = vec![0u8; buffer_size as usize];
    let channel_index = (idx - 1) as usize;
    if img.depth == 8 {
        for p in 0..count {
            out[p] = img.pixels[p * img.channels as usize + channel_index];
        }
    } else if img.depth == 16 {
        for p in 0..count {
            let source = (p * img.channels as usize + channel_index) * 2;
            out[p * 2] = img.pixels[source];
            out[p * 2 + 1] = img.pixels[source + 1];
        }
    } else {
        return None;
    }
    let res = Image {
        width: img.width,
        height: img.height,
        channels: 1,
        depth: img.depth,
        pixels: out,
        background: img.background,
        metadata: Image_Metadata::None,
        which: Which_File_Type::Unknown,
    };
    return Some(res);
}

#[cfg(test)]
mod image_test;
