use crate::*;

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
