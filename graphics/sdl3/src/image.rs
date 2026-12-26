use crate::*;
use std::ffi::CString;
use std::path::Path;

use crate::iostream::IOStream;
use crate::surface::Surface;
use crate::{get_error, Error};

/// SDL constant `MAJOR_VERSION`.
pub const MAJOR_VERSION: i32 = 3;

/// SDL constant `MINOR_VERSION`.
pub const MINOR_VERSION: i32 = 4;

/// SDL constant `PATCHLEVEL`.
pub const PATCHLEVEL: i32 = 10;

/// SDL struct `Animation`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animation {
    /// Field `w`.
    pub w: c_int,
    /// Field `w`.
    pub h: c_int,
    /// Field `count`.
    pub count: c_int,
    /// Field `frames`.
    pub frames: *mut *mut crate::Surface,
    /// Field `delays`.
    pub delays: *mut c_int,
}

/// SDL struct `AnimationEncoder`.
#[repr(C)]
pub struct AnimationEncoder {
    _private: [u8; 0],
}

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_FILENAME_STRING`.
pub const PROP_ANIMATION_ENCODER_CREATE_FILENAME_STRING: &str =
    "SDL_image.animation_encoder.create.filename";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_IOSTREAM_POINTER`.
pub const PROP_ANIMATION_ENCODER_CREATE_IOSTREAM_POINTER: &str =
    "SDL_image.animation_encoder.create.iostream";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_IOSTREAM_AUTOCLOSE_BOOLEAN`.
pub const PROP_ANIMATION_ENCODER_CREATE_IOSTREAM_AUTOCLOSE_BOOLEAN: &str =
    "SDL_image.animation_encoder.create.iostream.autoclose";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_TYPE_STRING`.
pub const PROP_ANIMATION_ENCODER_CREATE_TYPE_STRING: &str =
    "SDL_image.animation_encoder.create.type";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_QUALITY_NUMBER`.
pub const PROP_ANIMATION_ENCODER_CREATE_QUALITY_NUMBER: &str =
    "SDL_image.animation_encoder.create.quality";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_TIMEBASE_NUMERATOR_NUMBER`.
pub const PROP_ANIMATION_ENCODER_CREATE_TIMEBASE_NUMERATOR_NUMBER: &str =
    "SDL_image.animation_encoder.create.timebase.numerator";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_TIMEBASE_DENOMINATOR_NUMBER`.
pub const PROP_ANIMATION_ENCODER_CREATE_TIMEBASE_DENOMINATOR_NUMBER: &str =
    "SDL_image.animation_encoder.create.timebase.denominator";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_AVIF_MAX_THREADS_NUMBER`.
pub const PROP_ANIMATION_ENCODER_CREATE_AVIF_MAX_THREADS_NUMBER: &str =
    "SDL_image.animation_encoder.create.avif.max_threads";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_AVIF_KEYFRAME_INTERVAL_NUMBER`.
pub const PROP_ANIMATION_ENCODER_CREATE_AVIF_KEYFRAME_INTERVAL_NUMBER: &str =
    "SDL_image.animation_encoder.create.avif.keyframe_interval";

/// SDL constant `PROP_ANIMATION_ENCODER_CREATE_GIF_USE_LUT_BOOLEAN`.
pub const PROP_ANIMATION_ENCODER_CREATE_GIF_USE_LUT_BOOLEAN: &str =
    "SDL_image.animation_encoder.create.gif.use_lut";

/// SDL enum `AnimationDecoderStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum AnimationDecoderStatus {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `OK`.
    OK = 0,
    /// Enumerator `FAILED`.
    FAILED = 1,
    /// Enumerator `COMPLETE`.
    COMPLETE = 2,
}

/// SDL struct `AnimationDecoder`.
#[repr(C)]
pub struct AnimationDecoder {
    _private: [u8; 0],
}

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_FILENAME_STRING`.
pub const PROP_ANIMATION_DECODER_CREATE_FILENAME_STRING: &str =
    "SDL_image.animation_decoder.create.filename";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_IOSTREAM_POINTER`.
pub const PROP_ANIMATION_DECODER_CREATE_IOSTREAM_POINTER: &str =
    "SDL_image.animation_decoder.create.iostream";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_IOSTREAM_AUTOCLOSE_BOOLEAN`.
pub const PROP_ANIMATION_DECODER_CREATE_IOSTREAM_AUTOCLOSE_BOOLEAN: &str =
    "SDL_image.animation_decoder.create.iostream.autoclose";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_TYPE_STRING`.
pub const PROP_ANIMATION_DECODER_CREATE_TYPE_STRING: &str =
    "SDL_image.animation_decoder.create.type";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_TIMEBASE_NUMERATOR_NUMBER`.
pub const PROP_ANIMATION_DECODER_CREATE_TIMEBASE_NUMERATOR_NUMBER: &str =
    "SDL_image.animation_decoder.create.timebase.numerator";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_TIMEBASE_DENOMINATOR_NUMBER`.
pub const PROP_ANIMATION_DECODER_CREATE_TIMEBASE_DENOMINATOR_NUMBER: &str =
    "SDL_image.animation_decoder.create.timebase.denominator";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_AVIF_MAX_THREADS_NUMBER`.
pub const PROP_ANIMATION_DECODER_CREATE_AVIF_MAX_THREADS_NUMBER: &str =
    "SDL_image.animation_decoder.create.avif.max_threads";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_AVIF_ALLOW_INCREMENTAL_BOOLEAN`.
pub const PROP_ANIMATION_DECODER_CREATE_AVIF_ALLOW_INCREMENTAL_BOOLEAN: &str =
    "SDL_image.animation_decoder.create.avif.allow_incremental";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_AVIF_ALLOW_PROGRESSIVE_BOOLEAN`.
pub const PROP_ANIMATION_DECODER_CREATE_AVIF_ALLOW_PROGRESSIVE_BOOLEAN: &str =
    "SDL_image.animation_decoder.create.avif.allow_progressive";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_GIF_TRANSPARENT_COLOR_INDEX_NUMBER`.
pub const PROP_ANIMATION_DECODER_CREATE_GIF_TRANSPARENT_COLOR_INDEX_NUMBER: &str =
    "SDL_image.animation_encoder.create.gif.transparent_color_index";

/// SDL constant `PROP_ANIMATION_DECODER_CREATE_GIF_NUM_COLORS_NUMBER`.
pub const PROP_ANIMATION_DECODER_CREATE_GIF_NUM_COLORS_NUMBER: &str =
    "SDL_image.animation_encoder.create.gif.num_colors";

/// SDL constant `PROP_METADATA_IGNORE_PROPS_BOOLEAN`.
pub const PROP_METADATA_IGNORE_PROPS_BOOLEAN: &str = "SDL_image.metadata.ignore_props";

/// SDL constant `PROP_METADATA_DESCRIPTION_STRING`.
pub const PROP_METADATA_DESCRIPTION_STRING: &str = "SDL_image.metadata.description";

/// SDL constant `PROP_METADATA_COPYRIGHT_STRING`.
pub const PROP_METADATA_COPYRIGHT_STRING: &str = "SDL_image.metadata.copyright";

/// SDL constant `PROP_METADATA_TITLE_STRING`.
pub const PROP_METADATA_TITLE_STRING: &str = "SDL_image.metadata.title";

/// SDL constant `PROP_METADATA_AUTHOR_STRING`.
pub const PROP_METADATA_AUTHOR_STRING: &str = "SDL_image.metadata.author";

/// SDL constant `PROP_METADATA_CREATION_TIME_STRING`.
pub const PROP_METADATA_CREATION_TIME_STRING: &str = "SDL_image.metadata.creation_time";

/// SDL constant `PROP_METADATA_FRAME_COUNT_NUMBER`.
pub const PROP_METADATA_FRAME_COUNT_NUMBER: &str = "SDL_image.metadata.frame_count";

/// SDL constant `PROP_METADATA_LOOP_COUNT_NUMBER`.
pub const PROP_METADATA_LOOP_COUNT_NUMBER: &str = "SDL_image.metadata.loop_count";

unsafe extern "C" {
    /// SDL C binding `IMG_Version`.
    #[link_name = "IMG_Version"]
    pub fn Version() -> c_int;
    /// Load an image from an SDL data source. The 'type' may be one of: "BMP", "GIF", "PNG", etc. If the image format supports a transparent pixel, SDL will set the colorkey for the surface. You can enable RLE acceleration on the surface afterwards by calling: SDL_SetColorKey(image, SDL_RLEACCEL, image->format->colorkey);
    #[link_name = "IMG_LoadTyped_IO"]
    pub fn LoadTyped_IO(
        src: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
    ) -> *mut crate::Surface;
    /// Convenience functions
    #[link_name = "IMG_Load"]
    pub fn Load(file: *const c_char) -> *mut crate::Surface;
    /// SDL C binding `IMG_Load_IO`.
    #[link_name = "IMG_Load_IO"]
    pub fn Load_IO(src: *mut crate::IOStream, closeio: bool) -> *mut crate::Surface;
    /// Load an image directly into a render texture.
    #[link_name = "IMG_LoadTexture"]
    pub fn LoadTexture(renderer: *mut crate::Renderer, file: *const c_char) -> *mut crate::Texture;
    /// SDL C binding `IMG_LoadTexture_IO`.
    #[link_name = "IMG_LoadTexture_IO"]
    pub fn LoadTexture_IO(
        renderer: *mut crate::Renderer,
        src: *mut crate::IOStream,
        closeio: bool,
    ) -> *mut crate::Texture;
    /// SDL C binding `IMG_LoadTextureTyped_IO`.
    #[link_name = "IMG_LoadTextureTyped_IO"]
    pub fn LoadTextureTyped_IO(
        renderer: *mut crate::Renderer,
        src: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
    ) -> *mut crate::Texture;
    /// Load an image directly into a GPU texture.
    #[link_name = "IMG_LoadGPUTexture"]
    pub fn LoadGPUTexture(
        device: *mut crate::GPUDevice,
        copy_pass: *mut crate::GPUCopyPass,
        file: *const c_char,
        width: *mut c_int,
        height: *mut c_int,
    ) -> *mut crate::GPUTexture;
    /// SDL C binding `IMG_LoadGPUTexture_IO`.
    #[link_name = "IMG_LoadGPUTexture_IO"]
    pub fn LoadGPUTexture_IO(
        device: *mut crate::GPUDevice,
        copy_pass: *mut crate::GPUCopyPass,
        src: *mut crate::IOStream,
        closeio: bool,
        width: *mut c_int,
        height: *mut c_int,
    ) -> *mut crate::GPUTexture;
    /// SDL C binding `IMG_LoadGPUTextureTyped_IO`.
    #[link_name = "IMG_LoadGPUTextureTyped_IO"]
    pub fn LoadGPUTextureTyped_IO(
        device: *mut crate::GPUDevice,
        copy_pass: *mut crate::GPUCopyPass,
        src: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
        width: *mut c_int,
        height: *mut c_int,
    ) -> *mut crate::GPUTexture;
    /// Get the image currently in the clipboard.
    #[link_name = "IMG_GetClipboardImage"]
    pub fn GetClipboardImage() -> *mut crate::Surface;
    /// Functions to detect a file type, given a seekable source
    #[link_name = "IMG_isANI"]
    pub fn isANI(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isAVIF`.
    #[link_name = "IMG_isAVIF"]
    pub fn isAVIF(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isICO`.
    #[link_name = "IMG_isICO"]
    pub fn isICO(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isCUR`.
    #[link_name = "IMG_isCUR"]
    pub fn isCUR(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isBMP`.
    #[link_name = "IMG_isBMP"]
    pub fn isBMP(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isGIF`.
    #[link_name = "IMG_isGIF"]
    pub fn isGIF(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isJPG`.
    #[link_name = "IMG_isJPG"]
    pub fn isJPG(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isJXL`.
    #[link_name = "IMG_isJXL"]
    pub fn isJXL(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isLBM`.
    #[link_name = "IMG_isLBM"]
    pub fn isLBM(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isPCX`.
    #[link_name = "IMG_isPCX"]
    pub fn isPCX(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isPNG`.
    #[link_name = "IMG_isPNG"]
    pub fn isPNG(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isPNM`.
    #[link_name = "IMG_isPNM"]
    pub fn isPNM(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isSVG`.
    #[link_name = "IMG_isSVG"]
    pub fn isSVG(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isQOI`.
    #[link_name = "IMG_isQOI"]
    pub fn isQOI(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isTIF`.
    #[link_name = "IMG_isTIF"]
    pub fn isTIF(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isXCF`.
    #[link_name = "IMG_isXCF"]
    pub fn isXCF(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isXPM`.
    #[link_name = "IMG_isXPM"]
    pub fn isXPM(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isXV`.
    #[link_name = "IMG_isXV"]
    pub fn isXV(src: *mut crate::IOStream) -> bool;
    /// SDL C binding `IMG_isWEBP`.
    #[link_name = "IMG_isWEBP"]
    pub fn isWEBP(src: *mut crate::IOStream) -> bool;
    /// Individual loading functions
    #[link_name = "IMG_LoadAVIF_IO"]
    pub fn LoadAVIF_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadICO_IO`.
    #[link_name = "IMG_LoadICO_IO"]
    pub fn LoadICO_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadCUR_IO`.
    #[link_name = "IMG_LoadCUR_IO"]
    pub fn LoadCUR_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadBMP_IO`.
    #[link_name = "IMG_LoadBMP_IO"]
    pub fn LoadBMP_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadGIF_IO`.
    #[link_name = "IMG_LoadGIF_IO"]
    pub fn LoadGIF_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadJPG_IO`.
    #[link_name = "IMG_LoadJPG_IO"]
    pub fn LoadJPG_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadJXL_IO`.
    #[link_name = "IMG_LoadJXL_IO"]
    pub fn LoadJXL_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadLBM_IO`.
    #[link_name = "IMG_LoadLBM_IO"]
    pub fn LoadLBM_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadPCX_IO`.
    #[link_name = "IMG_LoadPCX_IO"]
    pub fn LoadPCX_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadPNG_IO`.
    #[link_name = "IMG_LoadPNG_IO"]
    pub fn LoadPNG_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadPNM_IO`.
    #[link_name = "IMG_LoadPNM_IO"]
    pub fn LoadPNM_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadSVG_IO`.
    #[link_name = "IMG_LoadSVG_IO"]
    pub fn LoadSVG_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadQOI_IO`.
    #[link_name = "IMG_LoadQOI_IO"]
    pub fn LoadQOI_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadTGA_IO`.
    #[link_name = "IMG_LoadTGA_IO"]
    pub fn LoadTGA_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadTIF_IO`.
    #[link_name = "IMG_LoadTIF_IO"]
    pub fn LoadTIF_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadXCF_IO`.
    #[link_name = "IMG_LoadXCF_IO"]
    pub fn LoadXCF_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadXPM_IO`.
    #[link_name = "IMG_LoadXPM_IO"]
    pub fn LoadXPM_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadXV_IO`.
    #[link_name = "IMG_LoadXV_IO"]
    pub fn LoadXV_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadWEBP_IO`.
    #[link_name = "IMG_LoadWEBP_IO"]
    pub fn LoadWEBP_IO(src: *mut crate::IOStream) -> *mut crate::Surface;
    /// SDL C binding `IMG_LoadSizedSVG_IO`.
    #[link_name = "IMG_LoadSizedSVG_IO"]
    pub fn LoadSizedSVG_IO(
        src: *mut crate::IOStream,
        width: c_int,
        height: c_int,
    ) -> *mut crate::Surface;
    /// SDL C binding `IMG_ReadXPMFromArray`.
    #[link_name = "IMG_ReadXPMFromArray"]
    pub fn ReadXPMFromArray(xpm: *mut *const c_char) -> *mut crate::Surface;
    /// SDL C binding `IMG_ReadXPMFromArrayToRGB888`.
    #[link_name = "IMG_ReadXPMFromArrayToRGB888"]
    pub fn ReadXPMFromArrayToRGB888(xpm: *mut *const c_char) -> *mut crate::Surface;
    /// Individual saving functions
    #[link_name = "IMG_Save"]
    pub fn Save(surface: *mut crate::Surface, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SaveTyped_IO`.
    #[link_name = "IMG_SaveTyped_IO"]
    pub fn SaveTyped_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
    ) -> bool;
    /// SDL C binding `IMG_SaveAVIF`.
    #[link_name = "IMG_SaveAVIF"]
    pub fn SaveAVIF(surface: *mut crate::Surface, file: *const c_char, quality: c_int) -> bool;
    /// SDL C binding `IMG_SaveAVIF_IO`.
    #[link_name = "IMG_SaveAVIF_IO"]
    pub fn SaveAVIF_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
        quality: c_int,
    ) -> bool;
    /// SDL C binding `IMG_SaveBMP`.
    #[link_name = "IMG_SaveBMP"]
    pub fn SaveBMP(surface: *mut crate::Surface, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SaveBMP_IO`.
    #[link_name = "IMG_SaveBMP_IO"]
    pub fn SaveBMP_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveCUR`.
    #[link_name = "IMG_SaveCUR"]
    pub fn SaveCUR(surface: *mut crate::Surface, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SaveCUR_IO`.
    #[link_name = "IMG_SaveCUR_IO"]
    pub fn SaveCUR_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveGIF`.
    #[link_name = "IMG_SaveGIF"]
    pub fn SaveGIF(surface: *mut crate::Surface, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SaveGIF_IO`.
    #[link_name = "IMG_SaveGIF_IO"]
    pub fn SaveGIF_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveICO`.
    #[link_name = "IMG_SaveICO"]
    pub fn SaveICO(surface: *mut crate::Surface, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SaveICO_IO`.
    #[link_name = "IMG_SaveICO_IO"]
    pub fn SaveICO_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveJPG`.
    #[link_name = "IMG_SaveJPG"]
    pub fn SaveJPG(surface: *mut crate::Surface, file: *const c_char, quality: c_int) -> bool;
    /// SDL C binding `IMG_SaveJPG_IO`.
    #[link_name = "IMG_SaveJPG_IO"]
    pub fn SaveJPG_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
        quality: c_int,
    ) -> bool;
    /// SDL C binding `IMG_SavePNG`.
    #[link_name = "IMG_SavePNG"]
    pub fn SavePNG(surface: *mut crate::Surface, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SavePNG_IO`.
    #[link_name = "IMG_SavePNG_IO"]
    pub fn SavePNG_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveTGA`.
    #[link_name = "IMG_SaveTGA"]
    pub fn SaveTGA(surface: *mut crate::Surface, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SaveTGA_IO`.
    #[link_name = "IMG_SaveTGA_IO"]
    pub fn SaveTGA_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveWEBP`.
    #[link_name = "IMG_SaveWEBP"]
    pub fn SaveWEBP(surface: *mut crate::Surface, file: *const c_char, quality: f32) -> bool;
    /// SDL C binding `IMG_SaveWEBP_IO`.
    #[link_name = "IMG_SaveWEBP_IO"]
    pub fn SaveWEBP_IO(
        surface: *mut crate::Surface,
        dst: *mut crate::IOStream,
        closeio: bool,
        quality: f32,
    ) -> bool;
    /// SDL C binding `IMG_LoadAnimation`.
    #[link_name = "IMG_LoadAnimation"]
    pub fn LoadAnimation(file: *const c_char) -> *mut Animation;
    /// SDL C binding `IMG_LoadAnimation_IO`.
    #[link_name = "IMG_LoadAnimation_IO"]
    pub fn LoadAnimation_IO(src: *mut crate::IOStream, closeio: bool) -> *mut Animation;
    /// SDL C binding `IMG_LoadAnimationTyped_IO`.
    #[link_name = "IMG_LoadAnimationTyped_IO"]
    pub fn LoadAnimationTyped_IO(
        src: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
    ) -> *mut Animation;
    /// SDL C binding `IMG_SaveAnimation`.
    #[link_name = "IMG_SaveAnimation"]
    pub fn SaveAnimation(anim: *mut Animation, file: *const c_char) -> bool;
    /// SDL C binding `IMG_SaveAnimationTyped_IO`.
    #[link_name = "IMG_SaveAnimationTyped_IO"]
    pub fn SaveAnimationTyped_IO(
        anim: *mut Animation,
        dst: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
    ) -> bool;
    /// SDL C binding `IMG_CreateAnimatedCursor`.
    #[link_name = "IMG_CreateAnimatedCursor"]
    pub fn CreateAnimatedCursor(
        anim: *mut Animation,
        hot_x: c_int,
        hot_y: c_int,
    ) -> *mut crate::Cursor;
    /// SDL C binding `IMG_FreeAnimation`.
    #[link_name = "IMG_FreeAnimation"]
    pub fn FreeAnimation(anim: *mut Animation);
    /// Animation encoder functions
    #[link_name = "IMG_CreateAnimationEncoder"]
    pub fn CreateAnimationEncoder(file: *const c_char) -> *mut AnimationEncoder;
    /// SDL C binding `IMG_CreateAnimationEncoder_IO`.
    #[link_name = "IMG_CreateAnimationEncoder_IO"]
    pub fn CreateAnimationEncoder_IO(
        dst: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
    ) -> *mut AnimationEncoder;
    /// SDL C binding `IMG_CreateAnimationEncoderWithProperties`.
    #[link_name = "IMG_CreateAnimationEncoderWithProperties"]
    pub fn CreateAnimationEncoderWithProperties(
        props: crate::PropertiesID,
    ) -> *mut AnimationEncoder;
    /// SDL C binding `IMG_AddAnimationEncoderFrame`.
    #[link_name = "IMG_AddAnimationEncoderFrame"]
    pub fn AddAnimationEncoderFrame(
        encoder: *mut AnimationEncoder,
        surface: *mut crate::Surface,
        duration: u64,
    ) -> bool;
    /// SDL C binding `IMG_CloseAnimationEncoder`.
    #[link_name = "IMG_CloseAnimationEncoder"]
    pub fn CloseAnimationEncoder(encoder: *mut AnimationEncoder) -> bool;
    /// Animation decoder functions
    #[link_name = "IMG_CreateAnimationDecoder"]
    pub fn CreateAnimationDecoder(file: *const c_char) -> *mut AnimationDecoder;
    /// SDL C binding `IMG_CreateAnimationDecoder_IO`.
    #[link_name = "IMG_CreateAnimationDecoder_IO"]
    pub fn CreateAnimationDecoder_IO(
        src: *mut crate::IOStream,
        closeio: bool,
        r#type: *const c_char,
    ) -> *mut AnimationDecoder;
    /// SDL C binding `IMG_CreateAnimationDecoderWithProperties`.
    #[link_name = "IMG_CreateAnimationDecoderWithProperties"]
    pub fn CreateAnimationDecoderWithProperties(
        props: crate::PropertiesID,
    ) -> *mut AnimationDecoder;
    /// SDL C binding `IMG_GetAnimationDecoderProperties`.
    #[link_name = "IMG_GetAnimationDecoderProperties"]
    pub fn GetAnimationDecoderProperties(decoder: *mut AnimationDecoder) -> crate::PropertiesID;
    /// SDL C binding `IMG_GetAnimationDecoderFrame`.
    #[link_name = "IMG_GetAnimationDecoderFrame"]
    pub fn GetAnimationDecoderFrame(
        decoder: *mut AnimationDecoder,
        frame: *mut *mut crate::Surface,
        duration: *mut u64,
    ) -> bool;
    /// SDL C binding `IMG_GetAnimationDecoderStatus`.
    #[link_name = "IMG_GetAnimationDecoderStatus"]
    pub fn GetAnimationDecoderStatus(decoder: *mut AnimationDecoder) -> AnimationDecoderStatus;
    /// SDL C binding `IMG_ResetAnimationDecoder`.
    #[link_name = "IMG_ResetAnimationDecoder"]
    pub fn ResetAnimationDecoder(decoder: *mut AnimationDecoder) -> bool;
    /// SDL C binding `IMG_CloseAnimationDecoder`.
    #[link_name = "IMG_CloseAnimationDecoder"]
    pub fn CloseAnimationDecoder(decoder: *mut AnimationDecoder) -> bool;
    /// Individual loading functions
    #[link_name = "IMG_LoadANIAnimation_IO"]
    pub fn LoadANIAnimation_IO(src: *mut crate::IOStream) -> *mut Animation;
    /// SDL C binding `IMG_LoadAPNGAnimation_IO`.
    #[link_name = "IMG_LoadAPNGAnimation_IO"]
    pub fn LoadAPNGAnimation_IO(src: *mut crate::IOStream) -> *mut Animation;
    /// SDL C binding `IMG_LoadAVIFAnimation_IO`.
    #[link_name = "IMG_LoadAVIFAnimation_IO"]
    pub fn LoadAVIFAnimation_IO(src: *mut crate::IOStream) -> *mut Animation;
    /// SDL C binding `IMG_LoadGIFAnimation_IO`.
    #[link_name = "IMG_LoadGIFAnimation_IO"]
    pub fn LoadGIFAnimation_IO(src: *mut crate::IOStream) -> *mut Animation;
    /// SDL C binding `IMG_LoadWEBPAnimation_IO`.
    #[link_name = "IMG_LoadWEBPAnimation_IO"]
    pub fn LoadWEBPAnimation_IO(src: *mut crate::IOStream) -> *mut Animation;
    /// Individual saving functions
    #[link_name = "IMG_SaveANIAnimation_IO"]
    pub fn SaveANIAnimation_IO(
        anim: *mut Animation,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveAPNGAnimation_IO`.
    #[link_name = "IMG_SaveAPNGAnimation_IO"]
    pub fn SaveAPNGAnimation_IO(
        anim: *mut Animation,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveAVIFAnimation_IO`.
    #[link_name = "IMG_SaveAVIFAnimation_IO"]
    pub fn SaveAVIFAnimation_IO(
        anim: *mut Animation,
        dst: *mut crate::IOStream,
        closeio: bool,
        quality: c_int,
    ) -> bool;
    /// SDL C binding `IMG_SaveGIFAnimation_IO`.
    #[link_name = "IMG_SaveGIFAnimation_IO"]
    pub fn SaveGIFAnimation_IO(
        anim: *mut Animation,
        dst: *mut crate::IOStream,
        closeio: bool,
    ) -> bool;
    /// SDL C binding `IMG_SaveWEBPAnimation_IO`.
    #[link_name = "IMG_SaveWEBPAnimation_IO"]
    pub fn SaveWEBPAnimation_IO(
        anim: *mut Animation,
        dst: *mut crate::IOStream,
        closeio: bool,
        quality: c_int,
    ) -> bool;
}

/// Raw SDL_image bindings re-exported for callers that need the C surface.
pub mod sys {
    pub use super::*;
}

fn path_to_cstring(path: &Path) -> Result<CString, Error> {
    let text = match path.to_str() {
        Some(value) => value,
        None => return Err(Error(String::from("path contains invalid UTF-8"))),
    };
    let c_text = match CString::new(text) {
        Ok(value) => value,
        Err(error) => return Err(Error(error.to_string())),
    };
    return Ok(c_text);
}

fn surface_from_raw<'a>(raw: *mut crate::sdl3_surface::Surface) -> Result<Surface<'a>, Error> {
    if raw.is_null() {
        return Err(get_error());
    }
    return Ok(unsafe { Surface::from_ll(raw) });
}

/// Get the version of the dynamically linked SDL_image library.
#[doc(alias = "IMG_Version")]
pub fn get_linked_version() -> i32 {
    return unsafe { Version() };
}

/// Load a PNG image from an SDL IOStream.
#[doc(alias = "IMG_LoadPNG_IO")]
pub fn load_png_io(src: &IOStream<'_>) -> Result<Surface<'static>, Error> {
    let raw = unsafe { LoadPNG_IO(src.raw()) };
    return surface_from_raw::<'static>(raw);
}

/// Load a PNG image from a byte slice.
#[doc(alias = "IMG_LoadPNG_IO")]
pub fn load_png_from_bytes(bytes: &[u8]) -> Result<Surface<'static>, Error> {
    let stream = match IOStream::from_bytes(bytes) {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    return load_png_io(&stream);
}

/// Load a PNG image from a file path.
#[doc(alias = "IMG_LoadPNG_IO")]
pub fn load_png<P: AsRef<Path>>(path: P) -> Result<Surface<'static>, Error> {
    let stream = match IOStream::from_file(path, "rb") {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    return load_png_io(&stream);
}

/// Save a surface as a PNG file.
#[doc(alias = "IMG_SavePNG")]
pub fn save_png<P: AsRef<Path>>(surface: &Surface<'_>, path: P) -> Result<(), Error> {
    let c_path = match path_to_cstring(path.as_ref()) {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    let ok = unsafe { SavePNG(surface.raw(), c_path.as_ptr()) };
    if !ok {
        return Err(get_error());
    }
    return Ok(());
}

/// Save a surface as PNG data into an SDL IOStream.
#[doc(alias = "IMG_SavePNG_IO")]
pub fn save_png_io(surface: &Surface<'_>, dst: &mut IOStream<'_>) -> Result<(), Error> {
    let ok = unsafe { SavePNG_IO(surface.raw(), dst.raw(), false) };
    if !ok {
        return Err(get_error());
    }
    return Ok(());
}

/// Decode PNG bytes into tightly packed RGBA32 pixels.
///
/// Returns `(width, height, pixels)` where each pixel is four bytes in
/// red, green, blue, alpha order.
#[doc(alias = "IMG_LoadPNG_IO")]
pub fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), Error> {
    let surface = match load_png_from_bytes(bytes) {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    let raw_surface = surface.raw();
    if raw_surface.is_null() {
        return Err(get_error());
    }
    let width = unsafe { (*raw_surface).w };
    let height = unsafe { (*raw_surface).h };
    if width <= 0 || height <= 0 {
        return Err(Error(String::from("PNG has invalid dimensions")));
    }
    let width_usize = width as usize;
    let height_usize = height as usize;
    let pixel_count = match width_usize.checked_mul(height_usize) {
        Some(value) => value,
        None => return Err(Error(String::from("PNG dimensions overflow"))),
    };
    let byte_len = match pixel_count.checked_mul(4) {
        Some(value) => value,
        None => return Err(Error(String::from("PNG dimensions overflow"))),
    };
    let dst_pitch = match width.checked_mul(4) {
        Some(value) => value,
        None => return Err(Error(String::from("PNG width overflow"))),
    };
    let needs_lock = unsafe { crate::sdl3_surface::MUSTLOCK(raw_surface) };
    if needs_lock {
        let locked = unsafe { crate::sdl3_surface::LockSurface(raw_surface) };
        if !locked {
            return Err(get_error());
        }
    }
    let src_pixels = unsafe { (*raw_surface).pixels };
    let src_pitch = unsafe { (*raw_surface).pitch };
    let src_format = unsafe { (*raw_surface).format };
    let mut pixels: Vec<u8> = vec![0u8; byte_len];
    let ok = unsafe {
        crate::sdl3_surface::ConvertPixels(
            width,
            height,
            src_format,
            src_pixels,
            src_pitch,
            crate::sdl3_pixels::PixelFormat::RGBA32,
            pixels.as_mut_ptr() as *mut crate::c_void,
            dst_pitch,
        )
    };
    if needs_lock {
        unsafe {
            crate::sdl3_surface::UnlockSurface(raw_surface);
        }
    }
    if !ok {
        return Err(get_error());
    }
    return Ok((width as u32, height as u32, pixels));
}

/// Encode tightly packed RGBA32 pixels and save them as a PNG file.
#[doc(alias = "IMG_SavePNG")]
pub fn save_rgba_png<P: AsRef<Path>>(
    path: P,
    pixels: &[u8],
    width: u32,
    height: u32,
) -> Result<(), Error> {
    let width_i32 = match i32::try_from(width) {
        Ok(value) => value,
        Err(_) => return Err(Error(String::from("width is too large"))),
    };
    let height_i32 = match i32::try_from(height) {
        Ok(value) => value,
        Err(_) => return Err(Error(String::from("height is too large"))),
    };
    if width_i32 <= 0 || height_i32 <= 0 {
        return Err(Error(String::from("invalid image dimensions")));
    }
    let pixel_count = match (width as usize).checked_mul(height as usize) {
        Some(value) => value,
        None => return Err(Error(String::from("image dimensions overflow"))),
    };
    let expected_len = match pixel_count.checked_mul(4) {
        Some(value) => value,
        None => return Err(Error(String::from("image dimensions overflow"))),
    };
    if pixels.len() < expected_len {
        return Err(Error(String::from("pixel buffer is too small")));
    }
    let pitch = match width_i32.checked_mul(4) {
        Some(value) => value,
        None => return Err(Error(String::from("image width overflow"))),
    };
    let raw = unsafe {
        crate::sdl3_surface::CreateSurfaceFrom(
            width_i32,
            height_i32,
            crate::sdl3_pixels::PixelFormat::RGBA32,
            pixels.as_ptr() as *mut crate::c_void,
            pitch,
        )
    };
    if raw.is_null() {
        return Err(get_error());
    }
    let surface = match surface_from_raw::<'static>(raw) {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    return save_png(&surface, path);
}

/// Surface constructors that load image data.
pub trait LoadSurface: Sized {
    /// Load a surface from an image file.
    fn from_file<P: AsRef<Path>>(filename: P) -> Result<Self, Error>;
    /// Load a surface from an XPM string array.
    fn from_xpm_array(xpm: *const *const crate::c_char) -> Result<Self, Error>;
}

impl<'a> LoadSurface for Surface<'a> {
    fn from_file<P: AsRef<Path>>(filename: P) -> Result<Surface<'a>, Error> {
        let c_filename = match path_to_cstring(filename.as_ref()) {
            Ok(value) => value,
            Err(error) => return Err(error),
        };
        let raw = unsafe { Load(c_filename.as_ptr()) };
        return surface_from_raw::<'a>(raw);
    }

    fn from_xpm_array(xpm: *const *const crate::c_char) -> Result<Surface<'a>, Error> {
        let raw = unsafe { ReadXPMFromArray(xpm as *mut *const crate::c_char) };
        return surface_from_raw::<'a>(raw);
    }
}

/// Surface methods that save image data.
pub trait SaveSurface {
    /// Save the surface as a PNG file.
    fn save<P: AsRef<Path>>(&self, filename: P) -> Result<(), Error>;
    /// Save the surface as PNG data into an SDL IOStream.
    fn save_io(&self, dst: &mut IOStream<'_>) -> Result<(), Error>;
}

impl SaveSurface for Surface<'_> {
    fn save<P: AsRef<Path>>(&self, filename: P) -> Result<(), Error> {
        return save_png(self, filename);
    }

    fn save_io(&self, dst: &mut IOStream<'_>) -> Result<(), Error> {
        return save_png_io(self, dst);
    }
}

/// Image loading and format detection methods for `IOStream`.
pub trait ImageIOStream {
    /// Load an image surface in any supported format.
    fn load(&self) -> Result<Surface<'static>, Error>;
    /// Load an image surface with an explicit format name.
    fn load_typed(&self, image_type: &str) -> Result<Surface<'static>, Error>;
    /// Load a CUR image.
    fn load_cur(&self) -> Result<Surface<'static>, Error>;
    /// Load an ICO image.
    fn load_ico(&self) -> Result<Surface<'static>, Error>;
    /// Load a BMP image.
    fn load_bmp(&self) -> Result<Surface<'static>, Error>;
    /// Load a PNM image.
    fn load_pnm(&self) -> Result<Surface<'static>, Error>;
    /// Load an XPM image.
    fn load_xpm(&self) -> Result<Surface<'static>, Error>;
    /// Load an XCF image.
    fn load_xcf(&self) -> Result<Surface<'static>, Error>;
    /// Load a PCX image.
    fn load_pcx(&self) -> Result<Surface<'static>, Error>;
    /// Load a GIF image.
    fn load_gif(&self) -> Result<Surface<'static>, Error>;
    /// Load a JPEG image.
    fn load_jpg(&self) -> Result<Surface<'static>, Error>;
    /// Load a TIFF image.
    fn load_tif(&self) -> Result<Surface<'static>, Error>;
    /// Load a PNG image.
    fn load_png(&self) -> Result<Surface<'static>, Error>;
    /// Load a TGA image.
    fn load_tga(&self) -> Result<Surface<'static>, Error>;
    /// Load an LBM image.
    fn load_lbm(&self) -> Result<Surface<'static>, Error>;
    /// Load an XV image.
    fn load_xv(&self) -> Result<Surface<'static>, Error>;
    /// Load a WebP image.
    fn load_webp(&self) -> Result<Surface<'static>, Error>;
    /// Return true if the stream contains a CUR image.
    fn is_cur(&self) -> bool;
    /// Return true if the stream contains an ICO image.
    fn is_ico(&self) -> bool;
    /// Return true if the stream contains a BMP image.
    fn is_bmp(&self) -> bool;
    /// Return true if the stream contains a PNM image.
    fn is_pnm(&self) -> bool;
    /// Return true if the stream contains an XPM image.
    fn is_xpm(&self) -> bool;
    /// Return true if the stream contains an XCF image.
    fn is_xcf(&self) -> bool;
    /// Return true if the stream contains a PCX image.
    fn is_pcx(&self) -> bool;
    /// Return true if the stream contains a GIF image.
    fn is_gif(&self) -> bool;
    /// Return true if the stream contains a JPEG image.
    fn is_jpg(&self) -> bool;
    /// Return true if the stream contains a TIFF image.
    fn is_tif(&self) -> bool;
    /// Return true if the stream contains a PNG image.
    fn is_png(&self) -> bool;
    /// Return true if the stream contains an LBM image.
    fn is_lbm(&self) -> bool;
    /// Return true if the stream contains an XV image.
    fn is_xv(&self) -> bool;
    /// Return true if the stream contains a WebP image.
    fn is_webp(&self) -> bool;
}

impl ImageIOStream for IOStream<'_> {
    fn load(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { Load_IO(self.raw(), false) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_typed(&self, image_type: &str) -> Result<Surface<'static>, Error> {
        let c_type = match CString::new(image_type) {
            Ok(value) => value,
            Err(error) => return Err(Error(error.to_string())),
        };
        let raw = unsafe { LoadTyped_IO(self.raw(), false, c_type.as_ptr()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_cur(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadCUR_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_ico(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadICO_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_bmp(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadBMP_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_pnm(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadPNM_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_xpm(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadXPM_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_xcf(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadXCF_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_pcx(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadPCX_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_gif(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadGIF_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_jpg(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadJPG_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_tif(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadTIF_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_png(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadPNG_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_tga(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadTGA_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_lbm(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadLBM_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_xv(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadXV_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn load_webp(&self) -> Result<Surface<'static>, Error> {
        let raw = unsafe { LoadWEBP_IO(self.raw()) };
        return surface_from_raw::<'static>(raw);
    }

    fn is_cur(&self) -> bool {
        return unsafe { isCUR(self.raw()) };
    }

    fn is_ico(&self) -> bool {
        return unsafe { isICO(self.raw()) };
    }

    fn is_bmp(&self) -> bool {
        return unsafe { isBMP(self.raw()) };
    }

    fn is_pnm(&self) -> bool {
        return unsafe { isPNM(self.raw()) };
    }

    fn is_xpm(&self) -> bool {
        return unsafe { isXPM(self.raw()) };
    }

    fn is_xcf(&self) -> bool {
        return unsafe { isXCF(self.raw()) };
    }

    fn is_pcx(&self) -> bool {
        return unsafe { isPCX(self.raw()) };
    }

    fn is_gif(&self) -> bool {
        return unsafe { isGIF(self.raw()) };
    }

    fn is_jpg(&self) -> bool {
        return unsafe { isJPG(self.raw()) };
    }

    fn is_tif(&self) -> bool {
        return unsafe { isTIF(self.raw()) };
    }

    fn is_png(&self) -> bool {
        return unsafe { isPNG(self.raw()) };
    }

    fn is_lbm(&self) -> bool {
        return unsafe { isLBM(self.raw()) };
    }

    fn is_xv(&self) -> bool {
        return unsafe { isXV(self.raw()) };
    }

    fn is_webp(&self) -> bool {
        return unsafe { isWEBP(self.raw()) };
    }
}

#[cfg(test)]
mod image_safe_test {
    use super::*;

    #[test]
    fn test_path_conversion() {
        let c_path = match path_to_cstring(Path::new("image.png")) {
            Ok(value) => value,
            Err(error) => panic!("path conversion failed: {}", error),
        };
        assert_eq!(c_path.as_bytes(), b"image.png", "got/want path bytes");
        let bad = path_to_cstring(Path::new("bad\0name.png"));
        assert!(bad.is_err(), "NUL path must fail");
        return;
    }

    #[test]
    fn test_safe_image_types_compile() {
        assert!(
            core::mem::size_of::<Surface<'static>>() > 0,
            "surface is sized"
        );
        assert_eq!(MAJOR_VERSION, 3, "got/want major");
        assert_eq!(MINOR_VERSION, 4, "got/want minor");
        assert_eq!(PATCHLEVEL, 10, "got/want patch");
        return;
    }
}
