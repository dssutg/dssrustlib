use crate::*;

/// SDL constant `SOFTWARE_RENDERER`.
pub const SOFTWARE_RENDERER: &str = "software";

/// SDL constant `GPU_RENDER`.
pub const GPU_RENDER: &str = "gpu";

/// SDL struct `Vertex`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    /// Vertex position, in SDL_Renderer coordinates
    pub position: FPoint,
    /// Vertex color
    pub color: FColor,
    /// Normalized texture coordinates, if needed
    pub tex_coord: FPoint,
}

/// SDL enum `TextureAccess`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TextureAccess {
    /// Enumerator `STATIC`.
    STATIC = 0,
    /// Changes rarely, not lockable
    STREAMING = 1,
    /// Changes frequently, lockable
    TARGET = 2,
}

/// SDL enum `TextureAddressMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TextureAddressMode {
    /// Enumerator `INVALID`.
    INVALID = -1,
    /// Enumerator `AUTO`.
    AUTO = 0,
    /// Wrapping is enabled if texture coordinates are outside [0, 1], this is the default
    CLAMP = 1,
    /// Texture coordinates are clamped to the [0, 1] range
    WRAP = 2,
}

/// SDL enum `RendererLogicalPresentation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum RendererLogicalPresentation {
    /// Enumerator `DISABLED`.
    DISABLED = 0,
    /// There is no logical size in effect
    STRETCH = 1,
    /// The rendered content is stretched to the output resolution
    LETTERBOX = 2,
    /// The rendered content is fit to the largest dimension and the other dimension is letterboxed with black bars
    OVERSCAN = 3,
    /// The rendered content is fit to the smallest dimension and the other dimension extends beyond the output bounds
    INTEGER_SCALE = 4,
}

/// SDL struct `Renderer`.
#[repr(C)]
pub struct Renderer {
    _private: [u8; 0],
}

/// SDL struct `Texture`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Texture {
    /// The format of the texture, read-only
    pub format: PixelFormat,
    /// The width of the texture, read-only.
    pub w: c_int,
    /// The height of the texture, read-only.
    pub h: c_int,
    /// Application reference count, used when freeing texture
    pub refcount: c_int,
}

/// SDL constant `PROP_RENDERER_CREATE_NAME_STRING`.
pub const PROP_RENDERER_CREATE_NAME_STRING: &str = "SDL.renderer.create.name";

/// SDL constant `PROP_RENDERER_CREATE_WINDOW_POINTER`.
pub const PROP_RENDERER_CREATE_WINDOW_POINTER: &str = "SDL.renderer.create.window";

/// SDL constant `PROP_RENDERER_CREATE_SURFACE_POINTER`.
pub const PROP_RENDERER_CREATE_SURFACE_POINTER: &str = "SDL.renderer.create.surface";

/// SDL constant `PROP_RENDERER_CREATE_OUTPUT_COLORSPACE_NUMBER`.
pub const PROP_RENDERER_CREATE_OUTPUT_COLORSPACE_NUMBER: &str =
    "SDL.renderer.create.output_colorspace";

/// SDL constant `PROP_RENDERER_CREATE_PRESENT_VSYNC_NUMBER`.
pub const PROP_RENDERER_CREATE_PRESENT_VSYNC_NUMBER: &str = "SDL.renderer.create.present_vsync";

/// SDL constant `PROP_RENDERER_CREATE_GPU_DEVICE_POINTER`.
pub const PROP_RENDERER_CREATE_GPU_DEVICE_POINTER: &str = "SDL.renderer.create.gpu.device";

/// SDL constant `PROP_RENDERER_CREATE_GPU_SHADERS_SPIRV_BOOLEAN`.
pub const PROP_RENDERER_CREATE_GPU_SHADERS_SPIRV_BOOLEAN: &str =
    "SDL.renderer.create.gpu.shaders_spirv";

/// SDL constant `PROP_RENDERER_CREATE_GPU_SHADERS_DXIL_BOOLEAN`.
pub const PROP_RENDERER_CREATE_GPU_SHADERS_DXIL_BOOLEAN: &str =
    "SDL.renderer.create.gpu.shaders_dxil";

/// SDL constant `PROP_RENDERER_CREATE_GPU_SHADERS_MSL_BOOLEAN`.
pub const PROP_RENDERER_CREATE_GPU_SHADERS_MSL_BOOLEAN: &str =
    "SDL.renderer.create.gpu.shaders_msl";

/// SDL constant `PROP_RENDERER_CREATE_VULKAN_INSTANCE_POINTER`.
pub const PROP_RENDERER_CREATE_VULKAN_INSTANCE_POINTER: &str =
    "SDL.renderer.create.vulkan.instance";

/// SDL constant `PROP_RENDERER_CREATE_VULKAN_SURFACE_NUMBER`.
pub const PROP_RENDERER_CREATE_VULKAN_SURFACE_NUMBER: &str = "SDL.renderer.create.vulkan.surface";

/// SDL constant `PROP_RENDERER_CREATE_VULKAN_PHYSICAL_DEVICE_POINTER`.
pub const PROP_RENDERER_CREATE_VULKAN_PHYSICAL_DEVICE_POINTER: &str =
    "SDL.renderer.create.vulkan.physical_device";

/// SDL constant `PROP_RENDERER_CREATE_VULKAN_DEVICE_POINTER`.
pub const PROP_RENDERER_CREATE_VULKAN_DEVICE_POINTER: &str = "SDL.renderer.create.vulkan.device";

/// SDL constant `PROP_RENDERER_CREATE_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER`.
pub const PROP_RENDERER_CREATE_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER: &str =
    "SDL.renderer.create.vulkan.graphics_queue_family_index";

/// SDL constant `PROP_RENDERER_CREATE_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER`.
pub const PROP_RENDERER_CREATE_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER: &str =
    "SDL.renderer.create.vulkan.present_queue_family_index";

/// SDL constant `PROP_RENDERER_NAME_STRING`.
pub const PROP_RENDERER_NAME_STRING: &str = "SDL.renderer.name";

/// SDL constant `PROP_RENDERER_WINDOW_POINTER`.
pub const PROP_RENDERER_WINDOW_POINTER: &str = "SDL.renderer.window";

/// SDL constant `PROP_RENDERER_SURFACE_POINTER`.
pub const PROP_RENDERER_SURFACE_POINTER: &str = "SDL.renderer.surface";

/// SDL constant `PROP_RENDERER_VSYNC_NUMBER`.
pub const PROP_RENDERER_VSYNC_NUMBER: &str = "SDL.renderer.vsync";

/// SDL constant `PROP_RENDERER_MAX_TEXTURE_SIZE_NUMBER`.
pub const PROP_RENDERER_MAX_TEXTURE_SIZE_NUMBER: &str = "SDL.renderer.max_texture_size";

/// SDL constant `PROP_RENDERER_TEXTURE_FORMATS_POINTER`.
pub const PROP_RENDERER_TEXTURE_FORMATS_POINTER: &str = "SDL.renderer.texture_formats";

/// SDL constant `PROP_RENDERER_TEXTURE_WRAPPING_BOOLEAN`.
pub const PROP_RENDERER_TEXTURE_WRAPPING_BOOLEAN: &str = "SDL.renderer.texture_wrapping";

/// SDL constant `PROP_RENDERER_OUTPUT_COLORSPACE_NUMBER`.
pub const PROP_RENDERER_OUTPUT_COLORSPACE_NUMBER: &str = "SDL.renderer.output_colorspace";

/// SDL constant `PROP_RENDERER_HDR_ENABLED_BOOLEAN`.
pub const PROP_RENDERER_HDR_ENABLED_BOOLEAN: &str = "SDL.renderer.HDR_enabled";

/// SDL constant `PROP_RENDERER_SDR_WHITE_POINT_FLOAT`.
pub const PROP_RENDERER_SDR_WHITE_POINT_FLOAT: &str = "SDL.renderer.SDR_white_point";

/// SDL constant `PROP_RENDERER_HDR_HEADROOM_FLOAT`.
pub const PROP_RENDERER_HDR_HEADROOM_FLOAT: &str = "SDL.renderer.HDR_headroom";

/// SDL constant `PROP_RENDERER_D3D9_DEVICE_POINTER`.
pub const PROP_RENDERER_D3D9_DEVICE_POINTER: &str = "SDL.renderer.d3d9.device";

/// SDL constant `PROP_RENDERER_D3D11_DEVICE_POINTER`.
pub const PROP_RENDERER_D3D11_DEVICE_POINTER: &str = "SDL.renderer.d3d11.device";

/// SDL constant `PROP_RENDERER_D3D11_SWAPCHAIN_POINTER`.
pub const PROP_RENDERER_D3D11_SWAPCHAIN_POINTER: &str = "SDL.renderer.d3d11.swap_chain";

/// SDL constant `PROP_RENDERER_D3D12_DEVICE_POINTER`.
pub const PROP_RENDERER_D3D12_DEVICE_POINTER: &str = "SDL.renderer.d3d12.device";

/// SDL constant `PROP_RENDERER_D3D12_SWAPCHAIN_POINTER`.
pub const PROP_RENDERER_D3D12_SWAPCHAIN_POINTER: &str = "SDL.renderer.d3d12.swap_chain";

/// SDL constant `PROP_RENDERER_D3D12_COMMAND_QUEUE_POINTER`.
pub const PROP_RENDERER_D3D12_COMMAND_QUEUE_POINTER: &str = "SDL.renderer.d3d12.command_queue";

/// SDL constant `PROP_RENDERER_VULKAN_INSTANCE_POINTER`.
pub const PROP_RENDERER_VULKAN_INSTANCE_POINTER: &str = "SDL.renderer.vulkan.instance";

/// SDL constant `PROP_RENDERER_VULKAN_SURFACE_NUMBER`.
pub const PROP_RENDERER_VULKAN_SURFACE_NUMBER: &str = "SDL.renderer.vulkan.surface";

/// SDL constant `PROP_RENDERER_VULKAN_PHYSICAL_DEVICE_POINTER`.
pub const PROP_RENDERER_VULKAN_PHYSICAL_DEVICE_POINTER: &str =
    "SDL.renderer.vulkan.physical_device";

/// SDL constant `PROP_RENDERER_VULKAN_DEVICE_POINTER`.
pub const PROP_RENDERER_VULKAN_DEVICE_POINTER: &str = "SDL.renderer.vulkan.device";

/// SDL constant `PROP_RENDERER_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER`.
pub const PROP_RENDERER_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER: &str =
    "SDL.renderer.vulkan.graphics_queue_family_index";

/// SDL constant `PROP_RENDERER_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER`.
pub const PROP_RENDERER_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER: &str =
    "SDL.renderer.vulkan.present_queue_family_index";

/// SDL constant `PROP_RENDERER_VULKAN_SWAPCHAIN_IMAGE_COUNT_NUMBER`.
pub const PROP_RENDERER_VULKAN_SWAPCHAIN_IMAGE_COUNT_NUMBER: &str =
    "SDL.renderer.vulkan.swapchain_image_count";

/// SDL constant `PROP_RENDERER_GPU_DEVICE_POINTER`.
pub const PROP_RENDERER_GPU_DEVICE_POINTER: &str = "SDL.renderer.gpu.device";

/// SDL constant `PROP_TEXTURE_CREATE_COLORSPACE_NUMBER`.
pub const PROP_TEXTURE_CREATE_COLORSPACE_NUMBER: &str = "SDL.texture.create.colorspace";

/// SDL constant `PROP_TEXTURE_CREATE_FORMAT_NUMBER`.
pub const PROP_TEXTURE_CREATE_FORMAT_NUMBER: &str = "SDL.texture.create.format";

/// SDL constant `PROP_TEXTURE_CREATE_ACCESS_NUMBER`.
pub const PROP_TEXTURE_CREATE_ACCESS_NUMBER: &str = "SDL.texture.create.access";

/// SDL constant `PROP_TEXTURE_CREATE_WIDTH_NUMBER`.
pub const PROP_TEXTURE_CREATE_WIDTH_NUMBER: &str = "SDL.texture.create.width";

/// SDL constant `PROP_TEXTURE_CREATE_HEIGHT_NUMBER`.
pub const PROP_TEXTURE_CREATE_HEIGHT_NUMBER: &str = "SDL.texture.create.height";

/// SDL constant `PROP_TEXTURE_CREATE_PALETTE_POINTER`.
pub const PROP_TEXTURE_CREATE_PALETTE_POINTER: &str = "SDL.texture.create.palette";

/// SDL constant `PROP_TEXTURE_CREATE_SDR_WHITE_POINT_FLOAT`.
pub const PROP_TEXTURE_CREATE_SDR_WHITE_POINT_FLOAT: &str = "SDL.texture.create.SDR_white_point";

/// SDL constant `PROP_TEXTURE_CREATE_HDR_HEADROOM_FLOAT`.
pub const PROP_TEXTURE_CREATE_HDR_HEADROOM_FLOAT: &str = "SDL.texture.create.HDR_headroom";

/// SDL constant `PROP_TEXTURE_CREATE_D3D11_TEXTURE_POINTER`.
pub const PROP_TEXTURE_CREATE_D3D11_TEXTURE_POINTER: &str = "SDL.texture.create.d3d11.texture";

/// SDL constant `PROP_TEXTURE_CREATE_D3D11_TEXTURE_U_POINTER`.
pub const PROP_TEXTURE_CREATE_D3D11_TEXTURE_U_POINTER: &str = "SDL.texture.create.d3d11.texture_u";

/// SDL constant `PROP_TEXTURE_CREATE_D3D11_TEXTURE_V_POINTER`.
pub const PROP_TEXTURE_CREATE_D3D11_TEXTURE_V_POINTER: &str = "SDL.texture.create.d3d11.texture_v";

/// SDL constant `PROP_TEXTURE_CREATE_D3D12_TEXTURE_POINTER`.
pub const PROP_TEXTURE_CREATE_D3D12_TEXTURE_POINTER: &str = "SDL.texture.create.d3d12.texture";

/// SDL constant `PROP_TEXTURE_CREATE_D3D12_TEXTURE_U_POINTER`.
pub const PROP_TEXTURE_CREATE_D3D12_TEXTURE_U_POINTER: &str = "SDL.texture.create.d3d12.texture_u";

/// SDL constant `PROP_TEXTURE_CREATE_D3D12_TEXTURE_V_POINTER`.
pub const PROP_TEXTURE_CREATE_D3D12_TEXTURE_V_POINTER: &str = "SDL.texture.create.d3d12.texture_v";

/// SDL constant `PROP_TEXTURE_CREATE_METAL_PIXELBUFFER_POINTER`.
pub const PROP_TEXTURE_CREATE_METAL_PIXELBUFFER_POINTER: &str =
    "SDL.texture.create.metal.pixelbuffer";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGL_TEXTURE_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGL_TEXTURE_NUMBER: &str = "SDL.texture.create.opengl.texture";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGL_TEXTURE_UV_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGL_TEXTURE_UV_NUMBER: &str =
    "SDL.texture.create.opengl.texture_uv";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGL_TEXTURE_U_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGL_TEXTURE_U_NUMBER: &str = "SDL.texture.create.opengl.texture_u";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGL_TEXTURE_V_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGL_TEXTURE_V_NUMBER: &str = "SDL.texture.create.opengl.texture_v";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_NUMBER: &str =
    "SDL.texture.create.opengles2.texture";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_UV_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_UV_NUMBER: &str =
    "SDL.texture.create.opengles2.texture_uv";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_U_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_U_NUMBER: &str =
    "SDL.texture.create.opengles2.texture_u";

/// SDL constant `PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_V_NUMBER`.
pub const PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_V_NUMBER: &str =
    "SDL.texture.create.opengles2.texture_v";

/// SDL constant `PROP_TEXTURE_CREATE_VULKAN_TEXTURE_NUMBER`.
pub const PROP_TEXTURE_CREATE_VULKAN_TEXTURE_NUMBER: &str = "SDL.texture.create.vulkan.texture";

/// SDL constant `PROP_TEXTURE_CREATE_VULKAN_LAYOUT_NUMBER`.
pub const PROP_TEXTURE_CREATE_VULKAN_LAYOUT_NUMBER: &str = "SDL.texture.create.vulkan.layout";

/// SDL constant `PROP_TEXTURE_CREATE_GPU_TEXTURE_POINTER`.
pub const PROP_TEXTURE_CREATE_GPU_TEXTURE_POINTER: &str = "SDL.texture.create.gpu.texture";

/// SDL constant `PROP_TEXTURE_CREATE_GPU_TEXTURE_UV_POINTER`.
pub const PROP_TEXTURE_CREATE_GPU_TEXTURE_UV_POINTER: &str = "SDL.texture.create.gpu.texture_uv";

/// SDL constant `PROP_TEXTURE_CREATE_GPU_TEXTURE_U_POINTER`.
pub const PROP_TEXTURE_CREATE_GPU_TEXTURE_U_POINTER: &str = "SDL.texture.create.gpu.texture_u";

/// SDL constant `PROP_TEXTURE_CREATE_GPU_TEXTURE_V_POINTER`.
pub const PROP_TEXTURE_CREATE_GPU_TEXTURE_V_POINTER: &str = "SDL.texture.create.gpu.texture_v";

/// SDL constant `PROP_TEXTURE_COLORSPACE_NUMBER`.
pub const PROP_TEXTURE_COLORSPACE_NUMBER: &str = "SDL.texture.colorspace";

/// SDL constant `PROP_TEXTURE_FORMAT_NUMBER`.
pub const PROP_TEXTURE_FORMAT_NUMBER: &str = "SDL.texture.format";

/// SDL constant `PROP_TEXTURE_ACCESS_NUMBER`.
pub const PROP_TEXTURE_ACCESS_NUMBER: &str = "SDL.texture.access";

/// SDL constant `PROP_TEXTURE_WIDTH_NUMBER`.
pub const PROP_TEXTURE_WIDTH_NUMBER: &str = "SDL.texture.width";

/// SDL constant `PROP_TEXTURE_HEIGHT_NUMBER`.
pub const PROP_TEXTURE_HEIGHT_NUMBER: &str = "SDL.texture.height";

/// SDL constant `PROP_TEXTURE_SDR_WHITE_POINT_FLOAT`.
pub const PROP_TEXTURE_SDR_WHITE_POINT_FLOAT: &str = "SDL.texture.SDR_white_point";

/// SDL constant `PROP_TEXTURE_HDR_HEADROOM_FLOAT`.
pub const PROP_TEXTURE_HDR_HEADROOM_FLOAT: &str = "SDL.texture.HDR_headroom";

/// SDL constant `PROP_TEXTURE_D3D11_TEXTURE_POINTER`.
pub const PROP_TEXTURE_D3D11_TEXTURE_POINTER: &str = "SDL.texture.d3d11.texture";

/// SDL constant `PROP_TEXTURE_D3D11_TEXTURE_U_POINTER`.
pub const PROP_TEXTURE_D3D11_TEXTURE_U_POINTER: &str = "SDL.texture.d3d11.texture_u";

/// SDL constant `PROP_TEXTURE_D3D11_TEXTURE_V_POINTER`.
pub const PROP_TEXTURE_D3D11_TEXTURE_V_POINTER: &str = "SDL.texture.d3d11.texture_v";

/// SDL constant `PROP_TEXTURE_D3D12_TEXTURE_POINTER`.
pub const PROP_TEXTURE_D3D12_TEXTURE_POINTER: &str = "SDL.texture.d3d12.texture";

/// SDL constant `PROP_TEXTURE_D3D12_TEXTURE_U_POINTER`.
pub const PROP_TEXTURE_D3D12_TEXTURE_U_POINTER: &str = "SDL.texture.d3d12.texture_u";

/// SDL constant `PROP_TEXTURE_D3D12_TEXTURE_V_POINTER`.
pub const PROP_TEXTURE_D3D12_TEXTURE_V_POINTER: &str = "SDL.texture.d3d12.texture_v";

/// SDL constant `PROP_TEXTURE_OPENGL_TEXTURE_NUMBER`.
pub const PROP_TEXTURE_OPENGL_TEXTURE_NUMBER: &str = "SDL.texture.opengl.texture";

/// SDL constant `PROP_TEXTURE_OPENGL_TEXTURE_UV_NUMBER`.
pub const PROP_TEXTURE_OPENGL_TEXTURE_UV_NUMBER: &str = "SDL.texture.opengl.texture_uv";

/// SDL constant `PROP_TEXTURE_OPENGL_TEXTURE_U_NUMBER`.
pub const PROP_TEXTURE_OPENGL_TEXTURE_U_NUMBER: &str = "SDL.texture.opengl.texture_u";

/// SDL constant `PROP_TEXTURE_OPENGL_TEXTURE_V_NUMBER`.
pub const PROP_TEXTURE_OPENGL_TEXTURE_V_NUMBER: &str = "SDL.texture.opengl.texture_v";

/// SDL constant `PROP_TEXTURE_OPENGL_TEXTURE_TARGET_NUMBER`.
pub const PROP_TEXTURE_OPENGL_TEXTURE_TARGET_NUMBER: &str = "SDL.texture.opengl.target";

/// SDL constant `PROP_TEXTURE_OPENGL_TEX_W_FLOAT`.
pub const PROP_TEXTURE_OPENGL_TEX_W_FLOAT: &str = "SDL.texture.opengl.tex_w";

/// SDL constant `PROP_TEXTURE_OPENGL_TEX_H_FLOAT`.
pub const PROP_TEXTURE_OPENGL_TEX_H_FLOAT: &str = "SDL.texture.opengl.tex_h";

/// SDL constant `PROP_TEXTURE_OPENGLES2_TEXTURE_NUMBER`.
pub const PROP_TEXTURE_OPENGLES2_TEXTURE_NUMBER: &str = "SDL.texture.opengles2.texture";

/// SDL constant `PROP_TEXTURE_OPENGLES2_TEXTURE_UV_NUMBER`.
pub const PROP_TEXTURE_OPENGLES2_TEXTURE_UV_NUMBER: &str = "SDL.texture.opengles2.texture_uv";

/// SDL constant `PROP_TEXTURE_OPENGLES2_TEXTURE_U_NUMBER`.
pub const PROP_TEXTURE_OPENGLES2_TEXTURE_U_NUMBER: &str = "SDL.texture.opengles2.texture_u";

/// SDL constant `PROP_TEXTURE_OPENGLES2_TEXTURE_V_NUMBER`.
pub const PROP_TEXTURE_OPENGLES2_TEXTURE_V_NUMBER: &str = "SDL.texture.opengles2.texture_v";

/// SDL constant `PROP_TEXTURE_OPENGLES2_TEXTURE_TARGET_NUMBER`.
pub const PROP_TEXTURE_OPENGLES2_TEXTURE_TARGET_NUMBER: &str = "SDL.texture.opengles2.target";

/// SDL constant `PROP_TEXTURE_VULKAN_TEXTURE_NUMBER`.
pub const PROP_TEXTURE_VULKAN_TEXTURE_NUMBER: &str = "SDL.texture.vulkan.texture";

/// SDL constant `PROP_TEXTURE_GPU_TEXTURE_POINTER`.
pub const PROP_TEXTURE_GPU_TEXTURE_POINTER: &str = "SDL.texture.gpu.texture";

/// SDL constant `PROP_TEXTURE_GPU_TEXTURE_UV_POINTER`.
pub const PROP_TEXTURE_GPU_TEXTURE_UV_POINTER: &str = "SDL.texture.gpu.texture_uv";

/// SDL constant `PROP_TEXTURE_GPU_TEXTURE_U_POINTER`.
pub const PROP_TEXTURE_GPU_TEXTURE_U_POINTER: &str = "SDL.texture.gpu.texture_u";

/// SDL constant `PROP_TEXTURE_GPU_TEXTURE_V_POINTER`.
pub const PROP_TEXTURE_GPU_TEXTURE_V_POINTER: &str = "SDL.texture.gpu.texture_v";

/// SDL constant `RENDERER_VSYNC_DISABLED`.
pub const RENDERER_VSYNC_DISABLED: i32 = 0;

/// SDL constant `RENDERER_VSYNC_ADAPTIVE`.
pub const RENDERER_VSYNC_ADAPTIVE: i32 = -1;

/// SDL constant `DEBUG_TEXT_FONT_CHARACTER_SIZE`.
pub const DEBUG_TEXT_FONT_CHARACTER_SIZE: i32 = 8;

/// SDL struct `GPURenderStateCreateInfo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GPURenderStateCreateInfo {
    /// The fragment shader to use when this render state is active
    pub fragment_shader: *mut GPUShader,
    /// The number of additional fragment samplers to bind when this render state is active
    pub num_sampler_bindings: i32,
    /// Additional fragment samplers to bind when this render state is active
    pub sampler_bindings: *mut GPUTextureSamplerBinding,
    /// The number of storage textures to bind when this render state is active
    pub num_storage_textures: i32,
    /// Storage textures to bind when this render state is active
    pub storage_textures: *mut *mut GPUTexture,
    /// The number of storage buffers to bind when this render state is active
    pub num_storage_buffers: i32,
    /// Storage buffers to bind when this render state is active
    pub storage_buffers: *mut *mut GPUBuffer,
    /// A properties ID for extensions. Should be 0 if no extensions are needed.
    pub props: PropertiesID,
}

/// SDL struct `GPURenderState`.
#[repr(C)]
pub struct GPURenderState {
    _private: [u8; 0],
}

unsafe extern "C" {
    /// SDL C binding `SDL_GetNumRenderDrivers`.
    #[link_name = "SDL_GetNumRenderDrivers"]
    pub fn GetNumRenderDrivers() -> c_int;
    /// SDL C binding `SDL_GetRenderDriver`.
    #[link_name = "SDL_GetRenderDriver"]
    pub fn GetRenderDriver(index: c_int) -> *const c_char;
    /// SDL C binding `SDL_CreateRenderer`.
    #[link_name = "SDL_CreateRenderer"]
    pub fn CreateRenderer(window: *mut Window, name: *const c_char) -> *mut Renderer;
    /// SDL C binding `SDL_CreateRendererWithProperties`.
    #[link_name = "SDL_CreateRendererWithProperties"]
    pub fn CreateRendererWithProperties(props: PropertiesID) -> *mut Renderer;
    /// SDL C binding `SDL_CreateGPURenderer`.
    #[link_name = "SDL_CreateGPURenderer"]
    pub fn CreateGPURenderer(device: *mut GPUDevice, window: *mut Window) -> *mut Renderer;
    /// SDL C binding `SDL_GetGPURendererDevice`.
    #[link_name = "SDL_GetGPURendererDevice"]
    pub fn GetGPURendererDevice(device: *mut Renderer) -> *mut GPUDevice;
    /// SDL C binding `SDL_CreateSoftwareRenderer`.
    #[link_name = "SDL_CreateSoftwareRenderer"]
    pub fn CreateSoftwareRenderer(surface: *mut Surface) -> *mut Renderer;
    /// SDL C binding `SDL_GetRenderer`.
    #[link_name = "SDL_GetRenderer"]
    pub fn GetRenderer(window: *mut Window) -> *mut Renderer;
    /// SDL C binding `SDL_GetRenderWindow`.
    #[link_name = "SDL_GetRenderWindow"]
    pub fn GetRenderWindow(renderer: *mut Renderer) -> *mut Window;
    /// SDL C binding `SDL_GetRendererName`.
    #[link_name = "SDL_GetRendererName"]
    pub fn GetRendererName(renderer: *mut Renderer) -> *const c_char;
    /// SDL C binding `SDL_GetRendererProperties`.
    #[link_name = "SDL_GetRendererProperties"]
    pub fn GetRendererProperties(renderer: *mut Renderer) -> PropertiesID;
    /// SDL C binding `SDL_CreateTexture`.
    #[link_name = "SDL_CreateTexture"]
    pub fn CreateTexture(
        renderer: *mut Renderer,
        format: PixelFormat,
        access: TextureAccess,
        w: c_int,
        h: c_int,
    ) -> *mut Texture;
    /// SDL C binding `SDL_CreateTextureFromSurface`.
    #[link_name = "SDL_CreateTextureFromSurface"]
    pub fn CreateTextureFromSurface(renderer: *mut Renderer, surface: *mut Surface)
        -> *mut Texture;
    /// SDL C binding `SDL_CreateTextureWithProperties`.
    #[link_name = "SDL_CreateTextureWithProperties"]
    pub fn CreateTextureWithProperties(
        renderer: *mut Renderer,
        props: PropertiesID,
    ) -> *mut Texture;
    /// SDL C binding `SDL_GetTextureProperties`.
    #[link_name = "SDL_GetTextureProperties"]
    pub fn GetTextureProperties(texture: *mut Texture) -> PropertiesID;
    /// SDL C binding `SDL_GetRendererFromTexture`.
    #[link_name = "SDL_GetRendererFromTexture"]
    pub fn GetRendererFromTexture(texture: *mut Texture) -> *mut Renderer;
    /// SDL C binding `SDL_GetRenderTarget`.
    #[link_name = "SDL_GetRenderTarget"]
    pub fn GetRenderTarget(renderer: *mut Renderer) -> *mut Texture;
    /// SDL C binding `SDL_RenderViewportSet`.
    #[link_name = "SDL_RenderViewportSet"]
    pub fn RenderViewportSet(renderer: *mut Renderer) -> bool;
    /// SDL C binding `SDL_RenderClipEnabled`.
    #[link_name = "SDL_RenderClipEnabled"]
    pub fn RenderClipEnabled(renderer: *mut Renderer) -> bool;
    /// SDL C binding `SDL_RenderReadPixels`.
    #[link_name = "SDL_RenderReadPixels"]
    pub fn RenderReadPixels(renderer: *mut Renderer, rect: *mut Rect) -> *mut Surface;
    /// SDL C binding `SDL_GetRenderMetalLayer`.
    #[link_name = "SDL_GetRenderMetalLayer"]
    pub fn GetRenderMetalLayer(renderer: *mut Renderer) -> *mut c_void;
    /// SDL C binding `SDL_GetRenderMetalCommandEncoder`.
    #[link_name = "SDL_GetRenderMetalCommandEncoder"]
    pub fn GetRenderMetalCommandEncoder(renderer: *mut Renderer) -> *mut c_void;
    /// SDL C binding `SDL_CreateWindowAndRenderer`.
    #[link_name = "SDL_CreateWindowAndRenderer"]
    pub fn CreateWindowAndRenderer(
        title: *const c_char,
        width: c_int,
        height: c_int,
        window_flags: WindowFlags,
        window: *mut *mut Window,
        renderer: *mut *mut Renderer,
    ) -> bool;
    /// SDL C binding `SDL_GetRenderOutputSize`.
    #[link_name = "SDL_GetRenderOutputSize"]
    pub fn GetRenderOutputSize(renderer: *mut Renderer, w: *mut c_int, h: *mut c_int) -> bool;
    /// SDL C binding `SDL_GetCurrentRenderOutputSize`.
    #[link_name = "SDL_GetCurrentRenderOutputSize"]
    pub fn GetCurrentRenderOutputSize(
        renderer: *mut Renderer,
        w: *mut c_int,
        h: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_GetTextureSize`.
    #[link_name = "SDL_GetTextureSize"]
    pub fn GetTextureSize(texture: *mut Texture, w: *mut f32, h: *mut f32) -> bool;
    /// SDL C binding `SDL_SetTexturePalette`.
    #[link_name = "SDL_SetTexturePalette"]
    pub fn SetTexturePalette(texture: *mut Texture, palette: *mut Palette) -> bool;
    /// SDL C binding `SDL_GetTexturePalette`.
    #[link_name = "SDL_GetTexturePalette"]
    pub fn GetTexturePalette(texture: *mut Texture) -> *mut Palette;
    /// SDL C binding `SDL_SetTextureColorMod`.
    #[link_name = "SDL_SetTextureColorMod"]
    pub fn SetTextureColorMod(texture: *mut Texture, r: u8, g: u8, b: u8) -> bool;
    /// SDL C binding `SDL_SetTextureColorModFloat`.
    #[link_name = "SDL_SetTextureColorModFloat"]
    pub fn SetTextureColorModFloat(texture: *mut Texture, r: f32, g: f32, b: f32) -> bool;
    /// SDL C binding `SDL_GetTextureColorMod`.
    #[link_name = "SDL_GetTextureColorMod"]
    pub fn GetTextureColorMod(texture: *mut Texture, r: *mut u8, g: *mut u8, b: *mut u8) -> bool;
    /// SDL C binding `SDL_GetTextureColorModFloat`.
    #[link_name = "SDL_GetTextureColorModFloat"]
    pub fn GetTextureColorModFloat(
        texture: *mut Texture,
        r: *mut f32,
        g: *mut f32,
        b: *mut f32,
    ) -> bool;
    /// SDL C binding `SDL_SetTextureAlphaMod`.
    #[link_name = "SDL_SetTextureAlphaMod"]
    pub fn SetTextureAlphaMod(texture: *mut Texture, alpha: u8) -> bool;
    /// SDL C binding `SDL_SetTextureAlphaModFloat`.
    #[link_name = "SDL_SetTextureAlphaModFloat"]
    pub fn SetTextureAlphaModFloat(texture: *mut Texture, alpha: f32) -> bool;
    /// SDL C binding `SDL_GetTextureAlphaMod`.
    #[link_name = "SDL_GetTextureAlphaMod"]
    pub fn GetTextureAlphaMod(texture: *mut Texture, alpha: *mut u8) -> bool;
    /// SDL C binding `SDL_GetTextureAlphaModFloat`.
    #[link_name = "SDL_GetTextureAlphaModFloat"]
    pub fn GetTextureAlphaModFloat(texture: *mut Texture, alpha: *mut f32) -> bool;
    /// SDL C binding `SDL_SetTextureBlendMode`.
    #[link_name = "SDL_SetTextureBlendMode"]
    pub fn SetTextureBlendMode(texture: *mut Texture, blendMode: BlendMode) -> bool;
    /// SDL C binding `SDL_GetTextureBlendMode`.
    #[link_name = "SDL_GetTextureBlendMode"]
    pub fn GetTextureBlendMode(texture: *mut Texture, blendMode: *mut BlendMode) -> bool;
    /// SDL C binding `SDL_SetTextureScaleMode`.
    #[link_name = "SDL_SetTextureScaleMode"]
    pub fn SetTextureScaleMode(texture: *mut Texture, scaleMode: ScaleMode) -> bool;
    /// SDL C binding `SDL_GetTextureScaleMode`.
    #[link_name = "SDL_GetTextureScaleMode"]
    pub fn GetTextureScaleMode(texture: *mut Texture, scaleMode: *mut ScaleMode) -> bool;
    /// SDL C binding `SDL_UpdateTexture`.
    #[link_name = "SDL_UpdateTexture"]
    pub fn UpdateTexture(
        texture: *mut Texture,
        rect: *mut Rect,
        pixels: *mut c_void,
        pitch: c_int,
    ) -> bool;
    /// SDL C binding `SDL_UpdateYUVTexture`.
    #[link_name = "SDL_UpdateYUVTexture"]
    pub fn UpdateYUVTexture(
        texture: *mut Texture,
        rect: *mut Rect,
        Yplane: *mut u8,
        Ypitch: c_int,
        Uplane: *mut u8,
        Upitch: c_int,
        Vplane: *mut u8,
        Vpitch: c_int,
    ) -> bool;
    /// SDL C binding `SDL_UpdateNVTexture`.
    #[link_name = "SDL_UpdateNVTexture"]
    pub fn UpdateNVTexture(
        texture: *mut Texture,
        rect: *mut Rect,
        Yplane: *mut u8,
        Ypitch: c_int,
        UVplane: *mut u8,
        UVpitch: c_int,
    ) -> bool;
    /// SDL C binding `SDL_LockTexture`.
    #[link_name = "SDL_LockTexture"]
    pub fn LockTexture(
        texture: *mut Texture,
        rect: *mut Rect,
        pixels: *mut *mut c_void,
        pitch: *mut c_int,
    ) -> bool;
    /// SDL C binding `SDL_LockTextureToSurface`.
    #[link_name = "SDL_LockTextureToSurface"]
    pub fn LockTextureToSurface(
        texture: *mut Texture,
        rect: *mut Rect,
        surface: *mut *mut Surface,
    ) -> bool;
    /// SDL C binding `SDL_UnlockTexture`.
    #[link_name = "SDL_UnlockTexture"]
    pub fn UnlockTexture(texture: *mut Texture);
    /// SDL C binding `SDL_SetRenderTarget`.
    #[link_name = "SDL_SetRenderTarget"]
    pub fn SetRenderTarget(renderer: *mut Renderer, texture: *mut Texture) -> bool;
    /// SDL C binding `SDL_SetRenderLogicalPresentation`.
    #[link_name = "SDL_SetRenderLogicalPresentation"]
    pub fn SetRenderLogicalPresentation(
        renderer: *mut Renderer,
        w: c_int,
        h: c_int,
        mode: RendererLogicalPresentation,
    ) -> bool;
    /// SDL C binding `SDL_GetRenderLogicalPresentation`.
    #[link_name = "SDL_GetRenderLogicalPresentation"]
    pub fn GetRenderLogicalPresentation(
        renderer: *mut Renderer,
        w: *mut c_int,
        h: *mut c_int,
        mode: *mut RendererLogicalPresentation,
    ) -> bool;
    /// SDL C binding `SDL_GetRenderLogicalPresentationRect`.
    #[link_name = "SDL_GetRenderLogicalPresentationRect"]
    pub fn GetRenderLogicalPresentationRect(renderer: *mut Renderer, rect: *mut FRect) -> bool;
    /// SDL C binding `SDL_RenderCoordinatesFromWindow`.
    #[link_name = "SDL_RenderCoordinatesFromWindow"]
    pub fn RenderCoordinatesFromWindow(
        renderer: *mut Renderer,
        window_x: f32,
        window_y: f32,
        x: *mut f32,
        y: *mut f32,
    ) -> bool;
    /// SDL C binding `SDL_RenderCoordinatesToWindow`.
    #[link_name = "SDL_RenderCoordinatesToWindow"]
    pub fn RenderCoordinatesToWindow(
        renderer: *mut Renderer,
        x: f32,
        y: f32,
        window_x: *mut f32,
        window_y: *mut f32,
    ) -> bool;
    /// SDL C binding `SDL_ConvertEventToRenderCoordinates`.
    #[link_name = "SDL_ConvertEventToRenderCoordinates"]
    pub fn ConvertEventToRenderCoordinates(renderer: *mut Renderer, event: *mut Event) -> bool;
    /// SDL C binding `SDL_SetRenderViewport`.
    #[link_name = "SDL_SetRenderViewport"]
    pub fn SetRenderViewport(renderer: *mut Renderer, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetRenderViewport`.
    #[link_name = "SDL_GetRenderViewport"]
    pub fn GetRenderViewport(renderer: *mut Renderer, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetRenderSafeArea`.
    #[link_name = "SDL_GetRenderSafeArea"]
    pub fn GetRenderSafeArea(renderer: *mut Renderer, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_SetRenderClipRect`.
    #[link_name = "SDL_SetRenderClipRect"]
    pub fn SetRenderClipRect(renderer: *mut Renderer, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_GetRenderClipRect`.
    #[link_name = "SDL_GetRenderClipRect"]
    pub fn GetRenderClipRect(renderer: *mut Renderer, rect: *mut Rect) -> bool;
    /// SDL C binding `SDL_SetRenderScale`.
    #[link_name = "SDL_SetRenderScale"]
    pub fn SetRenderScale(renderer: *mut Renderer, scaleX: f32, scaleY: f32) -> bool;
    /// SDL C binding `SDL_GetRenderScale`.
    #[link_name = "SDL_GetRenderScale"]
    pub fn GetRenderScale(renderer: *mut Renderer, scaleX: *mut f32, scaleY: *mut f32) -> bool;
    /// SDL C binding `SDL_SetRenderDrawColor`.
    #[link_name = "SDL_SetRenderDrawColor"]
    pub fn SetRenderDrawColor(renderer: *mut Renderer, r: u8, g: u8, b: u8, a: u8) -> bool;
    /// SDL C binding `SDL_SetRenderDrawColorFloat`.
    #[link_name = "SDL_SetRenderDrawColorFloat"]
    pub fn SetRenderDrawColorFloat(renderer: *mut Renderer, r: f32, g: f32, b: f32, a: f32)
        -> bool;
    /// SDL C binding `SDL_GetRenderDrawColor`.
    #[link_name = "SDL_GetRenderDrawColor"]
    pub fn GetRenderDrawColor(
        renderer: *mut Renderer,
        r: *mut u8,
        g: *mut u8,
        b: *mut u8,
        a: *mut u8,
    ) -> bool;
    /// SDL C binding `SDL_GetRenderDrawColorFloat`.
    #[link_name = "SDL_GetRenderDrawColorFloat"]
    pub fn GetRenderDrawColorFloat(
        renderer: *mut Renderer,
        r: *mut f32,
        g: *mut f32,
        b: *mut f32,
        a: *mut f32,
    ) -> bool;
    /// SDL C binding `SDL_SetRenderColorScale`.
    #[link_name = "SDL_SetRenderColorScale"]
    pub fn SetRenderColorScale(renderer: *mut Renderer, scale: f32) -> bool;
    /// SDL C binding `SDL_GetRenderColorScale`.
    #[link_name = "SDL_GetRenderColorScale"]
    pub fn GetRenderColorScale(renderer: *mut Renderer, scale: *mut f32) -> bool;
    /// SDL C binding `SDL_SetRenderDrawBlendMode`.
    #[link_name = "SDL_SetRenderDrawBlendMode"]
    pub fn SetRenderDrawBlendMode(renderer: *mut Renderer, blendMode: BlendMode) -> bool;
    /// SDL C binding `SDL_GetRenderDrawBlendMode`.
    #[link_name = "SDL_GetRenderDrawBlendMode"]
    pub fn GetRenderDrawBlendMode(renderer: *mut Renderer, blendMode: *mut BlendMode) -> bool;
    /// SDL C binding `SDL_RenderClear`.
    #[link_name = "SDL_RenderClear"]
    pub fn RenderClear(renderer: *mut Renderer) -> bool;
    /// SDL C binding `SDL_RenderPoint`.
    #[link_name = "SDL_RenderPoint"]
    pub fn RenderPoint(renderer: *mut Renderer, x: f32, y: f32) -> bool;
    /// SDL C binding `SDL_RenderPoints`.
    #[link_name = "SDL_RenderPoints"]
    pub fn RenderPoints(renderer: *mut Renderer, points: *mut FPoint, count: c_int) -> bool;
    /// SDL C binding `SDL_RenderLine`.
    #[link_name = "SDL_RenderLine"]
    pub fn RenderLine(renderer: *mut Renderer, x1: f32, y1: f32, x2: f32, y2: f32) -> bool;
    /// SDL C binding `SDL_RenderLines`.
    #[link_name = "SDL_RenderLines"]
    pub fn RenderLines(renderer: *mut Renderer, points: *mut FPoint, count: c_int) -> bool;
    /// SDL C binding `SDL_RenderRect`.
    #[link_name = "SDL_RenderRect"]
    pub fn RenderRect(renderer: *mut Renderer, rect: *mut FRect) -> bool;
    /// SDL C binding `SDL_RenderRects`.
    #[link_name = "SDL_RenderRects"]
    pub fn RenderRects(renderer: *mut Renderer, rects: *mut FRect, count: c_int) -> bool;
    /// SDL C binding `SDL_RenderFillRect`.
    #[link_name = "SDL_RenderFillRect"]
    pub fn RenderFillRect(renderer: *mut Renderer, rect: *mut FRect) -> bool;
    /// SDL C binding `SDL_RenderFillRects`.
    #[link_name = "SDL_RenderFillRects"]
    pub fn RenderFillRects(renderer: *mut Renderer, rects: *mut FRect, count: c_int) -> bool;
    /// SDL C binding `SDL_RenderTexture`.
    #[link_name = "SDL_RenderTexture"]
    pub fn RenderTexture(
        renderer: *mut Renderer,
        texture: *mut Texture,
        srcrect: *mut FRect,
        dstrect: *mut FRect,
    ) -> bool;
    /// SDL C binding `SDL_RenderTextureRotated`.
    #[link_name = "SDL_RenderTextureRotated"]
    pub fn RenderTextureRotated(
        renderer: *mut Renderer,
        texture: *mut Texture,
        srcrect: *mut FRect,
        dstrect: *mut FRect,
        angle: f64,
        center: *mut FPoint,
        flip: FlipMode,
    ) -> bool;
    /// SDL C binding `SDL_RenderTextureAffine`.
    #[link_name = "SDL_RenderTextureAffine"]
    pub fn RenderTextureAffine(
        renderer: *mut Renderer,
        texture: *mut Texture,
        srcrect: *mut FRect,
        origin: *mut FPoint,
        right: *mut FPoint,
        down: *mut FPoint,
    ) -> bool;
    /// SDL C binding `SDL_RenderTextureTiled`.
    #[link_name = "SDL_RenderTextureTiled"]
    pub fn RenderTextureTiled(
        renderer: *mut Renderer,
        texture: *mut Texture,
        srcrect: *mut FRect,
        scale: f32,
        dstrect: *mut FRect,
    ) -> bool;
    /// SDL C binding `SDL_RenderTexture9Grid`.
    #[link_name = "SDL_RenderTexture9Grid"]
    pub fn RenderTexture9Grid(
        renderer: *mut Renderer,
        texture: *mut Texture,
        srcrect: *mut FRect,
        left_width: f32,
        right_width: f32,
        top_height: f32,
        bottom_height: f32,
        scale: f32,
        dstrect: *mut FRect,
    ) -> bool;
    /// SDL C binding `SDL_RenderTexture9GridTiled`.
    #[link_name = "SDL_RenderTexture9GridTiled"]
    pub fn RenderTexture9GridTiled(
        renderer: *mut Renderer,
        texture: *mut Texture,
        srcrect: *mut FRect,
        left_width: f32,
        right_width: f32,
        top_height: f32,
        bottom_height: f32,
        scale: f32,
        dstrect: *mut FRect,
        tileScale: f32,
    ) -> bool;
    /// SDL C binding `SDL_RenderGeometry`.
    #[link_name = "SDL_RenderGeometry"]
    pub fn RenderGeometry(
        renderer: *mut Renderer,
        texture: *mut Texture,
        vertices: *mut Vertex,
        num_vertices: c_int,
        indices: *mut c_int,
        num_indices: c_int,
    ) -> bool;
    /// SDL C binding `SDL_RenderGeometryRaw`.
    #[link_name = "SDL_RenderGeometryRaw"]
    pub fn RenderGeometryRaw(
        renderer: *mut Renderer,
        texture: *mut Texture,
        xy: *mut f32,
        xy_stride: c_int,
        color: *mut FColor,
        color_stride: c_int,
        uv: *mut f32,
        uv_stride: c_int,
        num_vertices: c_int,
        indices: *mut c_void,
        num_indices: c_int,
        size_indices: c_int,
    ) -> bool;
    /// SDL C binding `SDL_SetRenderTextureAddressMode`.
    #[link_name = "SDL_SetRenderTextureAddressMode"]
    pub fn SetRenderTextureAddressMode(
        renderer: *mut Renderer,
        u_mode: TextureAddressMode,
        v_mode: TextureAddressMode,
    ) -> bool;
    /// SDL C binding `SDL_GetRenderTextureAddressMode`.
    #[link_name = "SDL_GetRenderTextureAddressMode"]
    pub fn GetRenderTextureAddressMode(
        renderer: *mut Renderer,
        u_mode: *mut TextureAddressMode,
        v_mode: *mut TextureAddressMode,
    ) -> bool;
    /// SDL C binding `SDL_RenderPresent`.
    #[link_name = "SDL_RenderPresent"]
    pub fn RenderPresent(renderer: *mut Renderer) -> bool;
    /// SDL C binding `SDL_DestroyTexture`.
    #[link_name = "SDL_DestroyTexture"]
    pub fn DestroyTexture(texture: *mut Texture);
    /// SDL C binding `SDL_DestroyRenderer`.
    #[link_name = "SDL_DestroyRenderer"]
    pub fn DestroyRenderer(renderer: *mut Renderer);
    /// SDL C binding `SDL_FlushRenderer`.
    #[link_name = "SDL_FlushRenderer"]
    pub fn FlushRenderer(renderer: *mut Renderer) -> bool;
    /// SDL C binding `SDL_AddVulkanRenderSemaphores`.
    #[link_name = "SDL_AddVulkanRenderSemaphores"]
    pub fn AddVulkanRenderSemaphores(
        renderer: *mut Renderer,
        wait_stage_mask: u32,
        wait_semaphore: i64,
        signal_semaphore: i64,
    ) -> bool;
    /// SDL C binding `SDL_SetRenderVSync`.
    #[link_name = "SDL_SetRenderVSync"]
    pub fn SetRenderVSync(renderer: *mut Renderer, vsync: c_int) -> bool;
    /// SDL C binding `SDL_GetRenderVSync`.
    #[link_name = "SDL_GetRenderVSync"]
    pub fn GetRenderVSync(renderer: *mut Renderer, vsync: *mut c_int) -> bool;
    /// SDL C binding `SDL_RenderDebugText`.
    #[link_name = "SDL_RenderDebugText"]
    pub fn RenderDebugText(renderer: *mut Renderer, x: f32, y: f32, str: *const c_char) -> bool;
    /// SDL C binding `SDL_RenderDebugTextFormat`.
    #[link_name = "SDL_RenderDebugTextFormat"]
    pub fn RenderDebugTextFormat(
        renderer: *mut Renderer,
        x: f32,
        y: f32,
        fmt: *const c_char,
        ...
    ) -> bool;
    /// SDL C binding `SDL_SetDefaultTextureScaleMode`.
    #[link_name = "SDL_SetDefaultTextureScaleMode"]
    pub fn SetDefaultTextureScaleMode(renderer: *mut Renderer, scaleMode: ScaleMode) -> bool;
    /// SDL C binding `SDL_GetDefaultTextureScaleMode`.
    #[link_name = "SDL_GetDefaultTextureScaleMode"]
    pub fn GetDefaultTextureScaleMode(renderer: *mut Renderer, scaleMode: *mut ScaleMode) -> bool;
    /// SDL C binding `SDL_CreateGPURenderState`.
    #[link_name = "SDL_CreateGPURenderState"]
    pub fn CreateGPURenderState(
        renderer: *mut Renderer,
        createinfo: *mut GPURenderStateCreateInfo,
    ) -> *mut GPURenderState;
    /// SDL C binding `SDL_SetGPURenderStateFragmentUniforms`.
    #[link_name = "SDL_SetGPURenderStateFragmentUniforms"]
    pub fn SetGPURenderStateFragmentUniforms(
        state: *mut GPURenderState,
        slot_index: u32,
        data: *mut c_void,
        length: u32,
    ) -> bool;
    /// SDL C binding `SDL_SetGPURenderState`.
    #[link_name = "SDL_SetGPURenderState"]
    pub fn SetGPURenderState(renderer: *mut Renderer, state: *mut GPURenderState) -> bool;
    /// SDL C binding `SDL_DestroyGPURenderState`.
    #[link_name = "SDL_DestroyGPURenderState"]
    pub fn DestroyGPURenderState(renderer: *mut GPURenderState);
}
