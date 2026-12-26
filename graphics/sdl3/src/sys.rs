#![allow(missing_docs)]
//! Compatibility paths mirroring the C-style sys module names.
//!
//! Each module re-exports the raw bindings and adds SDL_-prefixed aliases.
#![allow(missing_docs)]

pub mod gpu {
    pub use crate::sdl3_gpu::AcquireGPUCommandBuffer as SDL_AcquireGPUCommandBuffer;
    pub use crate::sdl3_gpu::AcquireGPUSwapchainTexture as SDL_AcquireGPUSwapchainTexture;
    pub use crate::sdl3_gpu::BeginGPUComputePass as SDL_BeginGPUComputePass;
    pub use crate::sdl3_gpu::BeginGPUCopyPass as SDL_BeginGPUCopyPass;
    pub use crate::sdl3_gpu::BeginGPURenderPass as SDL_BeginGPURenderPass;
    pub use crate::sdl3_gpu::BindGPUComputePipeline as SDL_BindGPUComputePipeline;
    pub use crate::sdl3_gpu::BindGPUComputeSamplers as SDL_BindGPUComputeSamplers;
    pub use crate::sdl3_gpu::BindGPUComputeStorageBuffers as SDL_BindGPUComputeStorageBuffers;
    pub use crate::sdl3_gpu::BindGPUComputeStorageTextures as SDL_BindGPUComputeStorageTextures;
    pub use crate::sdl3_gpu::BindGPUFragmentSamplers as SDL_BindGPUFragmentSamplers;
    pub use crate::sdl3_gpu::BindGPUFragmentStorageBuffers as SDL_BindGPUFragmentStorageBuffers;
    pub use crate::sdl3_gpu::BindGPUFragmentStorageTextures as SDL_BindGPUFragmentStorageTextures;
    pub use crate::sdl3_gpu::BindGPUGraphicsPipeline as SDL_BindGPUGraphicsPipeline;
    pub use crate::sdl3_gpu::BindGPUIndexBuffer as SDL_BindGPUIndexBuffer;
    pub use crate::sdl3_gpu::BindGPUVertexBuffers as SDL_BindGPUVertexBuffers;
    pub use crate::sdl3_gpu::BindGPUVertexSamplers as SDL_BindGPUVertexSamplers;
    pub use crate::sdl3_gpu::BindGPUVertexStorageBuffers as SDL_BindGPUVertexStorageBuffers;
    pub use crate::sdl3_gpu::BindGPUVertexStorageTextures as SDL_BindGPUVertexStorageTextures;
    pub use crate::sdl3_gpu::BlitGPUTexture as SDL_BlitGPUTexture;
    pub use crate::sdl3_gpu::CalculateGPUTextureFormatSize as SDL_CalculateGPUTextureFormatSize;
    pub use crate::sdl3_gpu::CancelGPUCommandBuffer as SDL_CancelGPUCommandBuffer;
    pub use crate::sdl3_gpu::ClaimWindowForGPUDevice as SDL_ClaimWindowForGPUDevice;
    pub use crate::sdl3_gpu::CopyGPUBufferToBuffer as SDL_CopyGPUBufferToBuffer;
    pub use crate::sdl3_gpu::CopyGPUTextureToTexture as SDL_CopyGPUTextureToTexture;
    pub use crate::sdl3_gpu::CreateGPUBuffer as SDL_CreateGPUBuffer;
    pub use crate::sdl3_gpu::CreateGPUComputePipeline as SDL_CreateGPUComputePipeline;
    pub use crate::sdl3_gpu::CreateGPUDevice as SDL_CreateGPUDevice;
    pub use crate::sdl3_gpu::CreateGPUDeviceWithProperties as SDL_CreateGPUDeviceWithProperties;
    pub use crate::sdl3_gpu::CreateGPUGraphicsPipeline as SDL_CreateGPUGraphicsPipeline;
    pub use crate::sdl3_gpu::CreateGPUSampler as SDL_CreateGPUSampler;
    pub use crate::sdl3_gpu::CreateGPUShader as SDL_CreateGPUShader;
    pub use crate::sdl3_gpu::CreateGPUTexture as SDL_CreateGPUTexture;
    pub use crate::sdl3_gpu::CreateGPUTransferBuffer as SDL_CreateGPUTransferBuffer;
    pub use crate::sdl3_gpu::DestroyGPUDevice as SDL_DestroyGPUDevice;
    pub use crate::sdl3_gpu::DispatchGPUCompute as SDL_DispatchGPUCompute;
    pub use crate::sdl3_gpu::DispatchGPUComputeIndirect as SDL_DispatchGPUComputeIndirect;
    pub use crate::sdl3_gpu::DownloadFromGPUBuffer as SDL_DownloadFromGPUBuffer;
    pub use crate::sdl3_gpu::DownloadFromGPUTexture as SDL_DownloadFromGPUTexture;
    pub use crate::sdl3_gpu::DrawGPUIndexedPrimitives as SDL_DrawGPUIndexedPrimitives;
    pub use crate::sdl3_gpu::DrawGPUIndexedPrimitivesIndirect as SDL_DrawGPUIndexedPrimitivesIndirect;
    pub use crate::sdl3_gpu::DrawGPUPrimitives as SDL_DrawGPUPrimitives;
    pub use crate::sdl3_gpu::DrawGPUPrimitivesIndirect as SDL_DrawGPUPrimitivesIndirect;
    pub use crate::sdl3_gpu::EndGPUComputePass as SDL_EndGPUComputePass;
    pub use crate::sdl3_gpu::EndGPUCopyPass as SDL_EndGPUCopyPass;
    pub use crate::sdl3_gpu::EndGPURenderPass as SDL_EndGPURenderPass;
    pub use crate::sdl3_gpu::GDKResumeGPU as SDL_GDKResumeGPU;
    pub use crate::sdl3_gpu::GDKSuspendGPU as SDL_GDKSuspendGPU;
    pub use crate::sdl3_gpu::GPUBlendFactor as SDL_GPUBlendFactor;
    pub use crate::sdl3_gpu::GPUBlendOp as SDL_GPUBlendOp;
    pub use crate::sdl3_gpu::GPUBlitInfo as SDL_GPUBlitInfo;
    pub use crate::sdl3_gpu::GPUBlitRegion as SDL_GPUBlitRegion;
    pub use crate::sdl3_gpu::GPUBuffer as SDL_GPUBuffer;
    pub use crate::sdl3_gpu::GPUBufferBinding as SDL_GPUBufferBinding;
    pub use crate::sdl3_gpu::GPUBufferCreateInfo as SDL_GPUBufferCreateInfo;
    pub use crate::sdl3_gpu::GPUBufferLocation as SDL_GPUBufferLocation;
    pub use crate::sdl3_gpu::GPUBufferRegion as SDL_GPUBufferRegion;
    pub use crate::sdl3_gpu::GPUBufferUsageFlag as SDL_GPUBufferUsageFlag;
    pub use crate::sdl3_gpu::GPUBufferUsageFlags as SDL_GPUBufferUsageFlags;
    pub use crate::sdl3_gpu::GPUColorComponentFlag as SDL_GPUColorComponentFlag;
    pub use crate::sdl3_gpu::GPUColorComponentFlags as SDL_GPUColorComponentFlags;
    pub use crate::sdl3_gpu::GPUColorTargetBlendState as SDL_GPUColorTargetBlendState;
    pub use crate::sdl3_gpu::GPUColorTargetDescription as SDL_GPUColorTargetDescription;
    pub use crate::sdl3_gpu::GPUColorTargetInfo as SDL_GPUColorTargetInfo;
    pub use crate::sdl3_gpu::GPUCommandBuffer as SDL_GPUCommandBuffer;
    pub use crate::sdl3_gpu::GPUCompareOp as SDL_GPUCompareOp;
    pub use crate::sdl3_gpu::GPUComputePass as SDL_GPUComputePass;
    pub use crate::sdl3_gpu::GPUComputePipeline as SDL_GPUComputePipeline;
    pub use crate::sdl3_gpu::GPUComputePipelineCreateInfo as SDL_GPUComputePipelineCreateInfo;
    pub use crate::sdl3_gpu::GPUCopyPass as SDL_GPUCopyPass;
    pub use crate::sdl3_gpu::GPUCubeMapFace as SDL_GPUCubeMapFace;
    pub use crate::sdl3_gpu::GPUCullMode as SDL_GPUCullMode;
    pub use crate::sdl3_gpu::GPUDepthStencilState as SDL_GPUDepthStencilState;
    pub use crate::sdl3_gpu::GPUDepthStencilTargetInfo as SDL_GPUDepthStencilTargetInfo;
    pub use crate::sdl3_gpu::GPUDevice as SDL_GPUDevice;
    pub use crate::sdl3_gpu::GPUFence as SDL_GPUFence;
    pub use crate::sdl3_gpu::GPUFillMode as SDL_GPUFillMode;
    pub use crate::sdl3_gpu::GPUFilter as SDL_GPUFilter;
    pub use crate::sdl3_gpu::GPUFrontFace as SDL_GPUFrontFace;
    pub use crate::sdl3_gpu::GPUGraphicsPipeline as SDL_GPUGraphicsPipeline;
    pub use crate::sdl3_gpu::GPUGraphicsPipelineCreateInfo as SDL_GPUGraphicsPipelineCreateInfo;
    pub use crate::sdl3_gpu::GPUGraphicsPipelineTargetInfo as SDL_GPUGraphicsPipelineTargetInfo;
    pub use crate::sdl3_gpu::GPUIndexElementSize as SDL_GPUIndexElementSize;
    pub use crate::sdl3_gpu::GPUIndexedIndirectDrawCommand as SDL_GPUIndexedIndirectDrawCommand;
    pub use crate::sdl3_gpu::GPUIndirectDispatchCommand as SDL_GPUIndirectDispatchCommand;
    pub use crate::sdl3_gpu::GPUIndirectDrawCommand as SDL_GPUIndirectDrawCommand;
    pub use crate::sdl3_gpu::GPULoadOp as SDL_GPULoadOp;
    pub use crate::sdl3_gpu::GPUMultisampleState as SDL_GPUMultisampleState;
    pub use crate::sdl3_gpu::GPUPresentMode as SDL_GPUPresentMode;
    pub use crate::sdl3_gpu::GPUPrimitiveType as SDL_GPUPrimitiveType;
    pub use crate::sdl3_gpu::GPURasterizerState as SDL_GPURasterizerState;
    pub use crate::sdl3_gpu::GPURenderPass as SDL_GPURenderPass;
    pub use crate::sdl3_gpu::GPUSampleCount as SDL_GPUSampleCount;
    pub use crate::sdl3_gpu::GPUSampler as SDL_GPUSampler;
    pub use crate::sdl3_gpu::GPUSamplerAddressMode as SDL_GPUSamplerAddressMode;
    pub use crate::sdl3_gpu::GPUSamplerCreateInfo as SDL_GPUSamplerCreateInfo;
    pub use crate::sdl3_gpu::GPUSamplerMipmapMode as SDL_GPUSamplerMipmapMode;
    pub use crate::sdl3_gpu::GPUShader as SDL_GPUShader;
    pub use crate::sdl3_gpu::GPUShaderCreateInfo as SDL_GPUShaderCreateInfo;
    pub use crate::sdl3_gpu::GPUShaderFormat as SDL_GPUShaderFormat;
    pub use crate::sdl3_gpu::GPUShaderFormatFlag as SDL_GPUShaderFormatFlag;
    pub use crate::sdl3_gpu::GPUShaderStage as SDL_GPUShaderStage;
    pub use crate::sdl3_gpu::GPUStencilOp as SDL_GPUStencilOp;
    pub use crate::sdl3_gpu::GPUStencilOpState as SDL_GPUStencilOpState;
    pub use crate::sdl3_gpu::GPUStorageBufferReadWriteBinding as SDL_GPUStorageBufferReadWriteBinding;
    pub use crate::sdl3_gpu::GPUStorageTextureReadWriteBinding as SDL_GPUStorageTextureReadWriteBinding;
    pub use crate::sdl3_gpu::GPUStoreOp as SDL_GPUStoreOp;
    pub use crate::sdl3_gpu::GPUSupportsProperties as SDL_GPUSupportsProperties;
    pub use crate::sdl3_gpu::GPUSupportsShaderFormats as SDL_GPUSupportsShaderFormats;
    pub use crate::sdl3_gpu::GPUSwapchainComposition as SDL_GPUSwapchainComposition;
    pub use crate::sdl3_gpu::GPUTexture as SDL_GPUTexture;
    pub use crate::sdl3_gpu::GPUTextureCreateInfo as SDL_GPUTextureCreateInfo;
    pub use crate::sdl3_gpu::GPUTextureFormat as SDL_GPUTextureFormat;
    pub use crate::sdl3_gpu::GPUTextureFormatTexelBlockSize as SDL_GPUTextureFormatTexelBlockSize;
    pub use crate::sdl3_gpu::GPUTextureLocation as SDL_GPUTextureLocation;
    pub use crate::sdl3_gpu::GPUTextureRegion as SDL_GPUTextureRegion;
    pub use crate::sdl3_gpu::GPUTextureSamplerBinding as SDL_GPUTextureSamplerBinding;
    pub use crate::sdl3_gpu::GPUTextureSupportsFormat as SDL_GPUTextureSupportsFormat;
    pub use crate::sdl3_gpu::GPUTextureSupportsSampleCount as SDL_GPUTextureSupportsSampleCount;
    pub use crate::sdl3_gpu::GPUTextureTransferInfo as SDL_GPUTextureTransferInfo;
    pub use crate::sdl3_gpu::GPUTextureType as SDL_GPUTextureType;
    pub use crate::sdl3_gpu::GPUTextureUsageFlag as SDL_GPUTextureUsageFlag;
    pub use crate::sdl3_gpu::GPUTextureUsageFlags as SDL_GPUTextureUsageFlags;
    pub use crate::sdl3_gpu::GPUTransferBuffer as SDL_GPUTransferBuffer;
    pub use crate::sdl3_gpu::GPUTransferBufferCreateInfo as SDL_GPUTransferBufferCreateInfo;
    pub use crate::sdl3_gpu::GPUTransferBufferLocation as SDL_GPUTransferBufferLocation;
    pub use crate::sdl3_gpu::GPUTransferBufferUsage as SDL_GPUTransferBufferUsage;
    pub use crate::sdl3_gpu::GPUVertexAttribute as SDL_GPUVertexAttribute;
    pub use crate::sdl3_gpu::GPUVertexBufferDescription as SDL_GPUVertexBufferDescription;
    pub use crate::sdl3_gpu::GPUVertexElementFormat as SDL_GPUVertexElementFormat;
    pub use crate::sdl3_gpu::GPUVertexInputRate as SDL_GPUVertexInputRate;
    pub use crate::sdl3_gpu::GPUVertexInputState as SDL_GPUVertexInputState;
    pub use crate::sdl3_gpu::GPUViewport as SDL_GPUViewport;
    pub use crate::sdl3_gpu::GPUVulkanOptions as SDL_GPUVulkanOptions;
    pub use crate::sdl3_gpu::GenerateMipmapsForGPUTexture as SDL_GenerateMipmapsForGPUTexture;
    pub use crate::sdl3_gpu::GetGPUDeviceDriver as SDL_GetGPUDeviceDriver;
    pub use crate::sdl3_gpu::GetGPUDeviceProperties as SDL_GetGPUDeviceProperties;
    pub use crate::sdl3_gpu::GetGPUDriver as SDL_GetGPUDriver;
    pub use crate::sdl3_gpu::GetGPUShaderFormats as SDL_GetGPUShaderFormats;
    pub use crate::sdl3_gpu::GetGPUSwapchainTextureFormat as SDL_GetGPUSwapchainTextureFormat;
    pub use crate::sdl3_gpu::GetGPUTextureFormatFromPixelFormat as SDL_GetGPUTextureFormatFromPixelFormat;
    pub use crate::sdl3_gpu::GetNumGPUDrivers as SDL_GetNumGPUDrivers;
    pub use crate::sdl3_gpu::GetPixelFormatFromGPUTextureFormat as SDL_GetPixelFormatFromGPUTextureFormat;
    pub use crate::sdl3_gpu::InsertGPUDebugLabel as SDL_InsertGPUDebugLabel;
    pub use crate::sdl3_gpu::MapGPUTransferBuffer as SDL_MapGPUTransferBuffer;
    pub use crate::sdl3_gpu::PopGPUDebugGroup as SDL_PopGPUDebugGroup;
    pub use crate::sdl3_gpu::PushGPUComputeUniformData as SDL_PushGPUComputeUniformData;
    pub use crate::sdl3_gpu::PushGPUDebugGroup as SDL_PushGPUDebugGroup;
    pub use crate::sdl3_gpu::PushGPUFragmentUniformData as SDL_PushGPUFragmentUniformData;
    pub use crate::sdl3_gpu::PushGPUVertexUniformData as SDL_PushGPUVertexUniformData;
    pub use crate::sdl3_gpu::QueryGPUFence as SDL_QueryGPUFence;
    pub use crate::sdl3_gpu::ReleaseGPUBuffer as SDL_ReleaseGPUBuffer;
    pub use crate::sdl3_gpu::ReleaseGPUComputePipeline as SDL_ReleaseGPUComputePipeline;
    pub use crate::sdl3_gpu::ReleaseGPUFence as SDL_ReleaseGPUFence;
    pub use crate::sdl3_gpu::ReleaseGPUGraphicsPipeline as SDL_ReleaseGPUGraphicsPipeline;
    pub use crate::sdl3_gpu::ReleaseGPUSampler as SDL_ReleaseGPUSampler;
    pub use crate::sdl3_gpu::ReleaseGPUShader as SDL_ReleaseGPUShader;
    pub use crate::sdl3_gpu::ReleaseGPUTexture as SDL_ReleaseGPUTexture;
    pub use crate::sdl3_gpu::ReleaseGPUTransferBuffer as SDL_ReleaseGPUTransferBuffer;
    pub use crate::sdl3_gpu::ReleaseWindowFromGPUDevice as SDL_ReleaseWindowFromGPUDevice;
    pub use crate::sdl3_gpu::SetGPUAllowedFramesInFlight as SDL_SetGPUAllowedFramesInFlight;
    pub use crate::sdl3_gpu::SetGPUBlendConstants as SDL_SetGPUBlendConstants;
    pub use crate::sdl3_gpu::SetGPUBufferName as SDL_SetGPUBufferName;
    pub use crate::sdl3_gpu::SetGPUScissor as SDL_SetGPUScissor;
    pub use crate::sdl3_gpu::SetGPUStencilReference as SDL_SetGPUStencilReference;
    pub use crate::sdl3_gpu::SetGPUSwapchainParameters as SDL_SetGPUSwapchainParameters;
    pub use crate::sdl3_gpu::SetGPUTextureName as SDL_SetGPUTextureName;
    pub use crate::sdl3_gpu::SetGPUViewport as SDL_SetGPUViewport;
    pub use crate::sdl3_gpu::SubmitGPUCommandBuffer as SDL_SubmitGPUCommandBuffer;
    pub use crate::sdl3_gpu::SubmitGPUCommandBufferAndAcquireFence as SDL_SubmitGPUCommandBufferAndAcquireFence;
    pub use crate::sdl3_gpu::UnmapGPUTransferBuffer as SDL_UnmapGPUTransferBuffer;
    pub use crate::sdl3_gpu::UploadToGPUBuffer as SDL_UploadToGPUBuffer;
    pub use crate::sdl3_gpu::UploadToGPUTexture as SDL_UploadToGPUTexture;
    pub use crate::sdl3_gpu::WaitAndAcquireGPUSwapchainTexture as SDL_WaitAndAcquireGPUSwapchainTexture;
    pub use crate::sdl3_gpu::WaitForGPUFences as SDL_WaitForGPUFences;
    pub use crate::sdl3_gpu::WaitForGPUIdle as SDL_WaitForGPUIdle;
    pub use crate::sdl3_gpu::WaitForGPUSwapchain as SDL_WaitForGPUSwapchain;
    pub use crate::sdl3_gpu::WindowSupportsGPUPresentMode as SDL_WindowSupportsGPUPresentMode;
    pub use crate::sdl3_gpu::WindowSupportsGPUSwapchainComposition as SDL_WindowSupportsGPUSwapchainComposition;
    pub use crate::sdl3_gpu::GPU_SHADERFORMAT_INVALID as SDL_GPU_SHADERFORMAT_INVALID;
    pub use crate::sdl3_gpu::PROP_GPU_BUFFER_CREATE_NAME_STRING as SDL_PROP_GPU_BUFFER_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_COMPUTEPIPELINE_CREATE_NAME_STRING as SDL_PROP_GPU_COMPUTEPIPELINE_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_PATH_STRING as SDL_PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_PATH_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_VERSION_NUMBER as SDL_PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_VERSION_NUMBER;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_D3D12_ALLOW_FEWER_RESOURCE_SLOTS_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_D3D12_ALLOW_FEWER_RESOURCE_SLOTS_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_D3D12_SEMANTIC_NAME_STRING as SDL_PROP_GPU_DEVICE_CREATE_D3D12_SEMANTIC_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_DEBUGMODE_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_DEBUGMODE_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_FEATURE_ANISOTROPY_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_FEATURE_ANISOTROPY_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_FEATURE_CLIP_DISTANCE_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_FEATURE_CLIP_DISTANCE_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_FEATURE_DEPTH_CLAMPING_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_FEATURE_DEPTH_CLAMPING_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_FEATURE_INDIRECT_DRAW_FIRST_INSTANCE_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_FEATURE_INDIRECT_DRAW_FIRST_INSTANCE_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_METAL_ALLOW_MACFAMILY1_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_METAL_ALLOW_MACFAMILY1_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_NAME_STRING as SDL_PROP_GPU_DEVICE_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_PREFERLOWPOWER_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_PREFERLOWPOWER_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_SHADERS_DXBC_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_SHADERS_DXBC_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_SHADERS_DXIL_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_SHADERS_DXIL_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_SHADERS_METALLIB_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_SHADERS_METALLIB_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_SHADERS_MSL_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_SHADERS_MSL_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_SHADERS_PRIVATE_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_SHADERS_PRIVATE_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_SHADERS_SPIRV_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_SHADERS_SPIRV_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_VERBOSE_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_VERBOSE_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_VULKAN_OPTIONS_POINTER as SDL_PROP_GPU_DEVICE_CREATE_VULKAN_OPTIONS_POINTER;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_CREATE_VULKAN_REQUIRE_HARDWARE_ACCELERATION_BOOLEAN as SDL_PROP_GPU_DEVICE_CREATE_VULKAN_REQUIRE_HARDWARE_ACCELERATION_BOOLEAN;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_DRIVER_INFO_STRING as SDL_PROP_GPU_DEVICE_DRIVER_INFO_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_DRIVER_NAME_STRING as SDL_PROP_GPU_DEVICE_DRIVER_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_DRIVER_VERSION_STRING as SDL_PROP_GPU_DEVICE_DRIVER_VERSION_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_DEVICE_NAME_STRING as SDL_PROP_GPU_DEVICE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_GRAPHICSPIPELINE_CREATE_NAME_STRING as SDL_PROP_GPU_GRAPHICSPIPELINE_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_SAMPLER_CREATE_NAME_STRING as SDL_PROP_GPU_SAMPLER_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_SHADER_CREATE_NAME_STRING as SDL_PROP_GPU_SHADER_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_A_FLOAT as SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_A_FLOAT;
    pub use crate::sdl3_gpu::PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_B_FLOAT as SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_B_FLOAT;
    pub use crate::sdl3_gpu::PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_DEPTH_FLOAT as SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_DEPTH_FLOAT;
    pub use crate::sdl3_gpu::PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_G_FLOAT as SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_G_FLOAT;
    pub use crate::sdl3_gpu::PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_R_FLOAT as SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_R_FLOAT;
    pub use crate::sdl3_gpu::PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_STENCIL_NUMBER as SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_STENCIL_NUMBER;
    pub use crate::sdl3_gpu::PROP_GPU_TEXTURE_CREATE_NAME_STRING as SDL_PROP_GPU_TEXTURE_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::PROP_GPU_TRANSFERBUFFER_CREATE_NAME_STRING as SDL_PROP_GPU_TRANSFERBUFFER_CREATE_NAME_STRING;
    pub use crate::sdl3_gpu::*;
    pub const SDL_GPU_PRIMITIVETYPE_TRIANGLELIST: crate::sdl3_gpu::GPUPrimitiveType =
        crate::sdl3_gpu::GPUPrimitiveType::TRIANGLELIST;
    pub const SDL_GPU_PRIMITIVETYPE_TRIANGLESTRIP: crate::sdl3_gpu::GPUPrimitiveType =
        crate::sdl3_gpu::GPUPrimitiveType::TRIANGLESTRIP;
    pub const SDL_GPU_PRIMITIVETYPE_LINELIST: crate::sdl3_gpu::GPUPrimitiveType =
        crate::sdl3_gpu::GPUPrimitiveType::LINELIST;
    pub const SDL_GPU_PRIMITIVETYPE_LINESTRIP: crate::sdl3_gpu::GPUPrimitiveType =
        crate::sdl3_gpu::GPUPrimitiveType::LINESTRIP;
    pub const SDL_GPU_PRIMITIVETYPE_POINTLIST: crate::sdl3_gpu::GPUPrimitiveType =
        crate::sdl3_gpu::GPUPrimitiveType::POINTLIST;
    pub const SDL_GPU_LOADOP_LOAD: crate::sdl3_gpu::GPULoadOp = crate::sdl3_gpu::GPULoadOp::LOAD;
    pub const SDL_GPU_LOADOP_CLEAR: crate::sdl3_gpu::GPULoadOp = crate::sdl3_gpu::GPULoadOp::CLEAR;
    pub const SDL_GPU_LOADOP_DONT_CARE: crate::sdl3_gpu::GPULoadOp =
        crate::sdl3_gpu::GPULoadOp::DONT_CARE;
    pub const SDL_GPU_STOREOP_STORE: crate::sdl3_gpu::GPUStoreOp =
        crate::sdl3_gpu::GPUStoreOp::STORE;
    pub const SDL_GPU_STOREOP_DONT_CARE: crate::sdl3_gpu::GPUStoreOp =
        crate::sdl3_gpu::GPUStoreOp::DONT_CARE;
    pub const SDL_GPU_STOREOP_RESOLVE: crate::sdl3_gpu::GPUStoreOp =
        crate::sdl3_gpu::GPUStoreOp::RESOLVE;
    pub const SDL_GPU_STOREOP_RESOLVE_AND_STORE: crate::sdl3_gpu::GPUStoreOp =
        crate::sdl3_gpu::GPUStoreOp::RESOLVE_AND_STORE;
    pub const SDL_GPU_INDEXELEMENTSIZE_16BIT: crate::sdl3_gpu::GPUIndexElementSize =
        crate::sdl3_gpu::GPUIndexElementSize::_16BIT;
    pub const SDL_GPU_INDEXELEMENTSIZE_32BIT: crate::sdl3_gpu::GPUIndexElementSize =
        crate::sdl3_gpu::GPUIndexElementSize::_32BIT;
    pub const SDL_GPU_TEXTUREFORMAT_INVALID: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::INVALID;
    pub const SDL_GPU_TEXTUREFORMAT_A8_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::A8_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R8_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8B8A8_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8B8A8_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R16_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16B16A16_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16B16A16_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R10G10B10A2_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R10G10B10A2_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_B5G6R5_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::B5G6R5_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_B5G5R5A1_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::B5G5R5A1_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_B4G4R4A4_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::B4G4R4A4_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_B8G8R8A8_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::B8G8R8A8_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_BC1_RGBA_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC1_RGBA_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_BC2_RGBA_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC2_RGBA_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_BC3_RGBA_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC3_RGBA_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_BC4_R_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC4_R_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_BC5_RG_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC5_RG_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_BC7_RGBA_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC7_RGBA_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_BC6H_RGB_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC6H_RGB_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_BC6H_RGB_UFLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC6H_RGB_UFLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R8_SNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8_SNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8_SNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8_SNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8B8A8_SNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8B8A8_SNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R16_SNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16_SNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16_SNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16_SNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16B16A16_SNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16B16A16_SNORM;
    pub const SDL_GPU_TEXTUREFORMAT_R16_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16B16A16_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16B16A16_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R32_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R32G32_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32G32_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R32G32B32A32_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32G32B32A32_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R11G11B10_UFLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R11G11B10_UFLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_R8_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8B8A8_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8B8A8_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R16_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16B16A16_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16B16A16_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R32_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R32G32_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32G32_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R32G32B32A32_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32G32B32A32_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_R8_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8B8A8_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8B8A8_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R16_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R16G16B16A16_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R16G16B16A16_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R32_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R32G32_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32G32_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R32G32B32A32_INT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R32G32B32A32_INT;
    pub const SDL_GPU_TEXTUREFORMAT_R8G8B8A8_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::R8G8B8A8_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_B8G8R8A8_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::B8G8R8A8_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_BC1_RGBA_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC1_RGBA_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_BC2_RGBA_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC2_RGBA_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_BC3_RGBA_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC3_RGBA_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_BC7_RGBA_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::BC7_RGBA_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_D16_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::D16_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_D24_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::D24_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_D32_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::D32_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_D24_UNORM_S8_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::D24_UNORM_S8_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_D32_FLOAT_S8_UINT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::D32_FLOAT_S8_UINT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_4x4_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_4x4_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_5x4_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_5x4_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_5x5_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_5x5_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_6x5_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_6x5_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_6x6_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_6x6_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x5_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x5_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x6_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x6_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x8_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x8_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x5_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x5_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x6_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x6_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x8_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x8_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x10_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x10_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_12x10_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_12x10_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_12x12_UNORM: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_12x12_UNORM;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_4x4_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_4x4_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_5x4_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_5x4_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_5x5_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_5x5_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_6x5_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_6x5_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_6x6_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_6x6_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x5_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x5_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x6_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x6_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x8_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x8_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x5_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x5_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x6_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x6_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x8_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x8_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x10_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x10_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_12x10_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_12x10_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_12x12_UNORM_SRGB: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_12x12_UNORM_SRGB;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_4x4_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_4x4_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_5x4_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_5x4_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_5x5_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_5x5_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_6x5_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_6x5_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_6x6_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_6x6_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x5_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x5_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x6_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x6_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_8x8_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_8x8_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x5_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x5_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x6_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x6_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x8_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x8_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_10x10_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_10x10_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_12x10_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_12x10_FLOAT;
    pub const SDL_GPU_TEXTUREFORMAT_ASTC_12x12_FLOAT: crate::sdl3_gpu::GPUTextureFormat =
        crate::sdl3_gpu::GPUTextureFormat::ASTC_12x12_FLOAT;
    pub const SDL_GPU_TEXTUREUSAGE_SAMPLER: crate::sdl3_gpu::GPUTextureUsageFlags =
        crate::sdl3_gpu::GPUTextureUsageFlags(1u32 << 0);
    pub const SDL_GPU_TEXTUREUSAGE_COLOR_TARGET: crate::sdl3_gpu::GPUTextureUsageFlags =
        crate::sdl3_gpu::GPUTextureUsageFlags(1u32 << 1);
    pub const SDL_GPU_TEXTUREUSAGE_DEPTH_STENCIL_TARGET: crate::sdl3_gpu::GPUTextureUsageFlags =
        crate::sdl3_gpu::GPUTextureUsageFlags(1u32 << 2);
    pub const SDL_GPU_TEXTUREUSAGE_GRAPHICS_STORAGE_READ: crate::sdl3_gpu::GPUTextureUsageFlags =
        crate::sdl3_gpu::GPUTextureUsageFlags(1u32 << 3);
    pub const SDL_GPU_TEXTUREUSAGE_COMPUTE_STORAGE_READ: crate::sdl3_gpu::GPUTextureUsageFlags =
        crate::sdl3_gpu::GPUTextureUsageFlags(1u32 << 4);
    pub const SDL_GPU_TEXTUREUSAGE_COMPUTE_STORAGE_WRITE: crate::sdl3_gpu::GPUTextureUsageFlags =
        crate::sdl3_gpu::GPUTextureUsageFlags(1u32 << 5);
    pub const SDL_GPU_TEXTUREUSAGE_COMPUTE_STORAGE_SIMULTANEOUS_READ_WRITE:
        crate::sdl3_gpu::GPUTextureUsageFlags = crate::sdl3_gpu::GPUTextureUsageFlags(1u32 << 6);
    pub const SDL_GPU_TEXTURETYPE_D2: crate::sdl3_gpu::GPUTextureType =
        crate::sdl3_gpu::GPUTextureType::D2;
    pub const SDL_GPU_TEXTURETYPE_D2_ARRAY: crate::sdl3_gpu::GPUTextureType =
        crate::sdl3_gpu::GPUTextureType::D2_ARRAY;
    pub const SDL_GPU_TEXTURETYPE_D3: crate::sdl3_gpu::GPUTextureType =
        crate::sdl3_gpu::GPUTextureType::D3;
    pub const SDL_GPU_TEXTURETYPE_CUBE: crate::sdl3_gpu::GPUTextureType =
        crate::sdl3_gpu::GPUTextureType::CUBE;
    pub const SDL_GPU_TEXTURETYPE_CUBE_ARRAY: crate::sdl3_gpu::GPUTextureType =
        crate::sdl3_gpu::GPUTextureType::CUBE_ARRAY;
    pub const SDL_GPU_SAMPLECOUNT_1: crate::sdl3_gpu::GPUSampleCount =
        crate::sdl3_gpu::GPUSampleCount::_1;
    pub const SDL_GPU_SAMPLECOUNT_2: crate::sdl3_gpu::GPUSampleCount =
        crate::sdl3_gpu::GPUSampleCount::_2;
    pub const SDL_GPU_SAMPLECOUNT_4: crate::sdl3_gpu::GPUSampleCount =
        crate::sdl3_gpu::GPUSampleCount::_4;
    pub const SDL_GPU_SAMPLECOUNT_8: crate::sdl3_gpu::GPUSampleCount =
        crate::sdl3_gpu::GPUSampleCount::_8;
    pub const SDL_GPU_CUBEMAPFACE_POSITIVEX: crate::sdl3_gpu::GPUCubeMapFace =
        crate::sdl3_gpu::GPUCubeMapFace::POSITIVEX;
    pub const SDL_GPU_CUBEMAPFACE_NEGATIVEX: crate::sdl3_gpu::GPUCubeMapFace =
        crate::sdl3_gpu::GPUCubeMapFace::NEGATIVEX;
    pub const SDL_GPU_CUBEMAPFACE_POSITIVEY: crate::sdl3_gpu::GPUCubeMapFace =
        crate::sdl3_gpu::GPUCubeMapFace::POSITIVEY;
    pub const SDL_GPU_CUBEMAPFACE_NEGATIVEY: crate::sdl3_gpu::GPUCubeMapFace =
        crate::sdl3_gpu::GPUCubeMapFace::NEGATIVEY;
    pub const SDL_GPU_CUBEMAPFACE_POSITIVEZ: crate::sdl3_gpu::GPUCubeMapFace =
        crate::sdl3_gpu::GPUCubeMapFace::POSITIVEZ;
    pub const SDL_GPU_CUBEMAPFACE_NEGATIVEZ: crate::sdl3_gpu::GPUCubeMapFace =
        crate::sdl3_gpu::GPUCubeMapFace::NEGATIVEZ;
    pub const SDL_GPU_BUFFERUSAGE_VERTEX: crate::sdl3_gpu::GPUBufferUsageFlags =
        crate::sdl3_gpu::GPUBufferUsageFlags(1u32 << 0);
    pub const SDL_GPU_BUFFERUSAGE_INDEX: crate::sdl3_gpu::GPUBufferUsageFlags =
        crate::sdl3_gpu::GPUBufferUsageFlags(1u32 << 1);
    pub const SDL_GPU_BUFFERUSAGE_INDIRECT: crate::sdl3_gpu::GPUBufferUsageFlags =
        crate::sdl3_gpu::GPUBufferUsageFlags(1u32 << 2);
    pub const SDL_GPU_BUFFERUSAGE_GRAPHICS_STORAGE_READ: crate::sdl3_gpu::GPUBufferUsageFlags =
        crate::sdl3_gpu::GPUBufferUsageFlags(1u32 << 3);
    pub const SDL_GPU_BUFFERUSAGE_COMPUTE_STORAGE_READ: crate::sdl3_gpu::GPUBufferUsageFlags =
        crate::sdl3_gpu::GPUBufferUsageFlags(1u32 << 4);
    pub const SDL_GPU_BUFFERUSAGE_COMPUTE_STORAGE_WRITE: crate::sdl3_gpu::GPUBufferUsageFlags =
        crate::sdl3_gpu::GPUBufferUsageFlags(1u32 << 5);
    pub const SDL_GPU_TRANSFERBUFFERUSAGE_UPLOAD: crate::sdl3_gpu::GPUTransferBufferUsage =
        crate::sdl3_gpu::GPUTransferBufferUsage::UPLOAD;
    pub const SDL_GPU_TRANSFERBUFFERUSAGE_DOWNLOAD: crate::sdl3_gpu::GPUTransferBufferUsage =
        crate::sdl3_gpu::GPUTransferBufferUsage::DOWNLOAD;
    pub const SDL_GPU_SHADERSTAGE_VERTEX: crate::sdl3_gpu::GPUShaderStage =
        crate::sdl3_gpu::GPUShaderStage::VERTEX;
    pub const SDL_GPU_SHADERSTAGE_FRAGMENT: crate::sdl3_gpu::GPUShaderStage =
        crate::sdl3_gpu::GPUShaderStage::FRAGMENT;
    pub const SDL_GPU_SHADERFORMAT_PRIVATE: crate::sdl3_gpu::GPUShaderFormat =
        crate::sdl3_gpu::GPUShaderFormat(1u32 << 0);
    pub const SDL_GPU_SHADERFORMAT_SPIRV: crate::sdl3_gpu::GPUShaderFormat =
        crate::sdl3_gpu::GPUShaderFormat(1u32 << 1);
    pub const SDL_GPU_SHADERFORMAT_DXBC: crate::sdl3_gpu::GPUShaderFormat =
        crate::sdl3_gpu::GPUShaderFormat(1u32 << 2);
    pub const SDL_GPU_SHADERFORMAT_DXIL: crate::sdl3_gpu::GPUShaderFormat =
        crate::sdl3_gpu::GPUShaderFormat(1u32 << 3);
    pub const SDL_GPU_SHADERFORMAT_MSL: crate::sdl3_gpu::GPUShaderFormat =
        crate::sdl3_gpu::GPUShaderFormat(1u32 << 4);
    pub const SDL_GPU_SHADERFORMAT_METALLIB: crate::sdl3_gpu::GPUShaderFormat =
        crate::sdl3_gpu::GPUShaderFormat(1u32 << 5);
    pub const SDL_GPU_VERTEXELEMENTFORMAT_INVALID: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::INVALID;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_INT: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::INT;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_INT2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::INT2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_INT3: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::INT3;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_INT4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::INT4;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UINT: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UINT;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UINT2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UINT2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UINT3: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UINT3;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UINT4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UINT4;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_FLOAT: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::FLOAT;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_FLOAT2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::FLOAT2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_FLOAT3: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::FLOAT3;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_FLOAT4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::FLOAT4;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_BYTE2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::BYTE2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_BYTE4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::BYTE4;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UBYTE2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UBYTE2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UBYTE4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UBYTE4;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_BYTE2_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::BYTE2_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_BYTE4_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::BYTE4_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UBYTE2_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UBYTE2_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_UBYTE4_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::UBYTE4_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_SHORT2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::SHORT2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_SHORT4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::SHORT4;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_USHORT2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::USHORT2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_USHORT4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::USHORT4;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_SHORT2_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::SHORT2_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_SHORT4_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::SHORT4_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_USHORT2_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::USHORT2_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_USHORT4_NORM: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::USHORT4_NORM;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_HALF2: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::HALF2;
    pub const SDL_GPU_VERTEXELEMENTFORMAT_HALF4: crate::sdl3_gpu::GPUVertexElementFormat =
        crate::sdl3_gpu::GPUVertexElementFormat::HALF4;
    pub const SDL_GPU_VERTEXINPUTRATE_VERTEX: crate::sdl3_gpu::GPUVertexInputRate =
        crate::sdl3_gpu::GPUVertexInputRate::VERTEX;
    pub const SDL_GPU_VERTEXINPUTRATE_INSTANCE: crate::sdl3_gpu::GPUVertexInputRate =
        crate::sdl3_gpu::GPUVertexInputRate::INSTANCE;
    pub const SDL_GPU_FILLMODE_FILL: crate::sdl3_gpu::GPUFillMode =
        crate::sdl3_gpu::GPUFillMode::FILL;
    pub const SDL_GPU_FILLMODE_LINE: crate::sdl3_gpu::GPUFillMode =
        crate::sdl3_gpu::GPUFillMode::LINE;
    pub const SDL_GPU_CULLMODE_NONE: crate::sdl3_gpu::GPUCullMode =
        crate::sdl3_gpu::GPUCullMode::NONE;
    pub const SDL_GPU_CULLMODE_FRONT: crate::sdl3_gpu::GPUCullMode =
        crate::sdl3_gpu::GPUCullMode::FRONT;
    pub const SDL_GPU_CULLMODE_BACK: crate::sdl3_gpu::GPUCullMode =
        crate::sdl3_gpu::GPUCullMode::BACK;
    pub const SDL_GPU_FRONTFACE_COUNTER_CLOCKWISE: crate::sdl3_gpu::GPUFrontFace =
        crate::sdl3_gpu::GPUFrontFace::COUNTER_CLOCKWISE;
    pub const SDL_GPU_FRONTFACE_CLOCKWISE: crate::sdl3_gpu::GPUFrontFace =
        crate::sdl3_gpu::GPUFrontFace::CLOCKWISE;
    pub const SDL_GPU_COMPAREOP_INVALID: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::INVALID;
    pub const SDL_GPU_COMPAREOP_NEVER: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::NEVER;
    pub const SDL_GPU_COMPAREOP_LESS: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::LESS;
    pub const SDL_GPU_COMPAREOP_EQUAL: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::EQUAL;
    pub const SDL_GPU_COMPAREOP_LESS_OR_EQUAL: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::LESS_OR_EQUAL;
    pub const SDL_GPU_COMPAREOP_GREATER: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::GREATER;
    pub const SDL_GPU_COMPAREOP_NOT_EQUAL: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::NOT_EQUAL;
    pub const SDL_GPU_COMPAREOP_GREATER_OR_EQUAL: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::GREATER_OR_EQUAL;
    pub const SDL_GPU_COMPAREOP_ALWAYS: crate::sdl3_gpu::GPUCompareOp =
        crate::sdl3_gpu::GPUCompareOp::ALWAYS;
    pub const SDL_GPU_STENCILOP_INVALID: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::INVALID;
    pub const SDL_GPU_STENCILOP_KEEP: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::KEEP;
    pub const SDL_GPU_STENCILOP_ZERO: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::ZERO;
    pub const SDL_GPU_STENCILOP_REPLACE: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::REPLACE;
    pub const SDL_GPU_STENCILOP_INCREMENT_AND_CLAMP: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::INCREMENT_AND_CLAMP;
    pub const SDL_GPU_STENCILOP_DECREMENT_AND_CLAMP: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::DECREMENT_AND_CLAMP;
    pub const SDL_GPU_STENCILOP_INVERT: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::INVERT;
    pub const SDL_GPU_STENCILOP_INCREMENT_AND_WRAP: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::INCREMENT_AND_WRAP;
    pub const SDL_GPU_STENCILOP_DECREMENT_AND_WRAP: crate::sdl3_gpu::GPUStencilOp =
        crate::sdl3_gpu::GPUStencilOp::DECREMENT_AND_WRAP;
    pub const SDL_GPU_BLENDOP_INVALID: crate::sdl3_gpu::GPUBlendOp =
        crate::sdl3_gpu::GPUBlendOp::INVALID;
    pub const SDL_GPU_BLENDOP_ADD: crate::sdl3_gpu::GPUBlendOp = crate::sdl3_gpu::GPUBlendOp::ADD;
    pub const SDL_GPU_BLENDOP_SUBTRACT: crate::sdl3_gpu::GPUBlendOp =
        crate::sdl3_gpu::GPUBlendOp::SUBTRACT;
    pub const SDL_GPU_BLENDOP_REVERSE_SUBTRACT: crate::sdl3_gpu::GPUBlendOp =
        crate::sdl3_gpu::GPUBlendOp::REVERSE_SUBTRACT;
    pub const SDL_GPU_BLENDOP_MIN: crate::sdl3_gpu::GPUBlendOp = crate::sdl3_gpu::GPUBlendOp::MIN;
    pub const SDL_GPU_BLENDOP_MAX: crate::sdl3_gpu::GPUBlendOp = crate::sdl3_gpu::GPUBlendOp::MAX;
    pub const SDL_GPU_BLENDFACTOR_INVALID: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::INVALID;
    pub const SDL_GPU_BLENDFACTOR_ZERO: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::ZERO;
    pub const SDL_GPU_BLENDFACTOR_ONE: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::ONE;
    pub const SDL_GPU_BLENDFACTOR_SRC_COLOR: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::SRC_COLOR;
    pub const SDL_GPU_BLENDFACTOR_ONE_MINUS_SRC_COLOR: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::ONE_MINUS_SRC_COLOR;
    pub const SDL_GPU_BLENDFACTOR_DST_COLOR: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::DST_COLOR;
    pub const SDL_GPU_BLENDFACTOR_ONE_MINUS_DST_COLOR: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::ONE_MINUS_DST_COLOR;
    pub const SDL_GPU_BLENDFACTOR_SRC_ALPHA: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::SRC_ALPHA;
    pub const SDL_GPU_BLENDFACTOR_ONE_MINUS_SRC_ALPHA: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::ONE_MINUS_SRC_ALPHA;
    pub const SDL_GPU_BLENDFACTOR_DST_ALPHA: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::DST_ALPHA;
    pub const SDL_GPU_BLENDFACTOR_ONE_MINUS_DST_ALPHA: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::ONE_MINUS_DST_ALPHA;
    pub const SDL_GPU_BLENDFACTOR_CONSTANT_COLOR: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::CONSTANT_COLOR;
    pub const SDL_GPU_BLENDFACTOR_ONE_MINUS_CONSTANT_COLOR: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::ONE_MINUS_CONSTANT_COLOR;
    pub const SDL_GPU_BLENDFACTOR_SRC_ALPHA_SATURATE: crate::sdl3_gpu::GPUBlendFactor =
        crate::sdl3_gpu::GPUBlendFactor::SRC_ALPHA_SATURATE;
    pub const SDL_GPU_COLORCOMPONENT_R: crate::sdl3_gpu::GPUColorComponentFlags =
        crate::sdl3_gpu::GPUColorComponentFlags(1u8 << 0);
    pub const SDL_GPU_COLORCOMPONENT_G: crate::sdl3_gpu::GPUColorComponentFlags =
        crate::sdl3_gpu::GPUColorComponentFlags(1u8 << 1);
    pub const SDL_GPU_COLORCOMPONENT_B: crate::sdl3_gpu::GPUColorComponentFlags =
        crate::sdl3_gpu::GPUColorComponentFlags(1u8 << 2);
    pub const SDL_GPU_COLORCOMPONENT_A: crate::sdl3_gpu::GPUColorComponentFlags =
        crate::sdl3_gpu::GPUColorComponentFlags(1u8 << 3);
    pub const SDL_GPU_FILTER_NEAREST: crate::sdl3_gpu::GPUFilter =
        crate::sdl3_gpu::GPUFilter::NEAREST;
    pub const SDL_GPU_FILTER_LINEAR: crate::sdl3_gpu::GPUFilter =
        crate::sdl3_gpu::GPUFilter::LINEAR;
    pub const SDL_GPU_SAMPLERMIPMAPMODE_NEAREST: crate::sdl3_gpu::GPUSamplerMipmapMode =
        crate::sdl3_gpu::GPUSamplerMipmapMode::NEAREST;
    pub const SDL_GPU_SAMPLERMIPMAPMODE_LINEAR: crate::sdl3_gpu::GPUSamplerMipmapMode =
        crate::sdl3_gpu::GPUSamplerMipmapMode::LINEAR;
    pub const SDL_GPU_SAMPLERADDRESSMODE_REPEAT: crate::sdl3_gpu::GPUSamplerAddressMode =
        crate::sdl3_gpu::GPUSamplerAddressMode::REPEAT;
    pub const SDL_GPU_SAMPLERADDRESSMODE_MIRRORED_REPEAT: crate::sdl3_gpu::GPUSamplerAddressMode =
        crate::sdl3_gpu::GPUSamplerAddressMode::MIRRORED_REPEAT;
    pub const SDL_GPU_SAMPLERADDRESSMODE_CLAMP_TO_EDGE: crate::sdl3_gpu::GPUSamplerAddressMode =
        crate::sdl3_gpu::GPUSamplerAddressMode::CLAMP_TO_EDGE;
    pub const SDL_GPU_PRESENTMODE_VSYNC: crate::sdl3_gpu::GPUPresentMode =
        crate::sdl3_gpu::GPUPresentMode::VSYNC;
    pub const SDL_GPU_PRESENTMODE_IMMEDIATE: crate::sdl3_gpu::GPUPresentMode =
        crate::sdl3_gpu::GPUPresentMode::IMMEDIATE;
    pub const SDL_GPU_PRESENTMODE_MAILBOX: crate::sdl3_gpu::GPUPresentMode =
        crate::sdl3_gpu::GPUPresentMode::MAILBOX;
    pub const SDL_GPU_SWAPCHAINCOMPOSITION_SDR: crate::sdl3_gpu::GPUSwapchainComposition =
        crate::sdl3_gpu::GPUSwapchainComposition::SDR;
    pub const SDL_GPU_SWAPCHAINCOMPOSITION_SDR_LINEAR: crate::sdl3_gpu::GPUSwapchainComposition =
        crate::sdl3_gpu::GPUSwapchainComposition::SDR_LINEAR;
    pub const SDL_GPU_SWAPCHAINCOMPOSITION_HDR_EXTENDED_LINEAR:
        crate::sdl3_gpu::GPUSwapchainComposition =
        crate::sdl3_gpu::GPUSwapchainComposition::HDR_EXTENDED_LINEAR;
    pub const SDL_GPU_SWAPCHAINCOMPOSITION_HDR10_ST2084: crate::sdl3_gpu::GPUSwapchainComposition =
        crate::sdl3_gpu::GPUSwapchainComposition::HDR10_ST2084;
}

pub mod audio {
    pub use crate::sdl3_audio::AudioDeviceID as SDL_AudioDeviceID;
    pub use crate::sdl3_audio::AudioDevicePaused as SDL_AudioDevicePaused;
    pub use crate::sdl3_audio::AudioFormat as SDL_AudioFormat;
    pub use crate::sdl3_audio::AudioPostmixCallback as SDL_AudioPostmixCallback;
    pub use crate::sdl3_audio::AudioSpec as SDL_AudioSpec;
    pub use crate::sdl3_audio::AudioStream as SDL_AudioStream;
    pub use crate::sdl3_audio::AudioStreamCallback as SDL_AudioStreamCallback;
    pub use crate::sdl3_audio::AudioStreamDataCompleteCallback as SDL_AudioStreamDataCompleteCallback;
    pub use crate::sdl3_audio::AudioStreamDevicePaused as SDL_AudioStreamDevicePaused;
    pub use crate::sdl3_audio::BindAudioStream as SDL_BindAudioStream;
    pub use crate::sdl3_audio::BindAudioStreams as SDL_BindAudioStreams;
    pub use crate::sdl3_audio::ClearAudioStream as SDL_ClearAudioStream;
    pub use crate::sdl3_audio::CloseAudioDevice as SDL_CloseAudioDevice;
    pub use crate::sdl3_audio::ConvertAudioSamples as SDL_ConvertAudioSamples;
    pub use crate::sdl3_audio::CreateAudioStream as SDL_CreateAudioStream;
    pub use crate::sdl3_audio::DestroyAudioStream as SDL_DestroyAudioStream;
    pub use crate::sdl3_audio::FlushAudioStream as SDL_FlushAudioStream;
    pub use crate::sdl3_audio::GetAudioDeviceChannelMap as SDL_GetAudioDeviceChannelMap;
    pub use crate::sdl3_audio::GetAudioDeviceFormat as SDL_GetAudioDeviceFormat;
    pub use crate::sdl3_audio::GetAudioDeviceGain as SDL_GetAudioDeviceGain;
    pub use crate::sdl3_audio::GetAudioDeviceName as SDL_GetAudioDeviceName;
    pub use crate::sdl3_audio::GetAudioDriver as SDL_GetAudioDriver;
    pub use crate::sdl3_audio::GetAudioFormatName as SDL_GetAudioFormatName;
    pub use crate::sdl3_audio::GetAudioPlaybackDevices as SDL_GetAudioPlaybackDevices;
    pub use crate::sdl3_audio::GetAudioRecordingDevices as SDL_GetAudioRecordingDevices;
    pub use crate::sdl3_audio::GetAudioStreamAvailable as SDL_GetAudioStreamAvailable;
    pub use crate::sdl3_audio::GetAudioStreamData as SDL_GetAudioStreamData;
    pub use crate::sdl3_audio::GetAudioStreamDevice as SDL_GetAudioStreamDevice;
    pub use crate::sdl3_audio::GetAudioStreamFormat as SDL_GetAudioStreamFormat;
    pub use crate::sdl3_audio::GetAudioStreamFrequencyRatio as SDL_GetAudioStreamFrequencyRatio;
    pub use crate::sdl3_audio::GetAudioStreamGain as SDL_GetAudioStreamGain;
    pub use crate::sdl3_audio::GetAudioStreamInputChannelMap as SDL_GetAudioStreamInputChannelMap;
    pub use crate::sdl3_audio::GetAudioStreamOutputChannelMap as SDL_GetAudioStreamOutputChannelMap;
    pub use crate::sdl3_audio::GetAudioStreamProperties as SDL_GetAudioStreamProperties;
    pub use crate::sdl3_audio::GetAudioStreamQueued as SDL_GetAudioStreamQueued;
    pub use crate::sdl3_audio::GetCurrentAudioDriver as SDL_GetCurrentAudioDriver;
    pub use crate::sdl3_audio::GetNumAudioDrivers as SDL_GetNumAudioDrivers;
    pub use crate::sdl3_audio::GetSilenceValueForFormat as SDL_GetSilenceValueForFormat;
    pub use crate::sdl3_audio::IsAudioDevicePhysical as SDL_IsAudioDevicePhysical;
    pub use crate::sdl3_audio::IsAudioDevicePlayback as SDL_IsAudioDevicePlayback;
    pub use crate::sdl3_audio::LoadWAV as SDL_LoadWAV;
    pub use crate::sdl3_audio::LoadWAV_IO as SDL_LoadWAV_IO;
    pub use crate::sdl3_audio::LockAudioStream as SDL_LockAudioStream;
    pub use crate::sdl3_audio::MixAudio as SDL_MixAudio;
    pub use crate::sdl3_audio::OpenAudioDevice as SDL_OpenAudioDevice;
    pub use crate::sdl3_audio::OpenAudioDeviceStream as SDL_OpenAudioDeviceStream;
    pub use crate::sdl3_audio::PauseAudioDevice as SDL_PauseAudioDevice;
    pub use crate::sdl3_audio::PauseAudioStreamDevice as SDL_PauseAudioStreamDevice;
    pub use crate::sdl3_audio::PutAudioStreamData as SDL_PutAudioStreamData;
    pub use crate::sdl3_audio::PutAudioStreamDataNoCopy as SDL_PutAudioStreamDataNoCopy;
    pub use crate::sdl3_audio::PutAudioStreamPlanarData as SDL_PutAudioStreamPlanarData;
    pub use crate::sdl3_audio::ResumeAudioDevice as SDL_ResumeAudioDevice;
    pub use crate::sdl3_audio::ResumeAudioStreamDevice as SDL_ResumeAudioStreamDevice;
    pub use crate::sdl3_audio::SetAudioDeviceGain as SDL_SetAudioDeviceGain;
    pub use crate::sdl3_audio::SetAudioPostmixCallback as SDL_SetAudioPostmixCallback;
    pub use crate::sdl3_audio::SetAudioStreamFormat as SDL_SetAudioStreamFormat;
    pub use crate::sdl3_audio::SetAudioStreamFrequencyRatio as SDL_SetAudioStreamFrequencyRatio;
    pub use crate::sdl3_audio::SetAudioStreamGain as SDL_SetAudioStreamGain;
    pub use crate::sdl3_audio::SetAudioStreamGetCallback as SDL_SetAudioStreamGetCallback;
    pub use crate::sdl3_audio::SetAudioStreamInputChannelMap as SDL_SetAudioStreamInputChannelMap;
    pub use crate::sdl3_audio::SetAudioStreamOutputChannelMap as SDL_SetAudioStreamOutputChannelMap;
    pub use crate::sdl3_audio::SetAudioStreamPutCallback as SDL_SetAudioStreamPutCallback;
    pub use crate::sdl3_audio::UnbindAudioStream as SDL_UnbindAudioStream;
    pub use crate::sdl3_audio::UnbindAudioStreams as SDL_UnbindAudioStreams;
    pub use crate::sdl3_audio::UnlockAudioStream as SDL_UnlockAudioStream;
    pub use crate::sdl3_audio::AUDIOSTREAM_AUTO_CLEANUP_BOOLEAN as SDL_AUDIOSTREAM_AUTO_CLEANUP_BOOLEAN;
    pub use crate::sdl3_audio::AUDIO_BITSIZE as SDL_AUDIO_BITSIZE;
    pub use crate::sdl3_audio::AUDIO_BYTESIZE as SDL_AUDIO_BYTESIZE;
    pub use crate::sdl3_audio::AUDIO_DEVICE_DEFAULT_PLAYBACK as SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK;
    pub use crate::sdl3_audio::AUDIO_DEVICE_DEFAULT_RECORDING as SDL_AUDIO_DEVICE_DEFAULT_RECORDING;
    pub use crate::sdl3_audio::AUDIO_FRAMESIZE as SDL_AUDIO_FRAMESIZE;
    pub use crate::sdl3_audio::AUDIO_ISBIGENDIAN as SDL_AUDIO_ISBIGENDIAN;
    pub use crate::sdl3_audio::AUDIO_ISFLOAT as SDL_AUDIO_ISFLOAT;
    pub use crate::sdl3_audio::AUDIO_ISINT as SDL_AUDIO_ISINT;
    pub use crate::sdl3_audio::AUDIO_ISLITTLEENDIAN as SDL_AUDIO_ISLITTLEENDIAN;
    pub use crate::sdl3_audio::AUDIO_ISSIGNED as SDL_AUDIO_ISSIGNED;
    pub use crate::sdl3_audio::AUDIO_ISUNSIGNED as SDL_AUDIO_ISUNSIGNED;
    pub use crate::sdl3_audio::AUDIO_MASK_BIG_ENDIAN as SDL_AUDIO_MASK_BIG_ENDIAN;
    pub use crate::sdl3_audio::AUDIO_MASK_BITSIZE as SDL_AUDIO_MASK_BITSIZE;
    pub use crate::sdl3_audio::AUDIO_MASK_FLOAT as SDL_AUDIO_MASK_FLOAT;
    pub use crate::sdl3_audio::AUDIO_MASK_SIGNED as SDL_AUDIO_MASK_SIGNED;
    pub use crate::sdl3_audio::DEFINE_AUDIO_FORMAT as SDL_DEFINE_AUDIO_FORMAT;
    pub use crate::sdl3_audio::*;
    pub const SDL_AUDIO_UNKNOWN: crate::sdl3_audio::AudioFormat =
        crate::sdl3_audio::AudioFormat::UNKNOWN;
    pub const SDL_AUDIO_U8: crate::sdl3_audio::AudioFormat = crate::sdl3_audio::AudioFormat::U8;
    pub const SDL_AUDIO_S8: crate::sdl3_audio::AudioFormat = crate::sdl3_audio::AudioFormat::S8;
    pub const SDL_AUDIO_S16LE: crate::sdl3_audio::AudioFormat =
        crate::sdl3_audio::AudioFormat::S16LE;
    pub const SDL_AUDIO_S16BE: crate::sdl3_audio::AudioFormat =
        crate::sdl3_audio::AudioFormat::S16BE;
    pub const SDL_AUDIO_S32LE: crate::sdl3_audio::AudioFormat =
        crate::sdl3_audio::AudioFormat::S32LE;
    pub const SDL_AUDIO_S32BE: crate::sdl3_audio::AudioFormat =
        crate::sdl3_audio::AudioFormat::S32BE;
    pub const SDL_AUDIO_F32LE: crate::sdl3_audio::AudioFormat =
        crate::sdl3_audio::AudioFormat::F32LE;
    pub const SDL_AUDIO_F32BE: crate::sdl3_audio::AudioFormat =
        crate::sdl3_audio::AudioFormat::F32BE;
    pub const SDL_AUDIO_S16: crate::sdl3_audio::AudioFormat = crate::sdl3_audio::AudioFormat::S16;
    pub const SDL_AUDIO_S32: crate::sdl3_audio::AudioFormat = crate::sdl3_audio::AudioFormat::S32;
    pub const SDL_AUDIO_F32: crate::sdl3_audio::AudioFormat = crate::sdl3_audio::AudioFormat::F32;
}

pub mod properties {
    pub use crate::sdl3_properties::CleanupPropertyCallback as SDL_CleanupPropertyCallback;
    pub use crate::sdl3_properties::ClearProperty as SDL_ClearProperty;
    pub use crate::sdl3_properties::CopyProperties as SDL_CopyProperties;
    pub use crate::sdl3_properties::CreateProperties as SDL_CreateProperties;
    pub use crate::sdl3_properties::DestroyProperties as SDL_DestroyProperties;
    pub use crate::sdl3_properties::EnumerateProperties as SDL_EnumerateProperties;
    pub use crate::sdl3_properties::EnumeratePropertiesCallback as SDL_EnumeratePropertiesCallback;
    pub use crate::sdl3_properties::GetBooleanProperty as SDL_GetBooleanProperty;
    pub use crate::sdl3_properties::GetFloatProperty as SDL_GetFloatProperty;
    pub use crate::sdl3_properties::GetGlobalProperties as SDL_GetGlobalProperties;
    pub use crate::sdl3_properties::GetNumberProperty as SDL_GetNumberProperty;
    pub use crate::sdl3_properties::GetPointerProperty as SDL_GetPointerProperty;
    pub use crate::sdl3_properties::GetPropertyType as SDL_GetPropertyType;
    pub use crate::sdl3_properties::GetStringProperty as SDL_GetStringProperty;
    pub use crate::sdl3_properties::HasProperty as SDL_HasProperty;
    pub use crate::sdl3_properties::LockProperties as SDL_LockProperties;
    pub use crate::sdl3_properties::PropertiesID as SDL_PropertiesID;
    pub use crate::sdl3_properties::PropertyType as SDL_PropertyType;
    pub use crate::sdl3_properties::SetBooleanProperty as SDL_SetBooleanProperty;
    pub use crate::sdl3_properties::SetFloatProperty as SDL_SetFloatProperty;
    pub use crate::sdl3_properties::SetNumberProperty as SDL_SetNumberProperty;
    pub use crate::sdl3_properties::SetPointerProperty as SDL_SetPointerProperty;
    pub use crate::sdl3_properties::SetPointerPropertyWithCleanup as SDL_SetPointerPropertyWithCleanup;
    pub use crate::sdl3_properties::SetStringProperty as SDL_SetStringProperty;
    pub use crate::sdl3_properties::UnlockProperties as SDL_UnlockProperties;
    pub use crate::sdl3_properties::PROP_NAME_STRING as SDL_PROP_NAME_STRING;
    pub use crate::sdl3_properties::*;
}

pub mod surface {
    pub use crate::sdl3_surface::AddSurfaceAlternateImage as SDL_AddSurfaceAlternateImage;
    pub use crate::sdl3_surface::BlitSurface as SDL_BlitSurface;
    pub use crate::sdl3_surface::BlitSurface9Grid as SDL_BlitSurface9Grid;
    pub use crate::sdl3_surface::BlitSurfaceScaled as SDL_BlitSurfaceScaled;
    pub use crate::sdl3_surface::BlitSurfaceTiled as SDL_BlitSurfaceTiled;
    pub use crate::sdl3_surface::BlitSurfaceTiledWithScale as SDL_BlitSurfaceTiledWithScale;
    pub use crate::sdl3_surface::BlitSurfaceUnchecked as SDL_BlitSurfaceUnchecked;
    pub use crate::sdl3_surface::BlitSurfaceUncheckedScaled as SDL_BlitSurfaceUncheckedScaled;
    pub use crate::sdl3_surface::ClearSurface as SDL_ClearSurface;
    pub use crate::sdl3_surface::ConvertPixels as SDL_ConvertPixels;
    pub use crate::sdl3_surface::ConvertPixelsAndColorspace as SDL_ConvertPixelsAndColorspace;
    pub use crate::sdl3_surface::ConvertSurface as SDL_ConvertSurface;
    pub use crate::sdl3_surface::ConvertSurfaceAndColorspace as SDL_ConvertSurfaceAndColorspace;
    pub use crate::sdl3_surface::CreateSurface as SDL_CreateSurface;
    pub use crate::sdl3_surface::CreateSurfaceFrom as SDL_CreateSurfaceFrom;
    pub use crate::sdl3_surface::CreateSurfacePalette as SDL_CreateSurfacePalette;
    pub use crate::sdl3_surface::DestroySurface as SDL_DestroySurface;
    pub use crate::sdl3_surface::DuplicateSurface as SDL_DuplicateSurface;
    pub use crate::sdl3_surface::FillSurfaceRect as SDL_FillSurfaceRect;
    pub use crate::sdl3_surface::FillSurfaceRects as SDL_FillSurfaceRects;
    pub use crate::sdl3_surface::FlipMode as SDL_FlipMode;
    pub use crate::sdl3_surface::FlipSurface as SDL_FlipSurface;
    pub use crate::sdl3_surface::GetSurfaceAlphaMod as SDL_GetSurfaceAlphaMod;
    pub use crate::sdl3_surface::GetSurfaceBlendMode as SDL_GetSurfaceBlendMode;
    pub use crate::sdl3_surface::GetSurfaceClipRect as SDL_GetSurfaceClipRect;
    pub use crate::sdl3_surface::GetSurfaceColorKey as SDL_GetSurfaceColorKey;
    pub use crate::sdl3_surface::GetSurfaceColorMod as SDL_GetSurfaceColorMod;
    pub use crate::sdl3_surface::GetSurfaceColorspace as SDL_GetSurfaceColorspace;
    pub use crate::sdl3_surface::GetSurfaceImages as SDL_GetSurfaceImages;
    pub use crate::sdl3_surface::GetSurfacePalette as SDL_GetSurfacePalette;
    pub use crate::sdl3_surface::GetSurfaceProperties as SDL_GetSurfaceProperties;
    pub use crate::sdl3_surface::LoadBMP as SDL_LoadBMP;
    pub use crate::sdl3_surface::LoadBMP_IO as SDL_LoadBMP_IO;
    pub use crate::sdl3_surface::LoadPNG as SDL_LoadPNG;
    pub use crate::sdl3_surface::LoadPNG_IO as SDL_LoadPNG_IO;
    pub use crate::sdl3_surface::LoadSurface as SDL_LoadSurface;
    pub use crate::sdl3_surface::LoadSurface_IO as SDL_LoadSurface_IO;
    pub use crate::sdl3_surface::LockSurface as SDL_LockSurface;
    pub use crate::sdl3_surface::MapSurfaceRGB as SDL_MapSurfaceRGB;
    pub use crate::sdl3_surface::MapSurfaceRGBA as SDL_MapSurfaceRGBA;
    pub use crate::sdl3_surface::PremultiplyAlpha as SDL_PremultiplyAlpha;
    pub use crate::sdl3_surface::PremultiplySurfaceAlpha as SDL_PremultiplySurfaceAlpha;
    pub use crate::sdl3_surface::ReadSurfacePixel as SDL_ReadSurfacePixel;
    pub use crate::sdl3_surface::ReadSurfacePixelFloat as SDL_ReadSurfacePixelFloat;
    pub use crate::sdl3_surface::RemoveSurfaceAlternateImages as SDL_RemoveSurfaceAlternateImages;
    pub use crate::sdl3_surface::RotateSurface as SDL_RotateSurface;
    pub use crate::sdl3_surface::SaveBMP as SDL_SaveBMP;
    pub use crate::sdl3_surface::SaveBMP_IO as SDL_SaveBMP_IO;
    pub use crate::sdl3_surface::SavePNG as SDL_SavePNG;
    pub use crate::sdl3_surface::SavePNG_IO as SDL_SavePNG_IO;
    pub use crate::sdl3_surface::ScaleMode as SDL_ScaleMode;
    pub use crate::sdl3_surface::ScaleSurface as SDL_ScaleSurface;
    pub use crate::sdl3_surface::SetSurfaceAlphaMod as SDL_SetSurfaceAlphaMod;
    pub use crate::sdl3_surface::SetSurfaceBlendMode as SDL_SetSurfaceBlendMode;
    pub use crate::sdl3_surface::SetSurfaceClipRect as SDL_SetSurfaceClipRect;
    pub use crate::sdl3_surface::SetSurfaceColorKey as SDL_SetSurfaceColorKey;
    pub use crate::sdl3_surface::SetSurfaceColorMod as SDL_SetSurfaceColorMod;
    pub use crate::sdl3_surface::SetSurfaceColorspace as SDL_SetSurfaceColorspace;
    pub use crate::sdl3_surface::SetSurfacePalette as SDL_SetSurfacePalette;
    pub use crate::sdl3_surface::SetSurfaceRLE as SDL_SetSurfaceRLE;
    pub use crate::sdl3_surface::StretchSurface as SDL_StretchSurface;
    pub use crate::sdl3_surface::Surface as SDL_Surface;
    pub use crate::sdl3_surface::SurfaceFlag as SDL_SurfaceFlag;
    pub use crate::sdl3_surface::SurfaceFlags as SDL_SurfaceFlags;
    pub use crate::sdl3_surface::SurfaceHasAlternateImages as SDL_SurfaceHasAlternateImages;
    pub use crate::sdl3_surface::SurfaceHasColorKey as SDL_SurfaceHasColorKey;
    pub use crate::sdl3_surface::SurfaceHasRLE as SDL_SurfaceHasRLE;
    pub use crate::sdl3_surface::UnlockSurface as SDL_UnlockSurface;
    pub use crate::sdl3_surface::WriteSurfacePixel as SDL_WriteSurfacePixel;
    pub use crate::sdl3_surface::WriteSurfacePixelFloat as SDL_WriteSurfacePixelFloat;
    pub use crate::sdl3_surface::MUSTLOCK as SDL_MUSTLOCK;
    pub use crate::sdl3_surface::PROP_SURFACE_HDR_HEADROOM_FLOAT as SDL_PROP_SURFACE_HDR_HEADROOM_FLOAT;
    pub use crate::sdl3_surface::PROP_SURFACE_HOTSPOT_X_NUMBER as SDL_PROP_SURFACE_HOTSPOT_X_NUMBER;
    pub use crate::sdl3_surface::PROP_SURFACE_HOTSPOT_Y_NUMBER as SDL_PROP_SURFACE_HOTSPOT_Y_NUMBER;
    pub use crate::sdl3_surface::PROP_SURFACE_ROTATION_FLOAT as SDL_PROP_SURFACE_ROTATION_FLOAT;
    pub use crate::sdl3_surface::PROP_SURFACE_SDR_WHITE_POINT_FLOAT as SDL_PROP_SURFACE_SDR_WHITE_POINT_FLOAT;
    pub use crate::sdl3_surface::PROP_SURFACE_TONEMAP_OPERATOR_STRING as SDL_PROP_SURFACE_TONEMAP_OPERATOR_STRING;
    pub use crate::sdl3_surface::SURFACE_LOCKED as SDL_SURFACE_LOCKED;
    pub use crate::sdl3_surface::SURFACE_LOCK_NEEDED as SDL_SURFACE_LOCK_NEEDED;
    pub use crate::sdl3_surface::SURFACE_PREALLOCATED as SDL_SURFACE_PREALLOCATED;
    pub use crate::sdl3_surface::SURFACE_SIMD_ALIGNED as SDL_SURFACE_SIMD_ALIGNED;
    pub use crate::sdl3_surface::*;
}

pub mod pixels {
    pub use crate::sdl3_pixels::ArrayOrder as SDL_ArrayOrder;
    pub use crate::sdl3_pixels::BitmapOrder as SDL_BitmapOrder;
    pub use crate::sdl3_pixels::ChromaLocation as SDL_ChromaLocation;
    pub use crate::sdl3_pixels::Color as SDL_Color;
    pub use crate::sdl3_pixels::ColorPrimaries as SDL_ColorPrimaries;
    pub use crate::sdl3_pixels::ColorRange as SDL_ColorRange;
    pub use crate::sdl3_pixels::ColorType as SDL_ColorType;
    pub use crate::sdl3_pixels::Colorspace as SDL_Colorspace;
    pub use crate::sdl3_pixels::CreatePalette as SDL_CreatePalette;
    pub use crate::sdl3_pixels::DestroyPalette as SDL_DestroyPalette;
    pub use crate::sdl3_pixels::FColor as SDL_FColor;
    pub use crate::sdl3_pixels::GetMasksForPixelFormat as SDL_GetMasksForPixelFormat;
    pub use crate::sdl3_pixels::GetPixelFormatDetails as SDL_GetPixelFormatDetails;
    pub use crate::sdl3_pixels::GetPixelFormatForMasks as SDL_GetPixelFormatForMasks;
    pub use crate::sdl3_pixels::GetPixelFormatName as SDL_GetPixelFormatName;
    pub use crate::sdl3_pixels::GetRGB as SDL_GetRGB;
    pub use crate::sdl3_pixels::GetRGBA as SDL_GetRGBA;
    pub use crate::sdl3_pixels::MapRGB as SDL_MapRGB;
    pub use crate::sdl3_pixels::MapRGBA as SDL_MapRGBA;
    pub use crate::sdl3_pixels::MatrixCoefficients as SDL_MatrixCoefficients;
    pub use crate::sdl3_pixels::PackedLayout as SDL_PackedLayout;
    pub use crate::sdl3_pixels::PackedOrder as SDL_PackedOrder;
    pub use crate::sdl3_pixels::Palette as SDL_Palette;
    pub use crate::sdl3_pixels::PixelFormat as SDL_PixelFormat;
    pub use crate::sdl3_pixels::PixelFormatDetails as SDL_PixelFormatDetails;
    pub use crate::sdl3_pixels::PixelType as SDL_PixelType;
    pub use crate::sdl3_pixels::SetPaletteColors as SDL_SetPaletteColors;
    pub use crate::sdl3_pixels::TransferCharacteristics as SDL_TransferCharacteristics;
    pub use crate::sdl3_pixels::ALPHA_OPAQUE as SDL_ALPHA_OPAQUE;
    pub use crate::sdl3_pixels::ALPHA_OPAQUE_FLOAT as SDL_ALPHA_OPAQUE_FLOAT;
    pub use crate::sdl3_pixels::ALPHA_TRANSPARENT as SDL_ALPHA_TRANSPARENT;
    pub use crate::sdl3_pixels::ALPHA_TRANSPARENT_FLOAT as SDL_ALPHA_TRANSPARENT_FLOAT;
    pub use crate::sdl3_pixels::BITSPERPIXEL as SDL_BITSPERPIXEL;
    pub use crate::sdl3_pixels::COLORSPACECHROMA as SDL_COLORSPACECHROMA;
    pub use crate::sdl3_pixels::COLORSPACEMATRIX as SDL_COLORSPACEMATRIX;
    pub use crate::sdl3_pixels::COLORSPACEPRIMARIES as SDL_COLORSPACEPRIMARIES;
    pub use crate::sdl3_pixels::COLORSPACERANGE as SDL_COLORSPACERANGE;
    pub use crate::sdl3_pixels::COLORSPACETRANSFER as SDL_COLORSPACETRANSFER;
    pub use crate::sdl3_pixels::COLORSPACETYPE as SDL_COLORSPACETYPE;
    pub use crate::sdl3_pixels::DEFINE_COLORSPACE as SDL_DEFINE_COLORSPACE;
    pub use crate::sdl3_pixels::DEFINE_PIXELFORMAT as SDL_DEFINE_PIXELFORMAT;
    pub use crate::sdl3_pixels::DEFINE_PIXELFOURCC as SDL_DEFINE_PIXELFOURCC;
    pub use crate::sdl3_pixels::ISCOLORSPACE_FULL_RANGE as SDL_ISCOLORSPACE_FULL_RANGE;
    pub use crate::sdl3_pixels::ISCOLORSPACE_LIMITED_RANGE as SDL_ISCOLORSPACE_LIMITED_RANGE;
    pub use crate::sdl3_pixels::ISCOLORSPACE_MATRIX_BT2020_NCL as SDL_ISCOLORSPACE_MATRIX_BT2020_NCL;
    pub use crate::sdl3_pixels::ISCOLORSPACE_MATRIX_BT601 as SDL_ISCOLORSPACE_MATRIX_BT601;
    pub use crate::sdl3_pixels::ISCOLORSPACE_MATRIX_BT709 as SDL_ISCOLORSPACE_MATRIX_BT709;
    pub use crate::sdl3_pixels::ISPIXELFORMAT_10BIT as SDL_ISPIXELFORMAT_10BIT;
    pub use crate::sdl3_pixels::ISPIXELFORMAT_ALPHA as SDL_ISPIXELFORMAT_ALPHA;
    pub use crate::sdl3_pixels::ISPIXELFORMAT_ARRAY as SDL_ISPIXELFORMAT_ARRAY;
    pub use crate::sdl3_pixels::ISPIXELFORMAT_FLOAT as SDL_ISPIXELFORMAT_FLOAT;
    pub use crate::sdl3_pixels::ISPIXELFORMAT_FOURCC as SDL_ISPIXELFORMAT_FOURCC;
    pub use crate::sdl3_pixels::ISPIXELFORMAT_INDEXED as SDL_ISPIXELFORMAT_INDEXED;
    pub use crate::sdl3_pixels::ISPIXELFORMAT_PACKED as SDL_ISPIXELFORMAT_PACKED;
    pub use crate::sdl3_pixels::PIXELARRAYORDER as SDL_PIXELARRAYORDER;
    pub use crate::sdl3_pixels::PIXELFLAG as SDL_PIXELFLAG;
    pub use crate::sdl3_pixels::PIXELLAYOUT as SDL_PIXELLAYOUT;
    pub use crate::sdl3_pixels::PIXELORDER as SDL_PIXELORDER;
    pub use crate::sdl3_pixels::PIXELTYPE as SDL_PIXELTYPE;
    pub use crate::sdl3_pixels::*;
    pub const SDL_PIXELFORMAT_UNKNOWN: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::UNKNOWN;
    pub const SDL_PIXELFORMAT_INDEX1LSB: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::INDEX1LSB;
    pub const SDL_PIXELFORMAT_INDEX1MSB: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::INDEX1MSB;
    pub const SDL_PIXELFORMAT_INDEX2LSB: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::INDEX2LSB;
    pub const SDL_PIXELFORMAT_INDEX2MSB: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::INDEX2MSB;
    pub const SDL_PIXELFORMAT_INDEX4LSB: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::INDEX4LSB;
    pub const SDL_PIXELFORMAT_INDEX4MSB: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::INDEX4MSB;
    pub const SDL_PIXELFORMAT_INDEX8: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::INDEX8;
    pub const SDL_PIXELFORMAT_RGB332: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGB332;
    pub const SDL_PIXELFORMAT_XRGB4444: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XRGB4444;
    pub const SDL_PIXELFORMAT_XBGR4444: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XBGR4444;
    pub const SDL_PIXELFORMAT_XRGB1555: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XRGB1555;
    pub const SDL_PIXELFORMAT_XBGR1555: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XBGR1555;
    pub const SDL_PIXELFORMAT_ARGB4444: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB4444;
    pub const SDL_PIXELFORMAT_RGBA4444: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBA4444;
    pub const SDL_PIXELFORMAT_ABGR4444: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR4444;
    pub const SDL_PIXELFORMAT_BGRA4444: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRA4444;
    pub const SDL_PIXELFORMAT_ARGB1555: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB1555;
    pub const SDL_PIXELFORMAT_RGBA5551: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBA5551;
    pub const SDL_PIXELFORMAT_ABGR1555: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR1555;
    pub const SDL_PIXELFORMAT_BGRA5551: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRA5551;
    pub const SDL_PIXELFORMAT_RGB565: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGB565;
    pub const SDL_PIXELFORMAT_BGR565: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGR565;
    pub const SDL_PIXELFORMAT_RGB24: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGB24;
    pub const SDL_PIXELFORMAT_BGR24: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGR24;
    pub const SDL_PIXELFORMAT_XRGB8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XRGB8888;
    pub const SDL_PIXELFORMAT_RGBX8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBX8888;
    pub const SDL_PIXELFORMAT_XBGR8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XBGR8888;
    pub const SDL_PIXELFORMAT_BGRX8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRX8888;
    pub const SDL_PIXELFORMAT_ARGB8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB8888;
    pub const SDL_PIXELFORMAT_RGBA8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBA8888;
    pub const SDL_PIXELFORMAT_ABGR8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR8888;
    pub const SDL_PIXELFORMAT_BGRA8888: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRA8888;
    pub const SDL_PIXELFORMAT_XRGB2101010: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XRGB2101010;
    pub const SDL_PIXELFORMAT_XBGR2101010: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XBGR2101010;
    pub const SDL_PIXELFORMAT_ARGB2101010: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB2101010;
    pub const SDL_PIXELFORMAT_ABGR2101010: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR2101010;
    pub const SDL_PIXELFORMAT_RGB48: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGB48;
    pub const SDL_PIXELFORMAT_BGR48: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGR48;
    pub const SDL_PIXELFORMAT_RGBA64: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBA64;
    pub const SDL_PIXELFORMAT_ARGB64: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB64;
    pub const SDL_PIXELFORMAT_BGRA64: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRA64;
    pub const SDL_PIXELFORMAT_ABGR64: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR64;
    pub const SDL_PIXELFORMAT_RGB48_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGB48_FLOAT;
    pub const SDL_PIXELFORMAT_BGR48_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGR48_FLOAT;
    pub const SDL_PIXELFORMAT_RGBA64_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBA64_FLOAT;
    pub const SDL_PIXELFORMAT_ARGB64_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB64_FLOAT;
    pub const SDL_PIXELFORMAT_BGRA64_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRA64_FLOAT;
    pub const SDL_PIXELFORMAT_ABGR64_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR64_FLOAT;
    pub const SDL_PIXELFORMAT_RGB96_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGB96_FLOAT;
    pub const SDL_PIXELFORMAT_BGR96_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGR96_FLOAT;
    pub const SDL_PIXELFORMAT_RGBA128_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBA128_FLOAT;
    pub const SDL_PIXELFORMAT_ARGB128_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB128_FLOAT;
    pub const SDL_PIXELFORMAT_BGRA128_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRA128_FLOAT;
    pub const SDL_PIXELFORMAT_ABGR128_FLOAT: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR128_FLOAT;
    pub const SDL_PIXELFORMAT_YV12: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::YV12;
    pub const SDL_PIXELFORMAT_IYUV: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::IYUV;
    pub const SDL_PIXELFORMAT_YUY2: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::YUY2;
    pub const SDL_PIXELFORMAT_UYVY: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::UYVY;
    pub const SDL_PIXELFORMAT_YVYU: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::YVYU;
    pub const SDL_PIXELFORMAT_NV12: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::NV12;
    pub const SDL_PIXELFORMAT_NV21: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::NV21;
    pub const SDL_PIXELFORMAT_P010: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::P010;
    pub const SDL_PIXELFORMAT_EXTERNAL_OES: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::EXTERNAL_OES;
    pub const SDL_PIXELFORMAT_MJPG: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::MJPG;
    pub const SDL_PIXELFORMAT_RGBA32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBA32;
    pub const SDL_PIXELFORMAT_ARGB32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ARGB32;
    pub const SDL_PIXELFORMAT_BGRA32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRA32;
    pub const SDL_PIXELFORMAT_ABGR32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::ABGR32;
    pub const SDL_PIXELFORMAT_RGBX32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::RGBX32;
    pub const SDL_PIXELFORMAT_XRGB32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XRGB32;
    pub const SDL_PIXELFORMAT_BGRX32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::BGRX32;
    pub const SDL_PIXELFORMAT_XBGR32: crate::sdl3_pixels::PixelFormat =
        crate::sdl3_pixels::PixelFormat::XBGR32;
    pub fn SDL_BYTESPERPIXEL(format: crate::sdl3_pixels::PixelFormat) -> u8 {
        let bits = crate::sdl3_pixels::BITSPERPIXEL(format);
        return ((bits + 7) / 8) as u8;
    }
}

pub mod iostream {
    pub use crate::sdl3_iostream::CloseIO as SDL_CloseIO;
    pub use crate::sdl3_iostream::FlushIO as SDL_FlushIO;
    pub use crate::sdl3_iostream::GetIOProperties as SDL_GetIOProperties;
    pub use crate::sdl3_iostream::GetIOSize as SDL_GetIOSize;
    pub use crate::sdl3_iostream::GetIOStatus as SDL_GetIOStatus;
    pub use crate::sdl3_iostream::IOFromConstMem as SDL_IOFromConstMem;
    pub use crate::sdl3_iostream::IOFromDynamicMem as SDL_IOFromDynamicMem;
    pub use crate::sdl3_iostream::IOFromFile as SDL_IOFromFile;
    pub use crate::sdl3_iostream::IOFromMem as SDL_IOFromMem;
    pub use crate::sdl3_iostream::IOStatus as SDL_IOStatus;
    pub use crate::sdl3_iostream::IOStream as SDL_IOStream;
    pub use crate::sdl3_iostream::IOStreamInterface as SDL_IOStreamInterface;
    pub use crate::sdl3_iostream::IOWhence as SDL_IOWhence;
    pub use crate::sdl3_iostream::IOprintf as SDL_IOprintf;
    pub use crate::sdl3_iostream::IOvprintf as SDL_IOvprintf;
    pub use crate::sdl3_iostream::LoadFile as SDL_LoadFile;
    pub use crate::sdl3_iostream::LoadFile_IO as SDL_LoadFile_IO;
    pub use crate::sdl3_iostream::OpenIO as SDL_OpenIO;
    pub use crate::sdl3_iostream::ReadIO as SDL_ReadIO;
    pub use crate::sdl3_iostream::ReadS16BE as SDL_ReadS16BE;
    pub use crate::sdl3_iostream::ReadS16LE as SDL_ReadS16LE;
    pub use crate::sdl3_iostream::ReadS32BE as SDL_ReadS32BE;
    pub use crate::sdl3_iostream::ReadS32LE as SDL_ReadS32LE;
    pub use crate::sdl3_iostream::ReadS64BE as SDL_ReadS64BE;
    pub use crate::sdl3_iostream::ReadS64LE as SDL_ReadS64LE;
    pub use crate::sdl3_iostream::ReadS8 as SDL_ReadS8;
    pub use crate::sdl3_iostream::ReadU16BE as SDL_ReadU16BE;
    pub use crate::sdl3_iostream::ReadU16LE as SDL_ReadU16LE;
    pub use crate::sdl3_iostream::ReadU32BE as SDL_ReadU32BE;
    pub use crate::sdl3_iostream::ReadU32LE as SDL_ReadU32LE;
    pub use crate::sdl3_iostream::ReadU64BE as SDL_ReadU64BE;
    pub use crate::sdl3_iostream::ReadU64LE as SDL_ReadU64LE;
    pub use crate::sdl3_iostream::ReadU8 as SDL_ReadU8;
    pub use crate::sdl3_iostream::SaveFile as SDL_SaveFile;
    pub use crate::sdl3_iostream::SaveFile_IO as SDL_SaveFile_IO;
    pub use crate::sdl3_iostream::SeekIO as SDL_SeekIO;
    pub use crate::sdl3_iostream::TellIO as SDL_TellIO;
    pub use crate::sdl3_iostream::WriteIO as SDL_WriteIO;
    pub use crate::sdl3_iostream::WriteS16BE as SDL_WriteS16BE;
    pub use crate::sdl3_iostream::WriteS16LE as SDL_WriteS16LE;
    pub use crate::sdl3_iostream::WriteS32BE as SDL_WriteS32BE;
    pub use crate::sdl3_iostream::WriteS32LE as SDL_WriteS32LE;
    pub use crate::sdl3_iostream::WriteS64BE as SDL_WriteS64BE;
    pub use crate::sdl3_iostream::WriteS64LE as SDL_WriteS64LE;
    pub use crate::sdl3_iostream::WriteS8 as SDL_WriteS8;
    pub use crate::sdl3_iostream::WriteU16BE as SDL_WriteU16BE;
    pub use crate::sdl3_iostream::WriteU16LE as SDL_WriteU16LE;
    pub use crate::sdl3_iostream::WriteU32BE as SDL_WriteU32BE;
    pub use crate::sdl3_iostream::WriteU32LE as SDL_WriteU32LE;
    pub use crate::sdl3_iostream::WriteU64BE as SDL_WriteU64BE;
    pub use crate::sdl3_iostream::WriteU64LE as SDL_WriteU64LE;
    pub use crate::sdl3_iostream::WriteU8 as SDL_WriteU8;
    pub use crate::sdl3_iostream::IO_SEEK_CUR as SDL_IO_SEEK_CUR;
    pub use crate::sdl3_iostream::IO_SEEK_END as SDL_IO_SEEK_END;
    pub use crate::sdl3_iostream::IO_SEEK_SET as SDL_IO_SEEK_SET;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_ANDROID_AASSET_POINTER as SDL_PROP_IOSTREAM_ANDROID_AASSET_POINTER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_DYNAMIC_CHUNKSIZE_NUMBER as SDL_PROP_IOSTREAM_DYNAMIC_CHUNKSIZE_NUMBER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_DYNAMIC_MEMORY_POINTER as SDL_PROP_IOSTREAM_DYNAMIC_MEMORY_POINTER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_FILE_DESCRIPTOR_NUMBER as SDL_PROP_IOSTREAM_FILE_DESCRIPTOR_NUMBER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_MEMORY_FREE_FUNC_POINTER as SDL_PROP_IOSTREAM_MEMORY_FREE_FUNC_POINTER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_MEMORY_POINTER as SDL_PROP_IOSTREAM_MEMORY_POINTER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_MEMORY_SIZE_NUMBER as SDL_PROP_IOSTREAM_MEMORY_SIZE_NUMBER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_STDIO_FILE_POINTER as SDL_PROP_IOSTREAM_STDIO_FILE_POINTER;
    pub use crate::sdl3_iostream::PROP_IOSTREAM_WINDOWS_HANDLE_POINTER as SDL_PROP_IOSTREAM_WINDOWS_HANDLE_POINTER;
    pub use crate::sdl3_iostream::*;
}

pub mod loadso {
    pub use crate::sdl3_loadso::LoadFunction as SDL_LoadFunction;
    pub use crate::sdl3_loadso::LoadObject as SDL_LoadObject;
    pub use crate::sdl3_loadso::SharedObject as SDL_SharedObject;
    pub use crate::sdl3_loadso::UnloadObject as SDL_UnloadObject;
    pub use crate::sdl3_loadso::*;
}

pub mod events {
    pub use crate::sdl3_events::AddEventWatch as SDL_AddEventWatch;
    pub use crate::sdl3_events::AudioDeviceEvent as SDL_AudioDeviceEvent;
    pub use crate::sdl3_events::CameraDeviceEvent as SDL_CameraDeviceEvent;
    pub use crate::sdl3_events::ClipboardEvent as SDL_ClipboardEvent;
    pub use crate::sdl3_events::CommonEvent as SDL_CommonEvent;
    pub use crate::sdl3_events::DisplayEvent as SDL_DisplayEvent;
    pub use crate::sdl3_events::DropEvent as SDL_DropEvent;
    pub use crate::sdl3_events::Event as SDL_Event;
    pub use crate::sdl3_events::EventAction as SDL_EventAction;
    pub use crate::sdl3_events::EventEnabled as SDL_EventEnabled;
    pub use crate::sdl3_events::EventFilter as SDL_EventFilter;
    pub use crate::sdl3_events::EventType as SDL_EventType;
    pub use crate::sdl3_events::FilterEvents as SDL_FilterEvents;
    pub use crate::sdl3_events::FlushEvent as SDL_FlushEvent;
    pub use crate::sdl3_events::FlushEvents as SDL_FlushEvents;
    pub use crate::sdl3_events::GamepadAxisEvent as SDL_GamepadAxisEvent;
    pub use crate::sdl3_events::GamepadButtonEvent as SDL_GamepadButtonEvent;
    pub use crate::sdl3_events::GamepadDeviceEvent as SDL_GamepadDeviceEvent;
    pub use crate::sdl3_events::GamepadSensorEvent as SDL_GamepadSensorEvent;
    pub use crate::sdl3_events::GamepadTouchpadEvent as SDL_GamepadTouchpadEvent;
    pub use crate::sdl3_events::GetEventDescription as SDL_GetEventDescription;
    pub use crate::sdl3_events::GetEventFilter as SDL_GetEventFilter;
    pub use crate::sdl3_events::GetWindowFromEvent as SDL_GetWindowFromEvent;
    pub use crate::sdl3_events::HasEvent as SDL_HasEvent;
    pub use crate::sdl3_events::HasEvents as SDL_HasEvents;
    pub use crate::sdl3_events::JoyAxisEvent as SDL_JoyAxisEvent;
    pub use crate::sdl3_events::JoyBallEvent as SDL_JoyBallEvent;
    pub use crate::sdl3_events::JoyBatteryEvent as SDL_JoyBatteryEvent;
    pub use crate::sdl3_events::JoyButtonEvent as SDL_JoyButtonEvent;
    pub use crate::sdl3_events::JoyDeviceEvent as SDL_JoyDeviceEvent;
    pub use crate::sdl3_events::JoyHatEvent as SDL_JoyHatEvent;
    pub use crate::sdl3_events::KeyboardDeviceEvent as SDL_KeyboardDeviceEvent;
    pub use crate::sdl3_events::KeyboardEvent as SDL_KeyboardEvent;
    pub use crate::sdl3_events::MouseButtonEvent as SDL_MouseButtonEvent;
    pub use crate::sdl3_events::MouseDeviceEvent as SDL_MouseDeviceEvent;
    pub use crate::sdl3_events::MouseMotionEvent as SDL_MouseMotionEvent;
    pub use crate::sdl3_events::MouseWheelEvent as SDL_MouseWheelEvent;
    pub use crate::sdl3_events::PeepEvents as SDL_PeepEvents;
    pub use crate::sdl3_events::PenAxisEvent as SDL_PenAxisEvent;
    pub use crate::sdl3_events::PenButtonEvent as SDL_PenButtonEvent;
    pub use crate::sdl3_events::PenMotionEvent as SDL_PenMotionEvent;
    pub use crate::sdl3_events::PenProximityEvent as SDL_PenProximityEvent;
    pub use crate::sdl3_events::PenTouchEvent as SDL_PenTouchEvent;
    pub use crate::sdl3_events::PinchFingerEvent as SDL_PinchFingerEvent;
    pub use crate::sdl3_events::PollEvent as SDL_PollEvent;
    pub use crate::sdl3_events::PumpEvents as SDL_PumpEvents;
    pub use crate::sdl3_events::PushEvent as SDL_PushEvent;
    pub use crate::sdl3_events::QuitEvent as SDL_QuitEvent;
    pub use crate::sdl3_events::RegisterEvents as SDL_RegisterEvents;
    pub use crate::sdl3_events::RemoveEventWatch as SDL_RemoveEventWatch;
    pub use crate::sdl3_events::RenderEvent as SDL_RenderEvent;
    pub use crate::sdl3_events::SensorEvent as SDL_SensorEvent;
    pub use crate::sdl3_events::SetEventEnabled as SDL_SetEventEnabled;
    pub use crate::sdl3_events::SetEventFilter as SDL_SetEventFilter;
    pub use crate::sdl3_events::TextEditingCandidatesEvent as SDL_TextEditingCandidatesEvent;
    pub use crate::sdl3_events::TextEditingEvent as SDL_TextEditingEvent;
    pub use crate::sdl3_events::TextInputEvent as SDL_TextInputEvent;
    pub use crate::sdl3_events::TouchFingerEvent as SDL_TouchFingerEvent;
    pub use crate::sdl3_events::UserEvent as SDL_UserEvent;
    pub use crate::sdl3_events::WaitEvent as SDL_WaitEvent;
    pub use crate::sdl3_events::WaitEventTimeout as SDL_WaitEventTimeout;
    pub use crate::sdl3_events::WindowEvent as SDL_WindowEvent;
    pub use crate::sdl3_events::*;
    pub const SDL_EVENT_FIRST: crate::sdl3_events::EventType = crate::sdl3_events::EventType::FIRST;
    pub const SDL_EVENT_QUIT: crate::sdl3_events::EventType = crate::sdl3_events::EventType::QUIT;
    pub const SDL_EVENT_TERMINATING: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::TERMINATING;
    pub const SDL_EVENT_LOW_MEMORY: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::LOW_MEMORY;
    pub const SDL_EVENT_WILL_ENTER_BACKGROUND: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WILL_ENTER_BACKGROUND;
    pub const SDL_EVENT_DID_ENTER_BACKGROUND: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DID_ENTER_BACKGROUND;
    pub const SDL_EVENT_WILL_ENTER_FOREGROUND: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WILL_ENTER_FOREGROUND;
    pub const SDL_EVENT_DID_ENTER_FOREGROUND: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DID_ENTER_FOREGROUND;
    pub const SDL_EVENT_LOCALE_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::LOCALE_CHANGED;
    pub const SDL_EVENT_SYSTEM_THEME_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::SYSTEM_THEME_CHANGED;
    pub const SDL_EVENT_DISPLAY_ORIENTATION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_ORIENTATION;
    pub const SDL_EVENT_DISPLAY_ADDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_ADDED;
    pub const SDL_EVENT_DISPLAY_REMOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_REMOVED;
    pub const SDL_EVENT_DISPLAY_MOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_MOVED;
    pub const SDL_EVENT_DISPLAY_DESKTOP_MODE_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_DESKTOP_MODE_CHANGED;
    pub const SDL_EVENT_DISPLAY_CURRENT_MODE_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_CURRENT_MODE_CHANGED;
    pub const SDL_EVENT_DISPLAY_CONTENT_SCALE_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_CONTENT_SCALE_CHANGED;
    pub const SDL_EVENT_DISPLAY_USABLE_BOUNDS_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DISPLAY_USABLE_BOUNDS_CHANGED;
    pub const SDL_EVENT_WINDOW_SHOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_SHOWN;
    pub const SDL_EVENT_WINDOW_HIDDEN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_HIDDEN;
    pub const SDL_EVENT_WINDOW_EXPOSED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_EXPOSED;
    pub const SDL_EVENT_WINDOW_MOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_MOVED;
    pub const SDL_EVENT_WINDOW_RESIZED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_RESIZED;
    pub const SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_PIXEL_SIZE_CHANGED;
    pub const SDL_EVENT_WINDOW_METAL_VIEW_RESIZED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_METAL_VIEW_RESIZED;
    pub const SDL_EVENT_WINDOW_MINIMIZED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_MINIMIZED;
    pub const SDL_EVENT_WINDOW_MAXIMIZED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_MAXIMIZED;
    pub const SDL_EVENT_WINDOW_RESTORED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_RESTORED;
    pub const SDL_EVENT_WINDOW_MOUSE_ENTER: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_MOUSE_ENTER;
    pub const SDL_EVENT_WINDOW_MOUSE_LEAVE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_MOUSE_LEAVE;
    pub const SDL_EVENT_WINDOW_FOCUS_GAINED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_FOCUS_GAINED;
    pub const SDL_EVENT_WINDOW_FOCUS_LOST: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_FOCUS_LOST;
    pub const SDL_EVENT_WINDOW_CLOSE_REQUESTED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_CLOSE_REQUESTED;
    pub const SDL_EVENT_WINDOW_HIT_TEST: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_HIT_TEST;
    pub const SDL_EVENT_WINDOW_ICCPROF_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_ICCPROF_CHANGED;
    pub const SDL_EVENT_WINDOW_DISPLAY_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_DISPLAY_CHANGED;
    pub const SDL_EVENT_WINDOW_DISPLAY_SCALE_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_DISPLAY_SCALE_CHANGED;
    pub const SDL_EVENT_WINDOW_SAFE_AREA_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_SAFE_AREA_CHANGED;
    pub const SDL_EVENT_WINDOW_OCCLUDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_OCCLUDED;
    pub const SDL_EVENT_WINDOW_ENTER_FULLSCREEN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_ENTER_FULLSCREEN;
    pub const SDL_EVENT_WINDOW_LEAVE_FULLSCREEN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_LEAVE_FULLSCREEN;
    pub const SDL_EVENT_WINDOW_DESTROYED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_DESTROYED;
    pub const SDL_EVENT_WINDOW_HDR_STATE_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::WINDOW_HDR_STATE_CHANGED;
    pub const SDL_EVENT_KEY_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::KEY_DOWN;
    pub const SDL_EVENT_KEY_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::KEY_UP;
    pub const SDL_EVENT_TEXT_EDITING: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::TEXT_EDITING;
    pub const SDL_EVENT_TEXT_INPUT: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::TEXT_INPUT;
    pub const SDL_EVENT_KEYMAP_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::KEYMAP_CHANGED;
    pub const SDL_EVENT_KEYBOARD_ADDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::KEYBOARD_ADDED;
    pub const SDL_EVENT_KEYBOARD_REMOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::KEYBOARD_REMOVED;
    pub const SDL_EVENT_TEXT_EDITING_CANDIDATES: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::TEXT_EDITING_CANDIDATES;
    pub const SDL_EVENT_SCREEN_KEYBOARD_SHOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::SCREEN_KEYBOARD_SHOWN;
    pub const SDL_EVENT_SCREEN_KEYBOARD_HIDDEN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::SCREEN_KEYBOARD_HIDDEN;
    pub const SDL_EVENT_MOUSE_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::MOUSE_MOTION;
    pub const SDL_EVENT_MOUSE_BUTTON_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::MOUSE_BUTTON_DOWN;
    pub const SDL_EVENT_MOUSE_BUTTON_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::MOUSE_BUTTON_UP;
    pub const SDL_EVENT_MOUSE_WHEEL: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::MOUSE_WHEEL;
    pub const SDL_EVENT_MOUSE_ADDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::MOUSE_ADDED;
    pub const SDL_EVENT_MOUSE_REMOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::MOUSE_REMOVED;
    pub const SDL_EVENT_JOYSTICK_AXIS_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_AXIS_MOTION;
    pub const SDL_EVENT_JOYSTICK_BALL_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_BALL_MOTION;
    pub const SDL_EVENT_JOYSTICK_HAT_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_HAT_MOTION;
    pub const SDL_EVENT_JOYSTICK_BUTTON_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_BUTTON_DOWN;
    pub const SDL_EVENT_JOYSTICK_BUTTON_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_BUTTON_UP;
    pub const SDL_EVENT_JOYSTICK_ADDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_ADDED;
    pub const SDL_EVENT_JOYSTICK_REMOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_REMOVED;
    pub const SDL_EVENT_JOYSTICK_BATTERY_UPDATED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_BATTERY_UPDATED;
    pub const SDL_EVENT_JOYSTICK_UPDATE_COMPLETE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::JOYSTICK_UPDATE_COMPLETE;
    pub const SDL_EVENT_GAMEPAD_AXIS_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_AXIS_MOTION;
    pub const SDL_EVENT_GAMEPAD_BUTTON_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_BUTTON_DOWN;
    pub const SDL_EVENT_GAMEPAD_BUTTON_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_BUTTON_UP;
    pub const SDL_EVENT_GAMEPAD_ADDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_ADDED;
    pub const SDL_EVENT_GAMEPAD_REMOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_REMOVED;
    pub const SDL_EVENT_GAMEPAD_REMAPPED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_REMAPPED;
    pub const SDL_EVENT_GAMEPAD_TOUCHPAD_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_TOUCHPAD_DOWN;
    pub const SDL_EVENT_GAMEPAD_TOUCHPAD_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_TOUCHPAD_MOTION;
    pub const SDL_EVENT_GAMEPAD_TOUCHPAD_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_TOUCHPAD_UP;
    pub const SDL_EVENT_GAMEPAD_SENSOR_UPDATE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_SENSOR_UPDATE;
    pub const SDL_EVENT_GAMEPAD_UPDATE_COMPLETE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_UPDATE_COMPLETE;
    pub const SDL_EVENT_GAMEPAD_STEAM_HANDLE_UPDATED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::GAMEPAD_STEAM_HANDLE_UPDATED;
    pub const SDL_EVENT_FINGER_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::FINGER_DOWN;
    pub const SDL_EVENT_FINGER_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::FINGER_UP;
    pub const SDL_EVENT_FINGER_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::FINGER_MOTION;
    pub const SDL_EVENT_FINGER_CANCELED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::FINGER_CANCELED;
    pub const SDL_EVENT_PINCH_BEGIN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PINCH_BEGIN;
    pub const SDL_EVENT_PINCH_UPDATE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PINCH_UPDATE;
    pub const SDL_EVENT_PINCH_END: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PINCH_END;
    pub const SDL_EVENT_CLIPBOARD_UPDATE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::CLIPBOARD_UPDATE;
    pub const SDL_EVENT_DROP_FILE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DROP_FILE;
    pub const SDL_EVENT_DROP_TEXT: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DROP_TEXT;
    pub const SDL_EVENT_DROP_BEGIN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DROP_BEGIN;
    pub const SDL_EVENT_DROP_COMPLETE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DROP_COMPLETE;
    pub const SDL_EVENT_DROP_POSITION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::DROP_POSITION;
    pub const SDL_EVENT_AUDIO_DEVICE_ADDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::AUDIO_DEVICE_ADDED;
    pub const SDL_EVENT_AUDIO_DEVICE_REMOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::AUDIO_DEVICE_REMOVED;
    pub const SDL_EVENT_AUDIO_DEVICE_FORMAT_CHANGED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::AUDIO_DEVICE_FORMAT_CHANGED;
    pub const SDL_EVENT_SENSOR_UPDATE: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::SENSOR_UPDATE;
    pub const SDL_EVENT_PEN_PROXIMITY_IN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_PROXIMITY_IN;
    pub const SDL_EVENT_PEN_PROXIMITY_OUT: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_PROXIMITY_OUT;
    pub const SDL_EVENT_PEN_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_DOWN;
    pub const SDL_EVENT_PEN_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_UP;
    pub const SDL_EVENT_PEN_BUTTON_DOWN: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_BUTTON_DOWN;
    pub const SDL_EVENT_PEN_BUTTON_UP: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_BUTTON_UP;
    pub const SDL_EVENT_PEN_MOTION: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_MOTION;
    pub const SDL_EVENT_PEN_AXIS: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PEN_AXIS;
    pub const SDL_EVENT_CAMERA_DEVICE_ADDED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::CAMERA_DEVICE_ADDED;
    pub const SDL_EVENT_CAMERA_DEVICE_REMOVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::CAMERA_DEVICE_REMOVED;
    pub const SDL_EVENT_CAMERA_DEVICE_APPROVED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::CAMERA_DEVICE_APPROVED;
    pub const SDL_EVENT_CAMERA_DEVICE_DENIED: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::CAMERA_DEVICE_DENIED;
    pub const SDL_EVENT_RENDER_TARGETS_RESET: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::RENDER_TARGETS_RESET;
    pub const SDL_EVENT_RENDER_DEVICE_RESET: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::RENDER_DEVICE_RESET;
    pub const SDL_EVENT_RENDER_DEVICE_LOST: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::RENDER_DEVICE_LOST;
    pub const SDL_EVENT_PRIVATE0: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PRIVATE0;
    pub const SDL_EVENT_PRIVATE1: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PRIVATE1;
    pub const SDL_EVENT_PRIVATE2: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PRIVATE2;
    pub const SDL_EVENT_PRIVATE3: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::PRIVATE3;
    pub const SDL_EVENT_POLL_SENTINEL: crate::sdl3_events::EventType =
        crate::sdl3_events::EventType::POLL_SENTINEL;
    pub const SDL_EVENT_USER: crate::sdl3_events::EventType = crate::sdl3_events::EventType::USER;
    pub const SDL_EVENT_LAST: crate::sdl3_events::EventType = crate::sdl3_events::EventType::LAST;
    /// Event action constant.
    pub const SDL_ADDEVENT: crate::sdl3_events::EventAction =
        crate::sdl3_events::EventAction::ADDEVENT;
    /// Event action constant.
    pub const SDL_PEEKEVENT: crate::sdl3_events::EventAction =
        crate::sdl3_events::EventAction::PEEKEVENT;
    /// Event action constant.
    pub const SDL_GETEVENT: crate::sdl3_events::EventAction =
        crate::sdl3_events::EventAction::GETEVENT;
}

pub mod video {
    pub use crate::sdl3_video::*;
    pub const SDL_WINDOW_FILL_DOCUMENT: crate::sdl3_video::WindowFlags =
        crate::sdl3_video::WindowFlags(1u64 << 21);
    pub use crate::sdl3_video::gl_set_proc_address as SDL_gl_set_proc_address;
    pub use crate::sdl3_video::CreatePopupWindow as SDL_CreatePopupWindow;
    pub use crate::sdl3_video::CreateWindow as SDL_CreateWindow;
    pub use crate::sdl3_video::CreateWindowWithProperties as SDL_CreateWindowWithProperties;
    pub use crate::sdl3_video::DestroyWindow as SDL_DestroyWindow;
    pub use crate::sdl3_video::DestroyWindowSurface as SDL_DestroyWindowSurface;
    pub use crate::sdl3_video::DisableScreenSaver as SDL_DisableScreenSaver;
    pub use crate::sdl3_video::DisplayID as SDL_DisplayID;
    pub use crate::sdl3_video::DisplayMode as SDL_DisplayMode;
    pub use crate::sdl3_video::DisplayModeData as SDL_DisplayModeData;
    pub use crate::sdl3_video::DisplayOrientation as SDL_DisplayOrientation;
    pub use crate::sdl3_video::EGLAttrib as SDL_EGLAttrib;
    pub use crate::sdl3_video::EGLAttribArrayCallback as SDL_EGLAttribArrayCallback;
    pub use crate::sdl3_video::EGLConfig as SDL_EGLConfig;
    pub use crate::sdl3_video::EGLDisplay as SDL_EGLDisplay;
    pub use crate::sdl3_video::EGLIntArrayCallback as SDL_EGLIntArrayCallback;
    pub use crate::sdl3_video::EGLSurface as SDL_EGLSurface;
    pub use crate::sdl3_video::EGL_GetCurrentConfig as SDL_EGL_GetCurrentConfig;
    pub use crate::sdl3_video::EGL_GetCurrentDisplay as SDL_EGL_GetCurrentDisplay;
    pub use crate::sdl3_video::EGL_GetProcAddress as SDL_EGL_GetProcAddress;
    pub use crate::sdl3_video::EGL_GetWindowSurface as SDL_EGL_GetWindowSurface;
    pub use crate::sdl3_video::EGL_SetAttributeCallbacks as SDL_EGL_SetAttributeCallbacks;
    pub use crate::sdl3_video::EGLint as SDL_EGLint;
    pub use crate::sdl3_video::EnableScreenSaver as SDL_EnableScreenSaver;
    pub use crate::sdl3_video::FlashOperation as SDL_FlashOperation;
    pub use crate::sdl3_video::FlashWindow as SDL_FlashWindow;
    pub use crate::sdl3_video::GLAttr as SDL_GLAttr;
    pub use crate::sdl3_video::GLContext as SDL_GLContext;
    pub use crate::sdl3_video::GLContextFlag as SDL_GLContextFlag;
    pub use crate::sdl3_video::GLContextFlagBit as SDL_GLContextFlagBit;
    pub use crate::sdl3_video::GLContextReleaseFlag as SDL_GLContextReleaseFlag;
    pub use crate::sdl3_video::GLContextReleaseFlagBit as SDL_GLContextReleaseFlagBit;
    pub use crate::sdl3_video::GLContextResetNotification as SDL_GLContextResetNotification;
    pub use crate::sdl3_video::GLContextResetNotificationFlag as SDL_GLContextResetNotificationFlag;
    pub use crate::sdl3_video::GLContextState as SDL_GLContextState;
    pub use crate::sdl3_video::GLProfile as SDL_GLProfile;
    pub use crate::sdl3_video::GLProfileFlag as SDL_GLProfileFlag;
    pub use crate::sdl3_video::GL_CreateContext as SDL_GL_CreateContext;
    pub use crate::sdl3_video::GL_DestroyContext as SDL_GL_DestroyContext;
    pub use crate::sdl3_video::GL_ExtensionSupported as SDL_GL_ExtensionSupported;
    pub use crate::sdl3_video::GL_GetAttribute as SDL_GL_GetAttribute;
    pub use crate::sdl3_video::GL_GetCurrentContext as SDL_GL_GetCurrentContext;
    pub use crate::sdl3_video::GL_GetCurrentWindow as SDL_GL_GetCurrentWindow;
    pub use crate::sdl3_video::GL_GetProcAddress as SDL_GL_GetProcAddress;
    pub use crate::sdl3_video::GL_GetSwapInterval as SDL_GL_GetSwapInterval;
    pub use crate::sdl3_video::GL_LoadLibrary as SDL_GL_LoadLibrary;
    pub use crate::sdl3_video::GL_MakeCurrent as SDL_GL_MakeCurrent;
    pub use crate::sdl3_video::GL_ResetAttributes as SDL_GL_ResetAttributes;
    pub use crate::sdl3_video::GL_SetAttribute as SDL_GL_SetAttribute;
    pub use crate::sdl3_video::GL_SetSwapInterval as SDL_GL_SetSwapInterval;
    pub use crate::sdl3_video::GL_SwapWindow as SDL_GL_SwapWindow;
    pub use crate::sdl3_video::GL_UnloadLibrary as SDL_GL_UnloadLibrary;
    pub use crate::sdl3_video::GetClosestFullscreenDisplayMode as SDL_GetClosestFullscreenDisplayMode;
    pub use crate::sdl3_video::GetCurrentDisplayMode as SDL_GetCurrentDisplayMode;
    pub use crate::sdl3_video::GetCurrentDisplayOrientation as SDL_GetCurrentDisplayOrientation;
    pub use crate::sdl3_video::GetCurrentVideoDriver as SDL_GetCurrentVideoDriver;
    pub use crate::sdl3_video::GetDesktopDisplayMode as SDL_GetDesktopDisplayMode;
    pub use crate::sdl3_video::GetDisplayBounds as SDL_GetDisplayBounds;
    pub use crate::sdl3_video::GetDisplayContentScale as SDL_GetDisplayContentScale;
    pub use crate::sdl3_video::GetDisplayForPoint as SDL_GetDisplayForPoint;
    pub use crate::sdl3_video::GetDisplayForRect as SDL_GetDisplayForRect;
    pub use crate::sdl3_video::GetDisplayForWindow as SDL_GetDisplayForWindow;
    pub use crate::sdl3_video::GetDisplayName as SDL_GetDisplayName;
    pub use crate::sdl3_video::GetDisplayProperties as SDL_GetDisplayProperties;
    pub use crate::sdl3_video::GetDisplayUsableBounds as SDL_GetDisplayUsableBounds;
    pub use crate::sdl3_video::GetDisplays as SDL_GetDisplays;
    pub use crate::sdl3_video::GetFullscreenDisplayModes as SDL_GetFullscreenDisplayModes;
    pub use crate::sdl3_video::GetGrabbedWindow as SDL_GetGrabbedWindow;
    pub use crate::sdl3_video::GetNaturalDisplayOrientation as SDL_GetNaturalDisplayOrientation;
    pub use crate::sdl3_video::GetNumVideoDrivers as SDL_GetNumVideoDrivers;
    pub use crate::sdl3_video::GetPrimaryDisplay as SDL_GetPrimaryDisplay;
    pub use crate::sdl3_video::GetSystemTheme as SDL_GetSystemTheme;
    pub use crate::sdl3_video::GetVideoDriver as SDL_GetVideoDriver;
    pub use crate::sdl3_video::GetWindowAspectRatio as SDL_GetWindowAspectRatio;
    pub use crate::sdl3_video::GetWindowBordersSize as SDL_GetWindowBordersSize;
    pub use crate::sdl3_video::GetWindowDisplayScale as SDL_GetWindowDisplayScale;
    pub use crate::sdl3_video::GetWindowFlags as SDL_GetWindowFlags;
    pub use crate::sdl3_video::GetWindowFromID as SDL_GetWindowFromID;
    pub use crate::sdl3_video::GetWindowFullscreenMode as SDL_GetWindowFullscreenMode;
    pub use crate::sdl3_video::GetWindowICCProfile as SDL_GetWindowICCProfile;
    pub use crate::sdl3_video::GetWindowID as SDL_GetWindowID;
    pub use crate::sdl3_video::GetWindowKeyboardGrab as SDL_GetWindowKeyboardGrab;
    pub use crate::sdl3_video::GetWindowMaximumSize as SDL_GetWindowMaximumSize;
    pub use crate::sdl3_video::GetWindowMinimumSize as SDL_GetWindowMinimumSize;
    pub use crate::sdl3_video::GetWindowMouseGrab as SDL_GetWindowMouseGrab;
    pub use crate::sdl3_video::GetWindowMouseRect as SDL_GetWindowMouseRect;
    pub use crate::sdl3_video::GetWindowOpacity as SDL_GetWindowOpacity;
    pub use crate::sdl3_video::GetWindowParent as SDL_GetWindowParent;
    pub use crate::sdl3_video::GetWindowPixelDensity as SDL_GetWindowPixelDensity;
    pub use crate::sdl3_video::GetWindowPixelFormat as SDL_GetWindowPixelFormat;
    pub use crate::sdl3_video::GetWindowPosition as SDL_GetWindowPosition;
    pub use crate::sdl3_video::GetWindowProgressState as SDL_GetWindowProgressState;
    pub use crate::sdl3_video::GetWindowProgressValue as SDL_GetWindowProgressValue;
    pub use crate::sdl3_video::GetWindowProperties as SDL_GetWindowProperties;
    pub use crate::sdl3_video::GetWindowSafeArea as SDL_GetWindowSafeArea;
    pub use crate::sdl3_video::GetWindowSize as SDL_GetWindowSize;
    pub use crate::sdl3_video::GetWindowSizeInPixels as SDL_GetWindowSizeInPixels;
    pub use crate::sdl3_video::GetWindowSurface as SDL_GetWindowSurface;
    pub use crate::sdl3_video::GetWindowSurfaceVSync as SDL_GetWindowSurfaceVSync;
    pub use crate::sdl3_video::GetWindowTitle as SDL_GetWindowTitle;
    pub use crate::sdl3_video::GetWindows as SDL_GetWindows;
    pub use crate::sdl3_video::HideWindow as SDL_HideWindow;
    pub use crate::sdl3_video::HitTest as SDL_HitTest;
    pub use crate::sdl3_video::HitTestResult as SDL_HitTestResult;
    pub use crate::sdl3_video::MaximizeWindow as SDL_MaximizeWindow;
    pub use crate::sdl3_video::MinimizeWindow as SDL_MinimizeWindow;
    pub use crate::sdl3_video::ProgressState as SDL_ProgressState;
    pub use crate::sdl3_video::RaiseWindow as SDL_RaiseWindow;
    pub use crate::sdl3_video::RestoreWindow as SDL_RestoreWindow;
    pub use crate::sdl3_video::ScreenSaverEnabled as SDL_ScreenSaverEnabled;
    pub use crate::sdl3_video::SetWindowAlwaysOnTop as SDL_SetWindowAlwaysOnTop;
    pub use crate::sdl3_video::SetWindowAspectRatio as SDL_SetWindowAspectRatio;
    pub use crate::sdl3_video::SetWindowBordered as SDL_SetWindowBordered;
    pub use crate::sdl3_video::SetWindowFillDocument as SDL_SetWindowFillDocument;
    pub use crate::sdl3_video::SetWindowFocusable as SDL_SetWindowFocusable;
    pub use crate::sdl3_video::SetWindowFullscreen as SDL_SetWindowFullscreen;
    pub use crate::sdl3_video::SetWindowFullscreenMode as SDL_SetWindowFullscreenMode;
    pub use crate::sdl3_video::SetWindowHitTest as SDL_SetWindowHitTest;
    pub use crate::sdl3_video::SetWindowIcon as SDL_SetWindowIcon;
    pub use crate::sdl3_video::SetWindowKeyboardGrab as SDL_SetWindowKeyboardGrab;
    pub use crate::sdl3_video::SetWindowMaximumSize as SDL_SetWindowMaximumSize;
    pub use crate::sdl3_video::SetWindowMinimumSize as SDL_SetWindowMinimumSize;
    pub use crate::sdl3_video::SetWindowModal as SDL_SetWindowModal;
    pub use crate::sdl3_video::SetWindowMouseGrab as SDL_SetWindowMouseGrab;
    pub use crate::sdl3_video::SetWindowMouseRect as SDL_SetWindowMouseRect;
    pub use crate::sdl3_video::SetWindowOpacity as SDL_SetWindowOpacity;
    pub use crate::sdl3_video::SetWindowParent as SDL_SetWindowParent;
    pub use crate::sdl3_video::SetWindowPosition as SDL_SetWindowPosition;
    pub use crate::sdl3_video::SetWindowProgressState as SDL_SetWindowProgressState;
    pub use crate::sdl3_video::SetWindowProgressValue as SDL_SetWindowProgressValue;
    pub use crate::sdl3_video::SetWindowResizable as SDL_SetWindowResizable;
    pub use crate::sdl3_video::SetWindowShape as SDL_SetWindowShape;
    pub use crate::sdl3_video::SetWindowSize as SDL_SetWindowSize;
    pub use crate::sdl3_video::SetWindowSurfaceVSync as SDL_SetWindowSurfaceVSync;
    pub use crate::sdl3_video::SetWindowTitle as SDL_SetWindowTitle;
    pub use crate::sdl3_video::ShowWindow as SDL_ShowWindow;
    pub use crate::sdl3_video::ShowWindowSystemMenu as SDL_ShowWindowSystemMenu;
    pub use crate::sdl3_video::SyncWindow as SDL_SyncWindow;
    pub use crate::sdl3_video::SystemTheme as SDL_SystemTheme;
    pub use crate::sdl3_video::UpdateWindowSurface as SDL_UpdateWindowSurface;
    pub use crate::sdl3_video::UpdateWindowSurfaceRects as SDL_UpdateWindowSurfaceRects;
    pub use crate::sdl3_video::Window as SDL_Window;
    pub use crate::sdl3_video::WindowFlag as SDL_WindowFlag;
    pub use crate::sdl3_video::WindowFlags as SDL_WindowFlags;
    pub use crate::sdl3_video::WindowHasSurface as SDL_WindowHasSurface;
    pub use crate::sdl3_video::WindowID as SDL_WindowID;
    pub use crate::sdl3_video::GL_ACCELERATED_VISUAL as SDL_GL_ACCELERATED_VISUAL;
    pub use crate::sdl3_video::GL_ACCUM_ALPHA_SIZE as SDL_GL_ACCUM_ALPHA_SIZE;
    pub use crate::sdl3_video::GL_ACCUM_BLUE_SIZE as SDL_GL_ACCUM_BLUE_SIZE;
    pub use crate::sdl3_video::GL_ACCUM_GREEN_SIZE as SDL_GL_ACCUM_GREEN_SIZE;
    pub use crate::sdl3_video::GL_ACCUM_RED_SIZE as SDL_GL_ACCUM_RED_SIZE;
    pub use crate::sdl3_video::GL_ALPHA_SIZE as SDL_GL_ALPHA_SIZE;
    pub use crate::sdl3_video::GL_BLUE_SIZE as SDL_GL_BLUE_SIZE;
    pub use crate::sdl3_video::GL_BUFFER_SIZE as SDL_GL_BUFFER_SIZE;
    pub use crate::sdl3_video::GL_CONTEXT_DEBUG_FLAG as SDL_GL_CONTEXT_DEBUG_FLAG;
    pub use crate::sdl3_video::GL_CONTEXT_FLAGS as SDL_GL_CONTEXT_FLAGS;
    pub use crate::sdl3_video::GL_CONTEXT_FORWARD_COMPATIBLE_FLAG as SDL_GL_CONTEXT_FORWARD_COMPATIBLE_FLAG;
    pub use crate::sdl3_video::GL_CONTEXT_MAJOR_VERSION as SDL_GL_CONTEXT_MAJOR_VERSION;
    pub use crate::sdl3_video::GL_CONTEXT_MINOR_VERSION as SDL_GL_CONTEXT_MINOR_VERSION;
    pub use crate::sdl3_video::GL_CONTEXT_NO_ERROR as SDL_GL_CONTEXT_NO_ERROR;
    pub use crate::sdl3_video::GL_CONTEXT_PROFILE_COMPATIBILITY as SDL_GL_CONTEXT_PROFILE_COMPATIBILITY;
    pub use crate::sdl3_video::GL_CONTEXT_PROFILE_CORE as SDL_GL_CONTEXT_PROFILE_CORE;
    pub use crate::sdl3_video::GL_CONTEXT_PROFILE_ES as SDL_GL_CONTEXT_PROFILE_ES;
    pub use crate::sdl3_video::GL_CONTEXT_PROFILE_MASK as SDL_GL_CONTEXT_PROFILE_MASK;
    pub use crate::sdl3_video::GL_CONTEXT_RELEASE_BEHAVIOR as SDL_GL_CONTEXT_RELEASE_BEHAVIOR;
    pub use crate::sdl3_video::GL_CONTEXT_RELEASE_BEHAVIOR_FLUSH as SDL_GL_CONTEXT_RELEASE_BEHAVIOR_FLUSH;
    pub use crate::sdl3_video::GL_CONTEXT_RELEASE_BEHAVIOR_NONE as SDL_GL_CONTEXT_RELEASE_BEHAVIOR_NONE;
    pub use crate::sdl3_video::GL_CONTEXT_RESET_ISOLATION_FLAG as SDL_GL_CONTEXT_RESET_ISOLATION_FLAG;
    pub use crate::sdl3_video::GL_CONTEXT_RESET_LOSE_CONTEXT as SDL_GL_CONTEXT_RESET_LOSE_CONTEXT;
    pub use crate::sdl3_video::GL_CONTEXT_RESET_NOTIFICATION as SDL_GL_CONTEXT_RESET_NOTIFICATION;
    pub use crate::sdl3_video::GL_CONTEXT_RESET_NO_NOTIFICATION as SDL_GL_CONTEXT_RESET_NO_NOTIFICATION;
    pub use crate::sdl3_video::GL_CONTEXT_ROBUST_ACCESS_FLAG as SDL_GL_CONTEXT_ROBUST_ACCESS_FLAG;
    pub use crate::sdl3_video::GL_DEPTH_SIZE as SDL_GL_DEPTH_SIZE;
    pub use crate::sdl3_video::GL_DOUBLEBUFFER as SDL_GL_DOUBLEBUFFER;
    pub use crate::sdl3_video::GL_EGL_PLATFORM as SDL_GL_EGL_PLATFORM;
    pub use crate::sdl3_video::GL_FLOATBUFFERS as SDL_GL_FLOATBUFFERS;
    pub use crate::sdl3_video::GL_FRAMEBUFFER_SRGB_CAPABLE as SDL_GL_FRAMEBUFFER_SRGB_CAPABLE;
    pub use crate::sdl3_video::GL_GREEN_SIZE as SDL_GL_GREEN_SIZE;
    pub use crate::sdl3_video::GL_MULTISAMPLEBUFFERS as SDL_GL_MULTISAMPLEBUFFERS;
    pub use crate::sdl3_video::GL_MULTISAMPLESAMPLES as SDL_GL_MULTISAMPLESAMPLES;
    pub use crate::sdl3_video::GL_RED_SIZE as SDL_GL_RED_SIZE;
    pub use crate::sdl3_video::GL_RETAINED_BACKING as SDL_GL_RETAINED_BACKING;
    pub use crate::sdl3_video::GL_SHARE_WITH_CURRENT_CONTEXT as SDL_GL_SHARE_WITH_CURRENT_CONTEXT;
    pub use crate::sdl3_video::GL_STENCIL_SIZE as SDL_GL_STENCIL_SIZE;
    pub use crate::sdl3_video::GL_STEREO as SDL_GL_STEREO;
    pub use crate::sdl3_video::PROP_DISPLAY_HDR_ENABLED_BOOLEAN as SDL_PROP_DISPLAY_HDR_ENABLED_BOOLEAN;
    pub use crate::sdl3_video::PROP_DISPLAY_KMSDRM_PANEL_ORIENTATION_NUMBER as SDL_PROP_DISPLAY_KMSDRM_PANEL_ORIENTATION_NUMBER;
    pub use crate::sdl3_video::PROP_DISPLAY_WAYLAND_WL_OUTPUT_POINTER as SDL_PROP_DISPLAY_WAYLAND_WL_OUTPUT_POINTER;
    pub use crate::sdl3_video::PROP_DISPLAY_WINDOWS_HMONITOR_POINTER as SDL_PROP_DISPLAY_WINDOWS_HMONITOR_POINTER;
    pub use crate::sdl3_video::PROP_GLOBAL_VIDEO_WAYLAND_WL_DISPLAY_POINTER as SDL_PROP_GLOBAL_VIDEO_WAYLAND_WL_DISPLAY_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_ANDROID_SURFACE_POINTER as SDL_PROP_WINDOW_ANDROID_SURFACE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_ANDROID_WINDOW_POINTER as SDL_PROP_WINDOW_ANDROID_WINDOW_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_COCOA_METAL_VIEW_TAG_NUMBER as SDL_PROP_WINDOW_COCOA_METAL_VIEW_TAG_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_COCOA_WINDOW_POINTER as SDL_PROP_WINDOW_COCOA_WINDOW_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_ALWAYS_ON_TOP_BOOLEAN as SDL_PROP_WINDOW_CREATE_ALWAYS_ON_TOP_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN as SDL_PROP_WINDOW_CREATE_BORDERLESS_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_COCOA_VIEW_POINTER as SDL_PROP_WINDOW_CREATE_COCOA_VIEW_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_COCOA_WINDOW_POINTER as SDL_PROP_WINDOW_CREATE_COCOA_WINDOW_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_CONSTRAIN_POPUP_BOOLEAN as SDL_PROP_WINDOW_CREATE_CONSTRAIN_POPUP_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_EMSCRIPTEN_CANVAS_ID_STRING as SDL_PROP_WINDOW_CREATE_EMSCRIPTEN_CANVAS_ID_STRING;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING as SDL_PROP_WINDOW_CREATE_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_EXTERNAL_GRAPHICS_CONTEXT_BOOLEAN as SDL_PROP_WINDOW_CREATE_EXTERNAL_GRAPHICS_CONTEXT_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_FLAGS_NUMBER as SDL_PROP_WINDOW_CREATE_FLAGS_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_FOCUSABLE_BOOLEAN as SDL_PROP_WINDOW_CREATE_FOCUSABLE_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_FULLSCREEN_BOOLEAN as SDL_PROP_WINDOW_CREATE_FULLSCREEN_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_HEIGHT_NUMBER as SDL_PROP_WINDOW_CREATE_HEIGHT_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_HIDDEN_BOOLEAN as SDL_PROP_WINDOW_CREATE_HIDDEN_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_HIGH_PIXEL_DENSITY_BOOLEAN as SDL_PROP_WINDOW_CREATE_HIGH_PIXEL_DENSITY_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_MAXIMIZED_BOOLEAN as SDL_PROP_WINDOW_CREATE_MAXIMIZED_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_MENU_BOOLEAN as SDL_PROP_WINDOW_CREATE_MENU_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_METAL_BOOLEAN as SDL_PROP_WINDOW_CREATE_METAL_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_MINIMIZED_BOOLEAN as SDL_PROP_WINDOW_CREATE_MINIMIZED_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_MODAL_BOOLEAN as SDL_PROP_WINDOW_CREATE_MODAL_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_MOUSE_GRABBED_BOOLEAN as SDL_PROP_WINDOW_CREATE_MOUSE_GRABBED_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_OPENGL_BOOLEAN as SDL_PROP_WINDOW_CREATE_OPENGL_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_PARENT_POINTER as SDL_PROP_WINDOW_CREATE_PARENT_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_RESIZABLE_BOOLEAN as SDL_PROP_WINDOW_CREATE_RESIZABLE_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_TITLE_STRING as SDL_PROP_WINDOW_CREATE_TITLE_STRING;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_TOOLTIP_BOOLEAN as SDL_PROP_WINDOW_CREATE_TOOLTIP_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_TRANSPARENT_BOOLEAN as SDL_PROP_WINDOW_CREATE_TRANSPARENT_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_UTILITY_BOOLEAN as SDL_PROP_WINDOW_CREATE_UTILITY_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_VULKAN_BOOLEAN as SDL_PROP_WINDOW_CREATE_VULKAN_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_WAYLAND_CREATE_EGL_WINDOW_BOOLEAN as SDL_PROP_WINDOW_CREATE_WAYLAND_CREATE_EGL_WINDOW_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_WAYLAND_SURFACE_ROLE_CUSTOM_BOOLEAN as SDL_PROP_WINDOW_CREATE_WAYLAND_SURFACE_ROLE_CUSTOM_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_WAYLAND_WL_SURFACE_POINTER as SDL_PROP_WINDOW_CREATE_WAYLAND_WL_SURFACE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_WIDTH_NUMBER as SDL_PROP_WINDOW_CREATE_WIDTH_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_WIN32_HWND_POINTER as SDL_PROP_WINDOW_CREATE_WIN32_HWND_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_WIN32_PIXEL_FORMAT_HWND_POINTER as SDL_PROP_WINDOW_CREATE_WIN32_PIXEL_FORMAT_HWND_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_WINDOWSCENE_POINTER as SDL_PROP_WINDOW_CREATE_WINDOWSCENE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_X11_WINDOW_NUMBER as SDL_PROP_WINDOW_CREATE_X11_WINDOW_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_X_NUMBER as SDL_PROP_WINDOW_CREATE_X_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_CREATE_Y_NUMBER as SDL_PROP_WINDOW_CREATE_Y_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_EMSCRIPTEN_CANVAS_ID_STRING as SDL_PROP_WINDOW_EMSCRIPTEN_CANVAS_ID_STRING;
    pub use crate::sdl3_video::PROP_WINDOW_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING as SDL_PROP_WINDOW_EMSCRIPTEN_KEYBOARD_ELEMENT_STRING;
    pub use crate::sdl3_video::PROP_WINDOW_HDR_ENABLED_BOOLEAN as SDL_PROP_WINDOW_HDR_ENABLED_BOOLEAN;
    pub use crate::sdl3_video::PROP_WINDOW_HDR_HEADROOM_FLOAT as SDL_PROP_WINDOW_HDR_HEADROOM_FLOAT;
    pub use crate::sdl3_video::PROP_WINDOW_KMSDRM_DEVICE_INDEX_NUMBER as SDL_PROP_WINDOW_KMSDRM_DEVICE_INDEX_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_KMSDRM_DRM_FD_NUMBER as SDL_PROP_WINDOW_KMSDRM_DRM_FD_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_KMSDRM_GBM_DEVICE_POINTER as SDL_PROP_WINDOW_KMSDRM_GBM_DEVICE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_OPENVR_OVERLAY_ID_NUMBER as SDL_PROP_WINDOW_OPENVR_OVERLAY_ID_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_SDR_WHITE_LEVEL_FLOAT as SDL_PROP_WINDOW_SDR_WHITE_LEVEL_FLOAT;
    pub use crate::sdl3_video::PROP_WINDOW_SHAPE_POINTER as SDL_PROP_WINDOW_SHAPE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_UIKIT_METAL_VIEW_TAG_NUMBER as SDL_PROP_WINDOW_UIKIT_METAL_VIEW_TAG_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_UIKIT_OPENGL_FRAMEBUFFER_NUMBER as SDL_PROP_WINDOW_UIKIT_OPENGL_FRAMEBUFFER_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_UIKIT_OPENGL_RENDERBUFFER_NUMBER as SDL_PROP_WINDOW_UIKIT_OPENGL_RENDERBUFFER_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_UIKIT_OPENGL_RESOLVE_FRAMEBUFFER_NUMBER as SDL_PROP_WINDOW_UIKIT_OPENGL_RESOLVE_FRAMEBUFFER_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_UIKIT_WINDOW_POINTER as SDL_PROP_WINDOW_UIKIT_WINDOW_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_VIVANTE_DISPLAY_POINTER as SDL_PROP_WINDOW_VIVANTE_DISPLAY_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_VIVANTE_SURFACE_POINTER as SDL_PROP_WINDOW_VIVANTE_SURFACE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_VIVANTE_WINDOW_POINTER as SDL_PROP_WINDOW_VIVANTE_WINDOW_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_DISPLAY_POINTER as SDL_PROP_WINDOW_WAYLAND_DISPLAY_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_EGL_WINDOW_POINTER as SDL_PROP_WINDOW_WAYLAND_EGL_WINDOW_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_SURFACE_POINTER as SDL_PROP_WINDOW_WAYLAND_SURFACE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_VIEWPORT_POINTER as SDL_PROP_WINDOW_WAYLAND_VIEWPORT_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_XDG_POPUP_POINTER as SDL_PROP_WINDOW_WAYLAND_XDG_POPUP_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_XDG_POSITIONER_POINTER as SDL_PROP_WINDOW_WAYLAND_XDG_POSITIONER_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_XDG_SURFACE_POINTER as SDL_PROP_WINDOW_WAYLAND_XDG_SURFACE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_EXPORT_HANDLE_STRING as SDL_PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_EXPORT_HANDLE_STRING;
    pub use crate::sdl3_video::PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_POINTER as SDL_PROP_WINDOW_WAYLAND_XDG_TOPLEVEL_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WIN32_HDC_POINTER as SDL_PROP_WINDOW_WIN32_HDC_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WIN32_HWND_POINTER as SDL_PROP_WINDOW_WIN32_HWND_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_WIN32_INSTANCE_POINTER as SDL_PROP_WINDOW_WIN32_INSTANCE_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_X11_DISPLAY_POINTER as SDL_PROP_WINDOW_X11_DISPLAY_POINTER;
    pub use crate::sdl3_video::PROP_WINDOW_X11_SCREEN_NUMBER as SDL_PROP_WINDOW_X11_SCREEN_NUMBER;
    pub use crate::sdl3_video::PROP_WINDOW_X11_WINDOW_NUMBER as SDL_PROP_WINDOW_X11_WINDOW_NUMBER;
    pub use crate::sdl3_video::WINDOWPOS_CENTERED as SDL_WINDOWPOS_CENTERED;
    pub use crate::sdl3_video::WINDOWPOS_CENTERED_DISPLAY as SDL_WINDOWPOS_CENTERED_DISPLAY;
    pub use crate::sdl3_video::WINDOWPOS_CENTERED_MASK as SDL_WINDOWPOS_CENTERED_MASK;
    pub use crate::sdl3_video::WINDOWPOS_ISCENTERED as SDL_WINDOWPOS_ISCENTERED;
    pub use crate::sdl3_video::WINDOWPOS_ISUNDEFINED as SDL_WINDOWPOS_ISUNDEFINED;
    pub use crate::sdl3_video::WINDOWPOS_UNDEFINED as SDL_WINDOWPOS_UNDEFINED;
    pub use crate::sdl3_video::WINDOWPOS_UNDEFINED_DISPLAY as SDL_WINDOWPOS_UNDEFINED_DISPLAY;
    pub use crate::sdl3_video::WINDOWPOS_UNDEFINED_MASK as SDL_WINDOWPOS_UNDEFINED_MASK;
    pub use crate::sdl3_video::WINDOW_ALWAYS_ON_TOP as SDL_WINDOW_ALWAYS_ON_TOP;
    pub use crate::sdl3_video::WINDOW_BORDERLESS as SDL_WINDOW_BORDERLESS;
    pub use crate::sdl3_video::WINDOW_EXTERNAL as SDL_WINDOW_EXTERNAL;
    pub use crate::sdl3_video::WINDOW_FULLSCREEN as SDL_WINDOW_FULLSCREEN;
    pub use crate::sdl3_video::WINDOW_HIDDEN as SDL_WINDOW_HIDDEN;
    pub use crate::sdl3_video::WINDOW_HIGH_PIXEL_DENSITY as SDL_WINDOW_HIGH_PIXEL_DENSITY;
    pub use crate::sdl3_video::WINDOW_INPUT_FOCUS as SDL_WINDOW_INPUT_FOCUS;
    pub use crate::sdl3_video::WINDOW_KEYBOARD_GRABBED as SDL_WINDOW_KEYBOARD_GRABBED;
    pub use crate::sdl3_video::WINDOW_MAXIMIZED as SDL_WINDOW_MAXIMIZED;
    pub use crate::sdl3_video::WINDOW_METAL as SDL_WINDOW_METAL;
    pub use crate::sdl3_video::WINDOW_MINIMIZED as SDL_WINDOW_MINIMIZED;
    pub use crate::sdl3_video::WINDOW_MODAL as SDL_WINDOW_MODAL;
    pub use crate::sdl3_video::WINDOW_MOUSE_CAPTURE as SDL_WINDOW_MOUSE_CAPTURE;
    pub use crate::sdl3_video::WINDOW_MOUSE_FOCUS as SDL_WINDOW_MOUSE_FOCUS;
    pub use crate::sdl3_video::WINDOW_MOUSE_GRABBED as SDL_WINDOW_MOUSE_GRABBED;
    pub use crate::sdl3_video::WINDOW_MOUSE_RELATIVE_MODE as SDL_WINDOW_MOUSE_RELATIVE_MODE;
    pub use crate::sdl3_video::WINDOW_NOT_FOCUSABLE as SDL_WINDOW_NOT_FOCUSABLE;
    pub use crate::sdl3_video::WINDOW_OCCLUDED as SDL_WINDOW_OCCLUDED;
    pub use crate::sdl3_video::WINDOW_OPENGL as SDL_WINDOW_OPENGL;
    pub use crate::sdl3_video::WINDOW_POPUP_MENU as SDL_WINDOW_POPUP_MENU;
    pub use crate::sdl3_video::WINDOW_RESIZABLE as SDL_WINDOW_RESIZABLE;
    pub use crate::sdl3_video::WINDOW_SURFACE_VSYNC_ADAPTIVE as SDL_WINDOW_SURFACE_VSYNC_ADAPTIVE;
    pub use crate::sdl3_video::WINDOW_SURFACE_VSYNC_DISABLED as SDL_WINDOW_SURFACE_VSYNC_DISABLED;
    pub use crate::sdl3_video::WINDOW_TOOLTIP as SDL_WINDOW_TOOLTIP;
    pub use crate::sdl3_video::WINDOW_TRANSPARENT as SDL_WINDOW_TRANSPARENT;
    pub use crate::sdl3_video::WINDOW_UTILITY as SDL_WINDOW_UTILITY;
    pub use crate::sdl3_video::WINDOW_VULKAN as SDL_WINDOW_VULKAN;
    pub const SDL_SYSTEM_THEME_UNKNOWN: crate::sdl3_video::SystemTheme =
        crate::sdl3_video::SystemTheme::UNKNOWN;
    pub const SDL_SYSTEM_THEME_LIGHT: crate::sdl3_video::SystemTheme =
        crate::sdl3_video::SystemTheme::LIGHT;
    pub const SDL_SYSTEM_THEME_DARK: crate::sdl3_video::SystemTheme =
        crate::sdl3_video::SystemTheme::DARK;
    pub const SDL_HITTEST_NORMAL: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::NORMAL;
    pub const SDL_HITTEST_DRAGGABLE: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::DRAGGABLE;
    pub const SDL_HITTEST_RESIZE_TOPLEFT: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_TOPLEFT;
    pub const SDL_HITTEST_RESIZE_TOP: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_TOP;
    pub const SDL_HITTEST_RESIZE_TOPRIGHT: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_TOPRIGHT;
    pub const SDL_HITTEST_RESIZE_RIGHT: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_RIGHT;
    pub const SDL_HITTEST_RESIZE_BOTTOMRIGHT: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_BOTTOMRIGHT;
    pub const SDL_HITTEST_RESIZE_BOTTOM: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_BOTTOM;
    pub const SDL_HITTEST_RESIZE_BOTTOMLEFT: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_BOTTOMLEFT;
    pub const SDL_HITTEST_RESIZE_LEFT: crate::sdl3_video::HitTestResult =
        crate::sdl3_video::HitTestResult::RESIZE_LEFT;
    pub const SDL_FLASH_CANCEL: crate::sdl3_video::FlashOperation =
        crate::sdl3_video::FlashOperation::CANCEL;
    pub const SDL_FLASH_BRIEFLY: crate::sdl3_video::FlashOperation =
        crate::sdl3_video::FlashOperation::BRIEFLY;
    pub const SDL_FLASH_UNTIL_FOCUSED: crate::sdl3_video::FlashOperation =
        crate::sdl3_video::FlashOperation::UNTIL_FOCUSED;
    pub const SDL_PROGRESS_STATE_INVALID: crate::sdl3_video::ProgressState =
        crate::sdl3_video::ProgressState::INVALID;
    pub const SDL_PROGRESS_STATE_NONE: crate::sdl3_video::ProgressState =
        crate::sdl3_video::ProgressState::NONE;
    pub const SDL_PROGRESS_STATE_INDETERMINATE: crate::sdl3_video::ProgressState =
        crate::sdl3_video::ProgressState::INDETERMINATE;
    pub const SDL_PROGRESS_STATE_NORMAL: crate::sdl3_video::ProgressState =
        crate::sdl3_video::ProgressState::NORMAL;
    pub const SDL_PROGRESS_STATE_PAUSED: crate::sdl3_video::ProgressState =
        crate::sdl3_video::ProgressState::PAUSED;
    pub const SDL_PROGRESS_STATE_ERROR: crate::sdl3_video::ProgressState =
        crate::sdl3_video::ProgressState::ERROR;
    pub const SDL_ORIENTATION_UNKNOWN: crate::sdl3_video::DisplayOrientation =
        crate::sdl3_video::DisplayOrientation::UNKNOWN;
    pub const SDL_ORIENTATION_LANDSCAPE: crate::sdl3_video::DisplayOrientation =
        crate::sdl3_video::DisplayOrientation::LANDSCAPE;
    pub const SDL_ORIENTATION_LANDSCAPE_FLIPPED: crate::sdl3_video::DisplayOrientation =
        crate::sdl3_video::DisplayOrientation::LANDSCAPE_FLIPPED;
    pub const SDL_ORIENTATION_PORTRAIT: crate::sdl3_video::DisplayOrientation =
        crate::sdl3_video::DisplayOrientation::PORTRAIT;
    pub const SDL_ORIENTATION_PORTRAIT_FLIPPED: crate::sdl3_video::DisplayOrientation =
        crate::sdl3_video::DisplayOrientation::PORTRAIT_FLIPPED;
}

pub mod keyboard {
    pub use crate::sdl3_keyboard::Capitalization as SDL_Capitalization;
    pub use crate::sdl3_keyboard::ClearComposition as SDL_ClearComposition;
    pub use crate::sdl3_keyboard::GetKeyFromName as SDL_GetKeyFromName;
    pub use crate::sdl3_keyboard::GetKeyFromScancode as SDL_GetKeyFromScancode;
    pub use crate::sdl3_keyboard::GetKeyName as SDL_GetKeyName;
    pub use crate::sdl3_keyboard::GetKeyboardFocus as SDL_GetKeyboardFocus;
    pub use crate::sdl3_keyboard::GetKeyboardNameForID as SDL_GetKeyboardNameForID;
    pub use crate::sdl3_keyboard::GetKeyboardState as SDL_GetKeyboardState;
    pub use crate::sdl3_keyboard::GetKeyboards as SDL_GetKeyboards;
    pub use crate::sdl3_keyboard::GetModState as SDL_GetModState;
    pub use crate::sdl3_keyboard::GetScancodeFromKey as SDL_GetScancodeFromKey;
    pub use crate::sdl3_keyboard::GetScancodeFromName as SDL_GetScancodeFromName;
    pub use crate::sdl3_keyboard::GetScancodeName as SDL_GetScancodeName;
    pub use crate::sdl3_keyboard::GetTextInputArea as SDL_GetTextInputArea;
    pub use crate::sdl3_keyboard::HasKeyboard as SDL_HasKeyboard;
    pub use crate::sdl3_keyboard::HasScreenKeyboardSupport as SDL_HasScreenKeyboardSupport;
    pub use crate::sdl3_keyboard::KeyboardID as SDL_KeyboardID;
    pub use crate::sdl3_keyboard::ResetKeyboard as SDL_ResetKeyboard;
    pub use crate::sdl3_keyboard::ScreenKeyboardShown as SDL_ScreenKeyboardShown;
    pub use crate::sdl3_keyboard::SetModState as SDL_SetModState;
    pub use crate::sdl3_keyboard::SetScancodeName as SDL_SetScancodeName;
    pub use crate::sdl3_keyboard::SetTextInputArea as SDL_SetTextInputArea;
    pub use crate::sdl3_keyboard::StartTextInput as SDL_StartTextInput;
    pub use crate::sdl3_keyboard::StartTextInputWithProperties as SDL_StartTextInputWithProperties;
    pub use crate::sdl3_keyboard::StopTextInput as SDL_StopTextInput;
    pub use crate::sdl3_keyboard::TextInputActive as SDL_TextInputActive;
    pub use crate::sdl3_keyboard::TextInputType as SDL_TextInputType;
    pub use crate::sdl3_keyboard::PROP_TEXTINPUT_ANDROID_INPUTTYPE_NUMBER as SDL_PROP_TEXTINPUT_ANDROID_INPUTTYPE_NUMBER;
    pub use crate::sdl3_keyboard::PROP_TEXTINPUT_AUTOCORRECT_BOOLEAN as SDL_PROP_TEXTINPUT_AUTOCORRECT_BOOLEAN;
    pub use crate::sdl3_keyboard::PROP_TEXTINPUT_CAPITALIZATION_NUMBER as SDL_PROP_TEXTINPUT_CAPITALIZATION_NUMBER;
    pub use crate::sdl3_keyboard::PROP_TEXTINPUT_MULTILINE_BOOLEAN as SDL_PROP_TEXTINPUT_MULTILINE_BOOLEAN;
    pub use crate::sdl3_keyboard::PROP_TEXTINPUT_TYPE_NUMBER as SDL_PROP_TEXTINPUT_TYPE_NUMBER;
    pub use crate::sdl3_keyboard::*;
    pub const SDL_TEXTINPUT_TYPE_TEXT: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::TEXT;
    pub const SDL_TEXTINPUT_TYPE_TEXT_NAME: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::TEXT_NAME;
    pub const SDL_TEXTINPUT_TYPE_TEXT_EMAIL: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::TEXT_EMAIL;
    pub const SDL_TEXTINPUT_TYPE_TEXT_USERNAME: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::TEXT_USERNAME;
    pub const SDL_TEXTINPUT_TYPE_TEXT_PASSWORD_HIDDEN: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::TEXT_PASSWORD_HIDDEN;
    pub const SDL_TEXTINPUT_TYPE_TEXT_PASSWORD_VISIBLE: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::TEXT_PASSWORD_VISIBLE;
    pub const SDL_TEXTINPUT_TYPE_NUMBER: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::NUMBER;
    pub const SDL_TEXTINPUT_TYPE_NUMBER_PASSWORD_HIDDEN: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::NUMBER_PASSWORD_HIDDEN;
    pub const SDL_TEXTINPUT_TYPE_NUMBER_PASSWORD_VISIBLE: crate::sdl3_keyboard::TextInputType =
        crate::sdl3_keyboard::TextInputType::NUMBER_PASSWORD_VISIBLE;
    pub const SDL_CAPITALIZATION_NONE: crate::sdl3_keyboard::Capitalization =
        crate::sdl3_keyboard::Capitalization::NONE;
    pub const SDL_CAPITALIZATION_SENTENCES: crate::sdl3_keyboard::Capitalization =
        crate::sdl3_keyboard::Capitalization::SENTENCES;
    pub const SDL_CAPITALIZATION_WORDS: crate::sdl3_keyboard::Capitalization =
        crate::sdl3_keyboard::Capitalization::WORDS;
    pub const SDL_CAPITALIZATION_LETTERS: crate::sdl3_keyboard::Capitalization =
        crate::sdl3_keyboard::Capitalization::LETTERS;
}

pub mod mouse {
    pub use crate::sdl3_mouse::CaptureMouse as SDL_CaptureMouse;
    pub use crate::sdl3_mouse::CreateAnimatedCursor as SDL_CreateAnimatedCursor;
    pub use crate::sdl3_mouse::CreateColorCursor as SDL_CreateColorCursor;
    pub use crate::sdl3_mouse::CreateCursor as SDL_CreateCursor;
    pub use crate::sdl3_mouse::CreateSystemCursor as SDL_CreateSystemCursor;
    pub use crate::sdl3_mouse::Cursor as SDL_Cursor;
    pub use crate::sdl3_mouse::CursorFrameInfo as SDL_CursorFrameInfo;
    pub use crate::sdl3_mouse::CursorVisible as SDL_CursorVisible;
    pub use crate::sdl3_mouse::DestroyCursor as SDL_DestroyCursor;
    pub use crate::sdl3_mouse::GetCursor as SDL_GetCursor;
    pub use crate::sdl3_mouse::GetDefaultCursor as SDL_GetDefaultCursor;
    pub use crate::sdl3_mouse::GetGlobalMouseState as SDL_GetGlobalMouseState;
    pub use crate::sdl3_mouse::GetMice as SDL_GetMice;
    pub use crate::sdl3_mouse::GetMouseFocus as SDL_GetMouseFocus;
    pub use crate::sdl3_mouse::GetMouseNameForID as SDL_GetMouseNameForID;
    pub use crate::sdl3_mouse::GetMouseState as SDL_GetMouseState;
    pub use crate::sdl3_mouse::GetRelativeMouseState as SDL_GetRelativeMouseState;
    pub use crate::sdl3_mouse::GetWindowRelativeMouseMode as SDL_GetWindowRelativeMouseMode;
    pub use crate::sdl3_mouse::HasMouse as SDL_HasMouse;
    pub use crate::sdl3_mouse::HideCursor as SDL_HideCursor;
    pub use crate::sdl3_mouse::MouseButtonFlag as SDL_MouseButtonFlag;
    pub use crate::sdl3_mouse::MouseButtonFlags as SDL_MouseButtonFlags;
    pub use crate::sdl3_mouse::MouseID as SDL_MouseID;
    pub use crate::sdl3_mouse::MouseMotionTransformCallback as SDL_MouseMotionTransformCallback;
    pub use crate::sdl3_mouse::MouseWheelDirection as SDL_MouseWheelDirection;
    pub use crate::sdl3_mouse::SetCursor as SDL_SetCursor;
    pub use crate::sdl3_mouse::SetRelativeMouseTransform as SDL_SetRelativeMouseTransform;
    pub use crate::sdl3_mouse::SetWindowRelativeMouseMode as SDL_SetWindowRelativeMouseMode;
    pub use crate::sdl3_mouse::ShowCursor as SDL_ShowCursor;
    pub use crate::sdl3_mouse::SystemCursor as SDL_SystemCursor;
    pub use crate::sdl3_mouse::WarpMouseGlobal as SDL_WarpMouseGlobal;
    pub use crate::sdl3_mouse::WarpMouseInWindow as SDL_WarpMouseInWindow;
    pub use crate::sdl3_mouse::BUTTON_LEFT as SDL_BUTTON_LEFT;
    pub use crate::sdl3_mouse::BUTTON_LMASK as SDL_BUTTON_LMASK;
    pub use crate::sdl3_mouse::BUTTON_MIDDLE as SDL_BUTTON_MIDDLE;
    pub use crate::sdl3_mouse::BUTTON_MMASK as SDL_BUTTON_MMASK;
    pub use crate::sdl3_mouse::BUTTON_RIGHT as SDL_BUTTON_RIGHT;
    pub use crate::sdl3_mouse::BUTTON_RMASK as SDL_BUTTON_RMASK;
    pub use crate::sdl3_mouse::BUTTON_X1 as SDL_BUTTON_X1;
    pub use crate::sdl3_mouse::BUTTON_X1MASK as SDL_BUTTON_X1MASK;
    pub use crate::sdl3_mouse::BUTTON_X2 as SDL_BUTTON_X2;
    pub use crate::sdl3_mouse::BUTTON_X2MASK as SDL_BUTTON_X2MASK;
    pub use crate::sdl3_mouse::*;
    pub const SDL_SYSTEM_CURSOR_DEFAULT: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::DEFAULT;
    pub const SDL_SYSTEM_CURSOR_TEXT: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::TEXT;
    pub const SDL_SYSTEM_CURSOR_WAIT: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::WAIT;
    pub const SDL_SYSTEM_CURSOR_CROSSHAIR: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::CROSSHAIR;
    pub const SDL_SYSTEM_CURSOR_PROGRESS: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::PROGRESS;
    pub const SDL_SYSTEM_CURSOR_NWSE_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::NWSE_RESIZE;
    pub const SDL_SYSTEM_CURSOR_NESW_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::NESW_RESIZE;
    pub const SDL_SYSTEM_CURSOR_EW_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::EW_RESIZE;
    pub const SDL_SYSTEM_CURSOR_NS_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::NS_RESIZE;
    pub const SDL_SYSTEM_CURSOR_MOVE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::MOVE;
    pub const SDL_SYSTEM_CURSOR_NOT_ALLOWED: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::NOT_ALLOWED;
    pub const SDL_SYSTEM_CURSOR_POINTER: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::POINTER;
    pub const SDL_SYSTEM_CURSOR_NW_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::NW_RESIZE;
    pub const SDL_SYSTEM_CURSOR_N_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::N_RESIZE;
    pub const SDL_SYSTEM_CURSOR_NE_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::NE_RESIZE;
    pub const SDL_SYSTEM_CURSOR_E_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::E_RESIZE;
    pub const SDL_SYSTEM_CURSOR_SE_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::SE_RESIZE;
    pub const SDL_SYSTEM_CURSOR_S_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::S_RESIZE;
    pub const SDL_SYSTEM_CURSOR_SW_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::SW_RESIZE;
    pub const SDL_SYSTEM_CURSOR_W_RESIZE: crate::sdl3_mouse::SystemCursor =
        crate::sdl3_mouse::SystemCursor::W_RESIZE;
    pub const SDL_MOUSEWHEEL_NORMAL: crate::sdl3_mouse::MouseWheelDirection =
        crate::sdl3_mouse::MouseWheelDirection::NORMAL;
    pub const SDL_MOUSEWHEEL_FLIPPED: crate::sdl3_mouse::MouseWheelDirection =
        crate::sdl3_mouse::MouseWheelDirection::FLIPPED;
}

pub mod init {
    pub use crate::sdl3_init::AppEvent_func as SDL_AppEvent_func;
    pub use crate::sdl3_init::AppInit_func as SDL_AppInit_func;
    pub use crate::sdl3_init::AppIterate_func as SDL_AppIterate_func;
    pub use crate::sdl3_init::AppQuit_func as SDL_AppQuit_func;
    pub use crate::sdl3_init::AppResult as SDL_AppResult;
    pub use crate::sdl3_init::GetAppMetadataProperty as SDL_GetAppMetadataProperty;
    pub use crate::sdl3_init::Init as SDL_Init;
    pub use crate::sdl3_init::InitFlag as SDL_InitFlag;
    pub use crate::sdl3_init::InitFlags as SDL_InitFlags;
    pub use crate::sdl3_init::InitSubSystem as SDL_InitSubSystem;
    pub use crate::sdl3_init::IsMainThread as SDL_IsMainThread;
    pub use crate::sdl3_init::MainThreadCallback as SDL_MainThreadCallback;
    pub use crate::sdl3_init::Quit as SDL_Quit;
    pub use crate::sdl3_init::QuitSubSystem as SDL_QuitSubSystem;
    pub use crate::sdl3_init::RunOnMainThread as SDL_RunOnMainThread;
    pub use crate::sdl3_init::SetAppMetadata as SDL_SetAppMetadata;
    pub use crate::sdl3_init::SetAppMetadataProperty as SDL_SetAppMetadataProperty;
    pub use crate::sdl3_init::WasInit as SDL_WasInit;
    pub use crate::sdl3_init::INIT_AUDIO as SDL_INIT_AUDIO;
    pub use crate::sdl3_init::INIT_CAMERA as SDL_INIT_CAMERA;
    pub use crate::sdl3_init::INIT_EVENTS as SDL_INIT_EVENTS;
    pub use crate::sdl3_init::INIT_GAMEPAD as SDL_INIT_GAMEPAD;
    pub use crate::sdl3_init::INIT_HAPTIC as SDL_INIT_HAPTIC;
    pub use crate::sdl3_init::INIT_JOYSTICK as SDL_INIT_JOYSTICK;
    pub use crate::sdl3_init::INIT_SENSOR as SDL_INIT_SENSOR;
    pub use crate::sdl3_init::INIT_VIDEO as SDL_INIT_VIDEO;
    pub use crate::sdl3_init::PROP_APP_METADATA_COPYRIGHT_STRING as SDL_PROP_APP_METADATA_COPYRIGHT_STRING;
    pub use crate::sdl3_init::PROP_APP_METADATA_CREATOR_STRING as SDL_PROP_APP_METADATA_CREATOR_STRING;
    pub use crate::sdl3_init::PROP_APP_METADATA_IDENTIFIER_STRING as SDL_PROP_APP_METADATA_IDENTIFIER_STRING;
    pub use crate::sdl3_init::PROP_APP_METADATA_NAME_STRING as SDL_PROP_APP_METADATA_NAME_STRING;
    pub use crate::sdl3_init::PROP_APP_METADATA_TYPE_STRING as SDL_PROP_APP_METADATA_TYPE_STRING;
    pub use crate::sdl3_init::PROP_APP_METADATA_URL_STRING as SDL_PROP_APP_METADATA_URL_STRING;
    pub use crate::sdl3_init::PROP_APP_METADATA_VERSION_STRING as SDL_PROP_APP_METADATA_VERSION_STRING;
    pub use crate::sdl3_init::*;
}

pub mod error {
    pub use crate::sdl3_error::ClearError as SDL_ClearError;
    pub use crate::sdl3_error::GetError as SDL_GetError;
    pub use crate::sdl3_error::InvalidParamError as SDL_InvalidParamError;
    pub use crate::sdl3_error::OutOfMemory as SDL_OutOfMemory;
    pub use crate::sdl3_error::SetError as SDL_SetError;
    pub use crate::sdl3_error::SetErrorV as SDL_SetErrorV;
    pub use crate::sdl3_error::Unsupported as SDL_Unsupported;
    pub use crate::sdl3_error::*;
}

pub mod rect {
    pub use crate::sdl3_rect::FPoint as SDL_FPoint;
    pub use crate::sdl3_rect::FRect as SDL_FRect;
    pub use crate::sdl3_rect::GetRectAndLineIntersection as SDL_GetRectAndLineIntersection;
    pub use crate::sdl3_rect::GetRectAndLineIntersectionFloat as SDL_GetRectAndLineIntersectionFloat;
    pub use crate::sdl3_rect::GetRectEnclosingPoints as SDL_GetRectEnclosingPoints;
    pub use crate::sdl3_rect::GetRectEnclosingPointsFloat as SDL_GetRectEnclosingPointsFloat;
    pub use crate::sdl3_rect::GetRectIntersection as SDL_GetRectIntersection;
    pub use crate::sdl3_rect::GetRectIntersectionFloat as SDL_GetRectIntersectionFloat;
    pub use crate::sdl3_rect::GetRectUnion as SDL_GetRectUnion;
    pub use crate::sdl3_rect::GetRectUnionFloat as SDL_GetRectUnionFloat;
    pub use crate::sdl3_rect::HasRectIntersection as SDL_HasRectIntersection;
    pub use crate::sdl3_rect::HasRectIntersectionFloat as SDL_HasRectIntersectionFloat;
    pub use crate::sdl3_rect::Point as SDL_Point;
    pub use crate::sdl3_rect::PointInRect as SDL_PointInRect;
    pub use crate::sdl3_rect::PointInRectFloat as SDL_PointInRectFloat;
    pub use crate::sdl3_rect::Rect as SDL_Rect;
    pub use crate::sdl3_rect::RectEmpty as SDL_RectEmpty;
    pub use crate::sdl3_rect::RectEqual as SDL_RectEqual;
    pub use crate::sdl3_rect::RectToFRect as SDL_RectToFRect;
    pub use crate::sdl3_rect::RectsEqualEpsilon as SDL_RectsEqualEpsilon;
    pub use crate::sdl3_rect::RectsEqualFloat as SDL_RectsEqualFloat;
    pub use crate::sdl3_rect::*;
}

pub mod clipboard {
    pub use crate::sdl3_clipboard::ClearClipboardData as SDL_ClearClipboardData;
    pub use crate::sdl3_clipboard::ClipboardCleanupCallback as SDL_ClipboardCleanupCallback;
    pub use crate::sdl3_clipboard::ClipboardDataCallback as SDL_ClipboardDataCallback;
    pub use crate::sdl3_clipboard::GetClipboardData as SDL_GetClipboardData;
    pub use crate::sdl3_clipboard::GetClipboardMimeTypes as SDL_GetClipboardMimeTypes;
    pub use crate::sdl3_clipboard::GetClipboardText as SDL_GetClipboardText;
    pub use crate::sdl3_clipboard::GetPrimarySelectionText as SDL_GetPrimarySelectionText;
    pub use crate::sdl3_clipboard::HasClipboardData as SDL_HasClipboardData;
    pub use crate::sdl3_clipboard::HasClipboardText as SDL_HasClipboardText;
    pub use crate::sdl3_clipboard::HasPrimarySelectionText as SDL_HasPrimarySelectionText;
    pub use crate::sdl3_clipboard::SetClipboardData as SDL_SetClipboardData;
    pub use crate::sdl3_clipboard::SetClipboardText as SDL_SetClipboardText;
    pub use crate::sdl3_clipboard::SetPrimarySelectionText as SDL_SetPrimarySelectionText;
    pub use crate::sdl3_clipboard::*;
}

pub mod stdinc {
    pub use crate::sdl3_stdinc::abs as SDL_abs;
    pub use crate::sdl3_stdinc::acos as SDL_acos;
    pub use crate::sdl3_stdinc::acosf as SDL_acosf;
    pub use crate::sdl3_stdinc::aligned_alloc as SDL_aligned_alloc;
    pub use crate::sdl3_stdinc::aligned_free as SDL_aligned_free;
    pub use crate::sdl3_stdinc::asin as SDL_asin;
    pub use crate::sdl3_stdinc::asinf as SDL_asinf;
    pub use crate::sdl3_stdinc::asprintf as SDL_asprintf;
    pub use crate::sdl3_stdinc::atan as SDL_atan;
    pub use crate::sdl3_stdinc::atan2 as SDL_atan2;
    pub use crate::sdl3_stdinc::atan2f as SDL_atan2f;
    pub use crate::sdl3_stdinc::atanf as SDL_atanf;
    pub use crate::sdl3_stdinc::atof as SDL_atof;
    pub use crate::sdl3_stdinc::atoi as SDL_atoi;
    pub use crate::sdl3_stdinc::bsearch as SDL_bsearch;
    pub use crate::sdl3_stdinc::bsearch_r as SDL_bsearch_r;
    pub use crate::sdl3_stdinc::calloc as SDL_calloc;
    pub use crate::sdl3_stdinc::calloc_func as SDL_calloc_func;
    pub use crate::sdl3_stdinc::ceil as SDL_ceil;
    pub use crate::sdl3_stdinc::ceilf as SDL_ceilf;
    pub use crate::sdl3_stdinc::clamp as SDL_clamp;
    pub use crate::sdl3_stdinc::copyp as SDL_copyp;
    pub use crate::sdl3_stdinc::copysign as SDL_copysign;
    pub use crate::sdl3_stdinc::copysignf as SDL_copysignf;
    pub use crate::sdl3_stdinc::cos as SDL_cos;
    pub use crate::sdl3_stdinc::cosf as SDL_cosf;
    pub use crate::sdl3_stdinc::crc16 as SDL_crc16;
    pub use crate::sdl3_stdinc::crc32 as SDL_crc32;
    pub use crate::sdl3_stdinc::exp as SDL_exp;
    pub use crate::sdl3_stdinc::expf as SDL_expf;
    pub use crate::sdl3_stdinc::fabs as SDL_fabs;
    pub use crate::sdl3_stdinc::fabsf as SDL_fabsf;
    pub use crate::sdl3_stdinc::floor as SDL_floor;
    pub use crate::sdl3_stdinc::floorf as SDL_floorf;
    pub use crate::sdl3_stdinc::fmod as SDL_fmod;
    pub use crate::sdl3_stdinc::fmodf as SDL_fmodf;
    pub use crate::sdl3_stdinc::free as SDL_free;
    pub use crate::sdl3_stdinc::free_func as SDL_free_func;
    pub use crate::sdl3_stdinc::getenv as SDL_getenv;
    pub use crate::sdl3_stdinc::getenv_unsafe as SDL_getenv_unsafe;
    pub use crate::sdl3_stdinc::iconv as SDL_iconv;
    pub use crate::sdl3_stdinc::iconv_close as SDL_iconv_close;
    pub use crate::sdl3_stdinc::iconv_data_t as SDL_iconv_data_t;
    pub use crate::sdl3_stdinc::iconv_open as SDL_iconv_open;
    pub use crate::sdl3_stdinc::iconv_string as SDL_iconv_string;
    pub use crate::sdl3_stdinc::iconv_t as SDL_iconv_t;
    pub use crate::sdl3_stdinc::iconv_utf8_locale as SDL_iconv_utf8_locale;
    pub use crate::sdl3_stdinc::iconv_utf8_ucs2 as SDL_iconv_utf8_ucs2;
    pub use crate::sdl3_stdinc::iconv_utf8_ucs4 as SDL_iconv_utf8_ucs4;
    pub use crate::sdl3_stdinc::iconv_wchar_utf8 as SDL_iconv_wchar_utf8;
    pub use crate::sdl3_stdinc::isalnum as SDL_isalnum;
    pub use crate::sdl3_stdinc::isalpha as SDL_isalpha;
    pub use crate::sdl3_stdinc::isblank as SDL_isblank;
    pub use crate::sdl3_stdinc::iscntrl as SDL_iscntrl;
    pub use crate::sdl3_stdinc::isdigit as SDL_isdigit;
    pub use crate::sdl3_stdinc::isgraph as SDL_isgraph;
    pub use crate::sdl3_stdinc::isinf as SDL_isinf;
    pub use crate::sdl3_stdinc::isinff as SDL_isinff;
    pub use crate::sdl3_stdinc::islower as SDL_islower;
    pub use crate::sdl3_stdinc::isnan as SDL_isnan;
    pub use crate::sdl3_stdinc::isnanf as SDL_isnanf;
    pub use crate::sdl3_stdinc::isprint as SDL_isprint;
    pub use crate::sdl3_stdinc::ispunct as SDL_ispunct;
    pub use crate::sdl3_stdinc::isspace as SDL_isspace;
    pub use crate::sdl3_stdinc::isupper as SDL_isupper;
    pub use crate::sdl3_stdinc::isxdigit as SDL_isxdigit;
    pub use crate::sdl3_stdinc::itoa as SDL_itoa;
    pub use crate::sdl3_stdinc::lltoa as SDL_lltoa;
    pub use crate::sdl3_stdinc::log as SDL_log;
    pub use crate::sdl3_stdinc::log10 as SDL_log10;
    pub use crate::sdl3_stdinc::log10f as SDL_log10f;
    pub use crate::sdl3_stdinc::logf as SDL_logf;
    pub use crate::sdl3_stdinc::lround as SDL_lround;
    pub use crate::sdl3_stdinc::lroundf as SDL_lroundf;
    pub use crate::sdl3_stdinc::ltoa as SDL_ltoa;
    pub use crate::sdl3_stdinc::malloc as SDL_malloc;
    pub use crate::sdl3_stdinc::malloc_func as SDL_malloc_func;
    pub use crate::sdl3_stdinc::max as SDL_max;
    pub use crate::sdl3_stdinc::memcmp as SDL_memcmp;
    pub use crate::sdl3_stdinc::memcpy as SDL_memcpy;
    pub use crate::sdl3_stdinc::memmove as SDL_memmove;
    pub use crate::sdl3_stdinc::memset as SDL_memset;
    pub use crate::sdl3_stdinc::min as SDL_min;
    pub use crate::sdl3_stdinc::modf as SDL_modf;
    pub use crate::sdl3_stdinc::modff as SDL_modff;
    pub use crate::sdl3_stdinc::murmur3_32 as SDL_murmur3_32;
    pub use crate::sdl3_stdinc::pow as SDL_pow;
    pub use crate::sdl3_stdinc::powf as SDL_powf;
    pub use crate::sdl3_stdinc::qsort as SDL_qsort;
    pub use crate::sdl3_stdinc::qsort_r as SDL_qsort_r;
    pub use crate::sdl3_stdinc::rand as SDL_rand;
    pub use crate::sdl3_stdinc::rand_bits as SDL_rand_bits;
    pub use crate::sdl3_stdinc::rand_bits_r as SDL_rand_bits_r;
    pub use crate::sdl3_stdinc::rand_r as SDL_rand_r;
    pub use crate::sdl3_stdinc::randf as SDL_randf;
    pub use crate::sdl3_stdinc::randf_r as SDL_randf_r;
    pub use crate::sdl3_stdinc::realloc as SDL_realloc;
    pub use crate::sdl3_stdinc::realloc_func as SDL_realloc_func;
    pub use crate::sdl3_stdinc::round as SDL_round;
    pub use crate::sdl3_stdinc::roundf as SDL_roundf;
    pub use crate::sdl3_stdinc::scalbn as SDL_scalbn;
    pub use crate::sdl3_stdinc::scalbnf as SDL_scalbnf;
    pub use crate::sdl3_stdinc::setenv_unsafe as SDL_setenv_unsafe;
    pub use crate::sdl3_stdinc::sin as SDL_sin;
    pub use crate::sdl3_stdinc::sinf as SDL_sinf;
    pub use crate::sdl3_stdinc::size_add_check_overflow as SDL_size_add_check_overflow;
    pub use crate::sdl3_stdinc::size_add_check_overflow_ptr as SDL_size_add_check_overflow_ptr;
    pub use crate::sdl3_stdinc::size_mul_check_overflow as SDL_size_mul_check_overflow;
    pub use crate::sdl3_stdinc::size_mul_check_overflow_ptr as SDL_size_mul_check_overflow_ptr;
    pub use crate::sdl3_stdinc::snprintf as SDL_snprintf;
    pub use crate::sdl3_stdinc::sqrt as SDL_sqrt;
    pub use crate::sdl3_stdinc::sqrtf as SDL_sqrtf;
    pub use crate::sdl3_stdinc::srand as SDL_srand;
    pub use crate::sdl3_stdinc::sscanf as SDL_sscanf;
    pub use crate::sdl3_stdinc::strcasecmp as SDL_strcasecmp;
    pub use crate::sdl3_stdinc::strcasestr as SDL_strcasestr;
    pub use crate::sdl3_stdinc::strchr as SDL_strchr;
    pub use crate::sdl3_stdinc::strcmp as SDL_strcmp;
    pub use crate::sdl3_stdinc::strdup as SDL_strdup;
    pub use crate::sdl3_stdinc::strlcat as SDL_strlcat;
    pub use crate::sdl3_stdinc::strlcpy as SDL_strlcpy;
    pub use crate::sdl3_stdinc::strlen as SDL_strlen;
    pub use crate::sdl3_stdinc::strlwr as SDL_strlwr;
    pub use crate::sdl3_stdinc::strncasecmp as SDL_strncasecmp;
    pub use crate::sdl3_stdinc::strncmp as SDL_strncmp;
    pub use crate::sdl3_stdinc::strndup as SDL_strndup;
    pub use crate::sdl3_stdinc::strnlen as SDL_strnlen;
    pub use crate::sdl3_stdinc::strnstr as SDL_strnstr;
    pub use crate::sdl3_stdinc::strpbrk as SDL_strpbrk;
    pub use crate::sdl3_stdinc::strrchr as SDL_strrchr;
    pub use crate::sdl3_stdinc::strrev as SDL_strrev;
    pub use crate::sdl3_stdinc::strstr as SDL_strstr;
    pub use crate::sdl3_stdinc::strtod as SDL_strtod;
    pub use crate::sdl3_stdinc::strtok_r as SDL_strtok_r;
    pub use crate::sdl3_stdinc::strtol as SDL_strtol;
    pub use crate::sdl3_stdinc::strtoll as SDL_strtoll;
    pub use crate::sdl3_stdinc::strtoul as SDL_strtoul;
    pub use crate::sdl3_stdinc::strtoull as SDL_strtoull;
    pub use crate::sdl3_stdinc::strupr as SDL_strupr;
    pub use crate::sdl3_stdinc::swprintf as SDL_swprintf;
    pub use crate::sdl3_stdinc::tan as SDL_tan;
    pub use crate::sdl3_stdinc::tanf as SDL_tanf;
    pub use crate::sdl3_stdinc::tolower as SDL_tolower;
    pub use crate::sdl3_stdinc::toupper as SDL_toupper;
    pub use crate::sdl3_stdinc::trunc as SDL_trunc;
    pub use crate::sdl3_stdinc::truncf as SDL_truncf;
    pub use crate::sdl3_stdinc::uitoa as SDL_uitoa;
    pub use crate::sdl3_stdinc::ulltoa as SDL_ulltoa;
    pub use crate::sdl3_stdinc::ultoa as SDL_ultoa;
    pub use crate::sdl3_stdinc::unsetenv_unsafe as SDL_unsetenv_unsafe;
    pub use crate::sdl3_stdinc::utf8strlcpy as SDL_utf8strlcpy;
    pub use crate::sdl3_stdinc::utf8strlen as SDL_utf8strlen;
    pub use crate::sdl3_stdinc::utf8strnlen as SDL_utf8strnlen;
    pub use crate::sdl3_stdinc::vasprintf as SDL_vasprintf;
    pub use crate::sdl3_stdinc::vsnprintf as SDL_vsnprintf;
    pub use crate::sdl3_stdinc::vsscanf as SDL_vsscanf;
    pub use crate::sdl3_stdinc::vswprintf as SDL_vswprintf;
    pub use crate::sdl3_stdinc::wchar_t as SDL_wchar_t;
    pub use crate::sdl3_stdinc::wcscasecmp as SDL_wcscasecmp;
    pub use crate::sdl3_stdinc::wcscmp as SDL_wcscmp;
    pub use crate::sdl3_stdinc::wcsdup as SDL_wcsdup;
    pub use crate::sdl3_stdinc::wcslcat as SDL_wcslcat;
    pub use crate::sdl3_stdinc::wcslcpy as SDL_wcslcpy;
    pub use crate::sdl3_stdinc::wcslen as SDL_wcslen;
    pub use crate::sdl3_stdinc::wcsncasecmp as SDL_wcsncasecmp;
    pub use crate::sdl3_stdinc::wcsncmp as SDL_wcsncmp;
    pub use crate::sdl3_stdinc::wcsnlen as SDL_wcsnlen;
    pub use crate::sdl3_stdinc::wcsnstr as SDL_wcsnstr;
    pub use crate::sdl3_stdinc::wcsstr as SDL_wcsstr;
    pub use crate::sdl3_stdinc::wcstol as SDL_wcstol;
    pub use crate::sdl3_stdinc::zeroa as SDL_zeroa;
    pub use crate::sdl3_stdinc::zerop as SDL_zerop;
    pub use crate::sdl3_stdinc::CompareCallback as SDL_CompareCallback;
    pub use crate::sdl3_stdinc::CompareCallback_r as SDL_CompareCallback_r;
    pub use crate::sdl3_stdinc::CreateEnvironment as SDL_CreateEnvironment;
    pub use crate::sdl3_stdinc::DestroyEnvironment as SDL_DestroyEnvironment;
    pub use crate::sdl3_stdinc::Environment as SDL_Environment;
    pub use crate::sdl3_stdinc::FunctionPointer as SDL_FunctionPointer;
    pub use crate::sdl3_stdinc::GetEnvironment as SDL_GetEnvironment;
    pub use crate::sdl3_stdinc::GetEnvironmentVariable as SDL_GetEnvironmentVariable;
    pub use crate::sdl3_stdinc::GetEnvironmentVariables as SDL_GetEnvironmentVariables;
    pub use crate::sdl3_stdinc::GetMemoryFunctions as SDL_GetMemoryFunctions;
    pub use crate::sdl3_stdinc::GetNumAllocations as SDL_GetNumAllocations;
    pub use crate::sdl3_stdinc::GetOriginalMemoryFunctions as SDL_GetOriginalMemoryFunctions;
    pub use crate::sdl3_stdinc::SetEnvironmentVariable as SDL_SetEnvironmentVariable;
    pub use crate::sdl3_stdinc::SetMemoryFunctions as SDL_SetMemoryFunctions;
    pub use crate::sdl3_stdinc::Sint16 as SDL_Sint16;
    pub use crate::sdl3_stdinc::Sint32 as SDL_Sint32;
    pub use crate::sdl3_stdinc::Sint64 as SDL_Sint64;
    pub use crate::sdl3_stdinc::Sint8 as SDL_Sint8;
    pub use crate::sdl3_stdinc::StepBackUTF8 as SDL_StepBackUTF8;
    pub use crate::sdl3_stdinc::StepUTF8 as SDL_StepUTF8;
    pub use crate::sdl3_stdinc::Time as SDL_Time;
    pub use crate::sdl3_stdinc::UCS4ToUTF8 as SDL_UCS4ToUTF8;
    pub use crate::sdl3_stdinc::Uint16 as SDL_Uint16;
    pub use crate::sdl3_stdinc::Uint32 as SDL_Uint32;
    pub use crate::sdl3_stdinc::Uint64 as SDL_Uint64;
    pub use crate::sdl3_stdinc::Uint8 as SDL_Uint8;
    pub use crate::sdl3_stdinc::UnsetEnvironmentVariable as SDL_UnsetEnvironmentVariable;
    pub use crate::sdl3_stdinc::FLT_EPSILON as SDL_FLT_EPSILON;
    pub use crate::sdl3_stdinc::FOURCC as SDL_FOURCC;
    pub use crate::sdl3_stdinc::ICONV_E2BIG as SDL_ICONV_E2BIG;
    pub use crate::sdl3_stdinc::ICONV_EILSEQ as SDL_ICONV_EILSEQ;
    pub use crate::sdl3_stdinc::ICONV_EINVAL as SDL_ICONV_EINVAL;
    pub use crate::sdl3_stdinc::ICONV_ERROR as SDL_ICONV_ERROR;
    pub use crate::sdl3_stdinc::INIT_INTERFACE as SDL_INIT_INTERFACE;
    pub use crate::sdl3_stdinc::SIZE_MAX as SDL_SIZE_MAX;
    pub use crate::sdl3_stdinc::*;
}

pub mod scancode {
    pub use crate::sdl3_scancode::Scancode as SDL_Scancode;
    pub use crate::sdl3_scancode::*;
    pub const SDL_SCANCODE_UNKNOWN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::UNKNOWN;
    pub const SDL_SCANCODE_A: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::A;
    pub const SDL_SCANCODE_B: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::B;
    pub const SDL_SCANCODE_C: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::C;
    pub const SDL_SCANCODE_D: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::D;
    pub const SDL_SCANCODE_E: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::E;
    pub const SDL_SCANCODE_F: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F;
    pub const SDL_SCANCODE_G: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::G;
    pub const SDL_SCANCODE_H: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::H;
    pub const SDL_SCANCODE_I: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::I;
    pub const SDL_SCANCODE_J: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::J;
    pub const SDL_SCANCODE_K: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::K;
    pub const SDL_SCANCODE_L: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::L;
    pub const SDL_SCANCODE_M: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::M;
    pub const SDL_SCANCODE_N: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::N;
    pub const SDL_SCANCODE_O: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::O;
    pub const SDL_SCANCODE_P: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::P;
    pub const SDL_SCANCODE_Q: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::Q;
    pub const SDL_SCANCODE_R: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::R;
    pub const SDL_SCANCODE_S: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::S;
    pub const SDL_SCANCODE_T: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::T;
    pub const SDL_SCANCODE_U: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::U;
    pub const SDL_SCANCODE_V: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::V;
    pub const SDL_SCANCODE_W: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::W;
    pub const SDL_SCANCODE_X: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::X;
    pub const SDL_SCANCODE_Y: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::Y;
    pub const SDL_SCANCODE_Z: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::Z;
    pub const SDL_SCANCODE_1: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_1;
    pub const SDL_SCANCODE_2: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_2;
    pub const SDL_SCANCODE_3: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_3;
    pub const SDL_SCANCODE_4: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_4;
    pub const SDL_SCANCODE_5: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_5;
    pub const SDL_SCANCODE_6: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_6;
    pub const SDL_SCANCODE_7: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_7;
    pub const SDL_SCANCODE_8: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_8;
    pub const SDL_SCANCODE_9: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_9;
    pub const SDL_SCANCODE_0: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::_0;
    pub const SDL_SCANCODE_RETURN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RETURN;
    pub const SDL_SCANCODE_ESCAPE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::ESCAPE;
    pub const SDL_SCANCODE_BACKSPACE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::BACKSPACE;
    pub const SDL_SCANCODE_TAB: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::TAB;
    pub const SDL_SCANCODE_SPACE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SPACE;
    pub const SDL_SCANCODE_MINUS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MINUS;
    pub const SDL_SCANCODE_EQUALS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::EQUALS;
    pub const SDL_SCANCODE_LEFTBRACKET: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LEFTBRACKET;
    pub const SDL_SCANCODE_RIGHTBRACKET: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RIGHTBRACKET;
    pub const SDL_SCANCODE_BACKSLASH: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::BACKSLASH;
    pub const SDL_SCANCODE_NONUSHASH: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::NONUSHASH;
    pub const SDL_SCANCODE_SEMICOLON: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SEMICOLON;
    pub const SDL_SCANCODE_APOSTROPHE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::APOSTROPHE;
    pub const SDL_SCANCODE_GRAVE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::GRAVE;
    pub const SDL_SCANCODE_COMMA: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::COMMA;
    pub const SDL_SCANCODE_PERIOD: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::PERIOD;
    pub const SDL_SCANCODE_SLASH: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SLASH;
    pub const SDL_SCANCODE_CAPSLOCK: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CAPSLOCK;
    pub const SDL_SCANCODE_F1: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F1;
    pub const SDL_SCANCODE_F2: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F2;
    pub const SDL_SCANCODE_F3: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F3;
    pub const SDL_SCANCODE_F4: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F4;
    pub const SDL_SCANCODE_F5: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F5;
    pub const SDL_SCANCODE_F6: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F6;
    pub const SDL_SCANCODE_F7: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F7;
    pub const SDL_SCANCODE_F8: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F8;
    pub const SDL_SCANCODE_F9: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::F9;
    pub const SDL_SCANCODE_F10: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F10;
    pub const SDL_SCANCODE_F11: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F11;
    pub const SDL_SCANCODE_F12: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F12;
    pub const SDL_SCANCODE_PRINTSCREEN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::PRINTSCREEN;
    pub const SDL_SCANCODE_SCROLLLOCK: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SCROLLLOCK;
    pub const SDL_SCANCODE_PAUSE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::PAUSE;
    pub const SDL_SCANCODE_INSERT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INSERT;
    pub const SDL_SCANCODE_HOME: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::HOME;
    pub const SDL_SCANCODE_PAGEUP: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::PAGEUP;
    pub const SDL_SCANCODE_DELETE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::DELETE;
    pub const SDL_SCANCODE_END: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::END;
    pub const SDL_SCANCODE_PAGEDOWN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::PAGEDOWN;
    pub const SDL_SCANCODE_RIGHT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RIGHT;
    pub const SDL_SCANCODE_LEFT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LEFT;
    pub const SDL_SCANCODE_DOWN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::DOWN;
    pub const SDL_SCANCODE_UP: crate::sdl3_scancode::Scancode = crate::sdl3_scancode::Scancode::UP;
    pub const SDL_SCANCODE_NUMLOCKCLEAR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::NUMLOCKCLEAR;
    pub const SDL_SCANCODE_KP_DIVIDE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_DIVIDE;
    pub const SDL_SCANCODE_KP_MULTIPLY: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MULTIPLY;
    pub const SDL_SCANCODE_KP_MINUS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MINUS;
    pub const SDL_SCANCODE_KP_PLUS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_PLUS;
    pub const SDL_SCANCODE_KP_ENTER: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_ENTER;
    pub const SDL_SCANCODE_KP_1: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_1;
    pub const SDL_SCANCODE_KP_2: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_2;
    pub const SDL_SCANCODE_KP_3: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_3;
    pub const SDL_SCANCODE_KP_4: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_4;
    pub const SDL_SCANCODE_KP_5: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_5;
    pub const SDL_SCANCODE_KP_6: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_6;
    pub const SDL_SCANCODE_KP_7: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_7;
    pub const SDL_SCANCODE_KP_8: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_8;
    pub const SDL_SCANCODE_KP_9: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_9;
    pub const SDL_SCANCODE_KP_0: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_0;
    pub const SDL_SCANCODE_KP_PERIOD: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_PERIOD;
    pub const SDL_SCANCODE_NONUSBACKSLASH: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::NONUSBACKSLASH;
    pub const SDL_SCANCODE_APPLICATION: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::APPLICATION;
    pub const SDL_SCANCODE_POWER: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::POWER;
    pub const SDL_SCANCODE_KP_EQUALS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_EQUALS;
    pub const SDL_SCANCODE_F13: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F13;
    pub const SDL_SCANCODE_F14: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F14;
    pub const SDL_SCANCODE_F15: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F15;
    pub const SDL_SCANCODE_F16: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F16;
    pub const SDL_SCANCODE_F17: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F17;
    pub const SDL_SCANCODE_F18: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F18;
    pub const SDL_SCANCODE_F19: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F19;
    pub const SDL_SCANCODE_F20: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F20;
    pub const SDL_SCANCODE_F21: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F21;
    pub const SDL_SCANCODE_F22: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F22;
    pub const SDL_SCANCODE_F23: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F23;
    pub const SDL_SCANCODE_F24: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::F24;
    pub const SDL_SCANCODE_EXECUTE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::EXECUTE;
    pub const SDL_SCANCODE_HELP: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::HELP;
    pub const SDL_SCANCODE_MENU: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MENU;
    pub const SDL_SCANCODE_SELECT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SELECT;
    pub const SDL_SCANCODE_STOP: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::STOP;
    pub const SDL_SCANCODE_AGAIN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AGAIN;
    pub const SDL_SCANCODE_UNDO: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::UNDO;
    pub const SDL_SCANCODE_CUT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CUT;
    pub const SDL_SCANCODE_COPY: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::COPY;
    pub const SDL_SCANCODE_PASTE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::PASTE;
    pub const SDL_SCANCODE_FIND: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::FIND;
    pub const SDL_SCANCODE_MUTE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MUTE;
    pub const SDL_SCANCODE_VOLUMEUP: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::VOLUMEUP;
    pub const SDL_SCANCODE_VOLUMEDOWN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::VOLUMEDOWN;
    pub const SDL_SCANCODE_KP_COMMA: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_COMMA;
    pub const SDL_SCANCODE_KP_EQUALSAS400: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_EQUALSAS400;
    pub const SDL_SCANCODE_INTERNATIONAL1: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL1;
    pub const SDL_SCANCODE_INTERNATIONAL2: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL2;
    pub const SDL_SCANCODE_INTERNATIONAL3: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL3;
    pub const SDL_SCANCODE_INTERNATIONAL4: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL4;
    pub const SDL_SCANCODE_INTERNATIONAL5: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL5;
    pub const SDL_SCANCODE_INTERNATIONAL6: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL6;
    pub const SDL_SCANCODE_INTERNATIONAL7: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL7;
    pub const SDL_SCANCODE_INTERNATIONAL8: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL8;
    pub const SDL_SCANCODE_INTERNATIONAL9: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::INTERNATIONAL9;
    pub const SDL_SCANCODE_LANG1: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG1;
    pub const SDL_SCANCODE_LANG2: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG2;
    pub const SDL_SCANCODE_LANG3: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG3;
    pub const SDL_SCANCODE_LANG4: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG4;
    pub const SDL_SCANCODE_LANG5: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG5;
    pub const SDL_SCANCODE_LANG6: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG6;
    pub const SDL_SCANCODE_LANG7: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG7;
    pub const SDL_SCANCODE_LANG8: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG8;
    pub const SDL_SCANCODE_LANG9: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LANG9;
    pub const SDL_SCANCODE_ALTERASE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::ALTERASE;
    pub const SDL_SCANCODE_SYSREQ: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SYSREQ;
    pub const SDL_SCANCODE_CANCEL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CANCEL;
    pub const SDL_SCANCODE_CLEAR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CLEAR;
    pub const SDL_SCANCODE_PRIOR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::PRIOR;
    pub const SDL_SCANCODE_RETURN2: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RETURN2;
    pub const SDL_SCANCODE_SEPARATOR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SEPARATOR;
    pub const SDL_SCANCODE_OUT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::OUT;
    pub const SDL_SCANCODE_OPER: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::OPER;
    pub const SDL_SCANCODE_CLEARAGAIN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CLEARAGAIN;
    pub const SDL_SCANCODE_CRSEL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CRSEL;
    pub const SDL_SCANCODE_EXSEL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::EXSEL;
    pub const SDL_SCANCODE_FRONT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::FRONT;
    pub const SDL_SCANCODE_KP_00: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_00;
    pub const SDL_SCANCODE_KP_000: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_000;
    pub const SDL_SCANCODE_THOUSANDSSEPARATOR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::THOUSANDSSEPARATOR;
    pub const SDL_SCANCODE_DECIMALSEPARATOR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::DECIMALSEPARATOR;
    pub const SDL_SCANCODE_CURRENCYUNIT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CURRENCYUNIT;
    pub const SDL_SCANCODE_CURRENCYSUBUNIT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CURRENCYSUBUNIT;
    pub const SDL_SCANCODE_KP_LEFTPAREN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_LEFTPAREN;
    pub const SDL_SCANCODE_KP_RIGHTPAREN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_RIGHTPAREN;
    pub const SDL_SCANCODE_KP_LEFTBRACE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_LEFTBRACE;
    pub const SDL_SCANCODE_KP_RIGHTBRACE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_RIGHTBRACE;
    pub const SDL_SCANCODE_KP_TAB: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_TAB;
    pub const SDL_SCANCODE_KP_BACKSPACE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_BACKSPACE;
    pub const SDL_SCANCODE_KP_A: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_A;
    pub const SDL_SCANCODE_KP_B: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_B;
    pub const SDL_SCANCODE_KP_C: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_C;
    pub const SDL_SCANCODE_KP_D: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_D;
    pub const SDL_SCANCODE_KP_E: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_E;
    pub const SDL_SCANCODE_KP_F: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_F;
    pub const SDL_SCANCODE_KP_XOR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_XOR;
    pub const SDL_SCANCODE_KP_POWER: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_POWER;
    pub const SDL_SCANCODE_KP_PERCENT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_PERCENT;
    pub const SDL_SCANCODE_KP_LESS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_LESS;
    pub const SDL_SCANCODE_KP_GREATER: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_GREATER;
    pub const SDL_SCANCODE_KP_AMPERSAND: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_AMPERSAND;
    pub const SDL_SCANCODE_KP_DBLAMPERSAND: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_DBLAMPERSAND;
    pub const SDL_SCANCODE_KP_VERTICALBAR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_VERTICALBAR;
    pub const SDL_SCANCODE_KP_DBLVERTICALBAR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_DBLVERTICALBAR;
    pub const SDL_SCANCODE_KP_COLON: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_COLON;
    pub const SDL_SCANCODE_KP_HASH: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_HASH;
    pub const SDL_SCANCODE_KP_SPACE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_SPACE;
    pub const SDL_SCANCODE_KP_AT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_AT;
    pub const SDL_SCANCODE_KP_EXCLAM: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_EXCLAM;
    pub const SDL_SCANCODE_KP_MEMSTORE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MEMSTORE;
    pub const SDL_SCANCODE_KP_MEMRECALL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MEMRECALL;
    pub const SDL_SCANCODE_KP_MEMCLEAR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MEMCLEAR;
    pub const SDL_SCANCODE_KP_MEMADD: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MEMADD;
    pub const SDL_SCANCODE_KP_MEMSUBTRACT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MEMSUBTRACT;
    pub const SDL_SCANCODE_KP_MEMMULTIPLY: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MEMMULTIPLY;
    pub const SDL_SCANCODE_KP_MEMDIVIDE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_MEMDIVIDE;
    pub const SDL_SCANCODE_KP_PLUSMINUS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_PLUSMINUS;
    pub const SDL_SCANCODE_KP_CLEAR: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_CLEAR;
    pub const SDL_SCANCODE_KP_CLEARENTRY: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_CLEARENTRY;
    pub const SDL_SCANCODE_KP_BINARY: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_BINARY;
    pub const SDL_SCANCODE_KP_OCTAL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_OCTAL;
    pub const SDL_SCANCODE_KP_DECIMAL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_DECIMAL;
    pub const SDL_SCANCODE_KP_HEXADECIMAL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::KP_HEXADECIMAL;
    pub const SDL_SCANCODE_LCTRL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LCTRL;
    pub const SDL_SCANCODE_LSHIFT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LSHIFT;
    pub const SDL_SCANCODE_LALT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LALT;
    pub const SDL_SCANCODE_LGUI: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::LGUI;
    pub const SDL_SCANCODE_RCTRL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RCTRL;
    pub const SDL_SCANCODE_RSHIFT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RSHIFT;
    pub const SDL_SCANCODE_RALT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RALT;
    pub const SDL_SCANCODE_RGUI: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RGUI;
    pub const SDL_SCANCODE_MODE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MODE;
    pub const SDL_SCANCODE_SLEEP: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SLEEP;
    pub const SDL_SCANCODE_WAKE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::WAKE;
    pub const SDL_SCANCODE_CHANNEL_INCREMENT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CHANNEL_INCREMENT;
    pub const SDL_SCANCODE_CHANNEL_DECREMENT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CHANNEL_DECREMENT;
    pub const SDL_SCANCODE_MEDIA_PLAY: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_PLAY;
    pub const SDL_SCANCODE_MEDIA_PAUSE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_PAUSE;
    pub const SDL_SCANCODE_MEDIA_RECORD: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_RECORD;
    pub const SDL_SCANCODE_MEDIA_FAST_FORWARD: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_FAST_FORWARD;
    pub const SDL_SCANCODE_MEDIA_REWIND: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_REWIND;
    pub const SDL_SCANCODE_MEDIA_NEXT_TRACK: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_NEXT_TRACK;
    pub const SDL_SCANCODE_MEDIA_PREVIOUS_TRACK: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_PREVIOUS_TRACK;
    pub const SDL_SCANCODE_MEDIA_STOP: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_STOP;
    pub const SDL_SCANCODE_MEDIA_EJECT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_EJECT;
    pub const SDL_SCANCODE_MEDIA_PLAY_PAUSE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_PLAY_PAUSE;
    pub const SDL_SCANCODE_MEDIA_SELECT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::MEDIA_SELECT;
    pub const SDL_SCANCODE_AC_NEW: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_NEW;
    pub const SDL_SCANCODE_AC_OPEN: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_OPEN;
    pub const SDL_SCANCODE_AC_CLOSE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_CLOSE;
    pub const SDL_SCANCODE_AC_EXIT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_EXIT;
    pub const SDL_SCANCODE_AC_SAVE: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_SAVE;
    pub const SDL_SCANCODE_AC_PRINT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_PRINT;
    pub const SDL_SCANCODE_AC_PROPERTIES: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_PROPERTIES;
    pub const SDL_SCANCODE_AC_SEARCH: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_SEARCH;
    pub const SDL_SCANCODE_AC_HOME: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_HOME;
    pub const SDL_SCANCODE_AC_BACK: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_BACK;
    pub const SDL_SCANCODE_AC_FORWARD: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_FORWARD;
    pub const SDL_SCANCODE_AC_STOP: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_STOP;
    pub const SDL_SCANCODE_AC_REFRESH: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_REFRESH;
    pub const SDL_SCANCODE_AC_BOOKMARKS: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::AC_BOOKMARKS;
    pub const SDL_SCANCODE_SOFTLEFT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SOFTLEFT;
    pub const SDL_SCANCODE_SOFTRIGHT: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::SOFTRIGHT;
    pub const SDL_SCANCODE_CALL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::CALL;
    pub const SDL_SCANCODE_ENDCALL: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::ENDCALL;
    pub const SDL_SCANCODE_RESERVED: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::RESERVED;
    pub const SDL_SCANCODE_UNNAMED_511: crate::sdl3_scancode::Scancode =
        crate::sdl3_scancode::Scancode::UNNAMED_511;
}

pub mod keycode {
    pub use crate::sdl3_keycode::Keycode as SDL_Keycode;
    pub use crate::sdl3_keycode::Keymod as SDL_Keymod;
    pub use crate::sdl3_keycode::KeymodFlag as SDL_KeymodFlag;
    pub use crate::sdl3_keycode::KMOD_ALT as SDL_KMOD_ALT;
    pub use crate::sdl3_keycode::KMOD_CAPS as SDL_KMOD_CAPS;
    pub use crate::sdl3_keycode::KMOD_CTRL as SDL_KMOD_CTRL;
    pub use crate::sdl3_keycode::KMOD_GUI as SDL_KMOD_GUI;
    pub use crate::sdl3_keycode::KMOD_LALT as SDL_KMOD_LALT;
    pub use crate::sdl3_keycode::KMOD_LCTRL as SDL_KMOD_LCTRL;
    pub use crate::sdl3_keycode::KMOD_LEVEL5 as SDL_KMOD_LEVEL5;
    pub use crate::sdl3_keycode::KMOD_LGUI as SDL_KMOD_LGUI;
    pub use crate::sdl3_keycode::KMOD_LSHIFT as SDL_KMOD_LSHIFT;
    pub use crate::sdl3_keycode::KMOD_MODE as SDL_KMOD_MODE;
    pub use crate::sdl3_keycode::KMOD_NONE as SDL_KMOD_NONE;
    pub use crate::sdl3_keycode::KMOD_NUM as SDL_KMOD_NUM;
    pub use crate::sdl3_keycode::KMOD_RALT as SDL_KMOD_RALT;
    pub use crate::sdl3_keycode::KMOD_RCTRL as SDL_KMOD_RCTRL;
    pub use crate::sdl3_keycode::KMOD_RGUI as SDL_KMOD_RGUI;
    pub use crate::sdl3_keycode::KMOD_RSHIFT as SDL_KMOD_RSHIFT;
    pub use crate::sdl3_keycode::KMOD_SCROLL as SDL_KMOD_SCROLL;
    pub use crate::sdl3_keycode::KMOD_SHIFT as SDL_KMOD_SHIFT;
    pub use crate::sdl3_keycode::K_0 as SDL_K_0;
    pub use crate::sdl3_keycode::K_0 as SDLK_0;
    pub use crate::sdl3_keycode::K_1 as SDL_K_1;
    pub use crate::sdl3_keycode::K_1 as SDLK_1;
    pub use crate::sdl3_keycode::K_2 as SDL_K_2;
    pub use crate::sdl3_keycode::K_2 as SDLK_2;
    pub use crate::sdl3_keycode::K_3 as SDL_K_3;
    pub use crate::sdl3_keycode::K_3 as SDLK_3;
    pub use crate::sdl3_keycode::K_4 as SDL_K_4;
    pub use crate::sdl3_keycode::K_4 as SDLK_4;
    pub use crate::sdl3_keycode::K_5 as SDL_K_5;
    pub use crate::sdl3_keycode::K_5 as SDLK_5;
    pub use crate::sdl3_keycode::K_6 as SDL_K_6;
    pub use crate::sdl3_keycode::K_6 as SDLK_6;
    pub use crate::sdl3_keycode::K_7 as SDL_K_7;
    pub use crate::sdl3_keycode::K_7 as SDLK_7;
    pub use crate::sdl3_keycode::K_8 as SDL_K_8;
    pub use crate::sdl3_keycode::K_8 as SDLK_8;
    pub use crate::sdl3_keycode::K_9 as SDL_K_9;
    pub use crate::sdl3_keycode::K_9 as SDLK_9;
    pub use crate::sdl3_keycode::K_A as SDL_K_A;
    pub use crate::sdl3_keycode::K_A as SDLK_A;
    pub use crate::sdl3_keycode::K_AC_BACK as SDL_K_AC_BACK;
    pub use crate::sdl3_keycode::K_AC_BACK as SDLK_AC_BACK;
    pub use crate::sdl3_keycode::K_AC_BOOKMARKS as SDL_K_AC_BOOKMARKS;
    pub use crate::sdl3_keycode::K_AC_BOOKMARKS as SDLK_AC_BOOKMARKS;
    pub use crate::sdl3_keycode::K_AC_CLOSE as SDL_K_AC_CLOSE;
    pub use crate::sdl3_keycode::K_AC_CLOSE as SDLK_AC_CLOSE;
    pub use crate::sdl3_keycode::K_AC_EXIT as SDL_K_AC_EXIT;
    pub use crate::sdl3_keycode::K_AC_EXIT as SDLK_AC_EXIT;
    pub use crate::sdl3_keycode::K_AC_FORWARD as SDL_K_AC_FORWARD;
    pub use crate::sdl3_keycode::K_AC_FORWARD as SDLK_AC_FORWARD;
    pub use crate::sdl3_keycode::K_AC_HOME as SDL_K_AC_HOME;
    pub use crate::sdl3_keycode::K_AC_HOME as SDLK_AC_HOME;
    pub use crate::sdl3_keycode::K_AC_NEW as SDL_K_AC_NEW;
    pub use crate::sdl3_keycode::K_AC_NEW as SDLK_AC_NEW;
    pub use crate::sdl3_keycode::K_AC_OPEN as SDL_K_AC_OPEN;
    pub use crate::sdl3_keycode::K_AC_OPEN as SDLK_AC_OPEN;
    pub use crate::sdl3_keycode::K_AC_PRINT as SDL_K_AC_PRINT;
    pub use crate::sdl3_keycode::K_AC_PRINT as SDLK_AC_PRINT;
    pub use crate::sdl3_keycode::K_AC_PROPERTIES as SDL_K_AC_PROPERTIES;
    pub use crate::sdl3_keycode::K_AC_PROPERTIES as SDLK_AC_PROPERTIES;
    pub use crate::sdl3_keycode::K_AC_REFRESH as SDL_K_AC_REFRESH;
    pub use crate::sdl3_keycode::K_AC_REFRESH as SDLK_AC_REFRESH;
    pub use crate::sdl3_keycode::K_AC_SAVE as SDL_K_AC_SAVE;
    pub use crate::sdl3_keycode::K_AC_SAVE as SDLK_AC_SAVE;
    pub use crate::sdl3_keycode::K_AC_SEARCH as SDL_K_AC_SEARCH;
    pub use crate::sdl3_keycode::K_AC_SEARCH as SDLK_AC_SEARCH;
    pub use crate::sdl3_keycode::K_AC_STOP as SDL_K_AC_STOP;
    pub use crate::sdl3_keycode::K_AC_STOP as SDLK_AC_STOP;
    pub use crate::sdl3_keycode::K_AGAIN as SDL_K_AGAIN;
    pub use crate::sdl3_keycode::K_AGAIN as SDLK_AGAIN;
    pub use crate::sdl3_keycode::K_ALTERASE as SDL_K_ALTERASE;
    pub use crate::sdl3_keycode::K_ALTERASE as SDLK_ALTERASE;
    pub use crate::sdl3_keycode::K_AMPERSAND as SDL_K_AMPERSAND;
    pub use crate::sdl3_keycode::K_AMPERSAND as SDLK_AMPERSAND;
    pub use crate::sdl3_keycode::K_APOSTROPHE as SDL_K_APOSTROPHE;
    pub use crate::sdl3_keycode::K_APOSTROPHE as SDLK_APOSTROPHE;
    pub use crate::sdl3_keycode::K_APPLICATION as SDL_K_APPLICATION;
    pub use crate::sdl3_keycode::K_APPLICATION as SDLK_APPLICATION;
    pub use crate::sdl3_keycode::K_ASTERISK as SDL_K_ASTERISK;
    pub use crate::sdl3_keycode::K_ASTERISK as SDLK_ASTERISK;
    pub use crate::sdl3_keycode::K_AT as SDL_K_AT;
    pub use crate::sdl3_keycode::K_AT as SDLK_AT;
    pub use crate::sdl3_keycode::K_B as SDL_K_B;
    pub use crate::sdl3_keycode::K_B as SDLK_B;
    pub use crate::sdl3_keycode::K_BACKSLASH as SDL_K_BACKSLASH;
    pub use crate::sdl3_keycode::K_BACKSLASH as SDLK_BACKSLASH;
    pub use crate::sdl3_keycode::K_BACKSPACE as SDL_K_BACKSPACE;
    pub use crate::sdl3_keycode::K_BACKSPACE as SDLK_BACKSPACE;
    pub use crate::sdl3_keycode::K_C as SDL_K_C;
    pub use crate::sdl3_keycode::K_C as SDLK_C;
    pub use crate::sdl3_keycode::K_CALL as SDL_K_CALL;
    pub use crate::sdl3_keycode::K_CALL as SDLK_CALL;
    pub use crate::sdl3_keycode::K_CANCEL as SDL_K_CANCEL;
    pub use crate::sdl3_keycode::K_CANCEL as SDLK_CANCEL;
    pub use crate::sdl3_keycode::K_CAPSLOCK as SDL_K_CAPSLOCK;
    pub use crate::sdl3_keycode::K_CAPSLOCK as SDLK_CAPSLOCK;
    pub use crate::sdl3_keycode::K_CARET as SDL_K_CARET;
    pub use crate::sdl3_keycode::K_CARET as SDLK_CARET;
    pub use crate::sdl3_keycode::K_CHANNEL_DECREMENT as SDL_K_CHANNEL_DECREMENT;
    pub use crate::sdl3_keycode::K_CHANNEL_DECREMENT as SDLK_CHANNEL_DECREMENT;
    pub use crate::sdl3_keycode::K_CHANNEL_INCREMENT as SDL_K_CHANNEL_INCREMENT;
    pub use crate::sdl3_keycode::K_CHANNEL_INCREMENT as SDLK_CHANNEL_INCREMENT;
    pub use crate::sdl3_keycode::K_CLEAR as SDL_K_CLEAR;
    pub use crate::sdl3_keycode::K_CLEAR as SDLK_CLEAR;
    pub use crate::sdl3_keycode::K_CLEARAGAIN as SDL_K_CLEARAGAIN;
    pub use crate::sdl3_keycode::K_CLEARAGAIN as SDLK_CLEARAGAIN;
    pub use crate::sdl3_keycode::K_COLON as SDL_K_COLON;
    pub use crate::sdl3_keycode::K_COLON as SDLK_COLON;
    pub use crate::sdl3_keycode::K_COMMA as SDL_K_COMMA;
    pub use crate::sdl3_keycode::K_COMMA as SDLK_COMMA;
    pub use crate::sdl3_keycode::K_COPY as SDL_K_COPY;
    pub use crate::sdl3_keycode::K_COPY as SDLK_COPY;
    pub use crate::sdl3_keycode::K_CRSEL as SDL_K_CRSEL;
    pub use crate::sdl3_keycode::K_CRSEL as SDLK_CRSEL;
    pub use crate::sdl3_keycode::K_CURRENCYSUBUNIT as SDL_K_CURRENCYSUBUNIT;
    pub use crate::sdl3_keycode::K_CURRENCYSUBUNIT as SDLK_CURRENCYSUBUNIT;
    pub use crate::sdl3_keycode::K_CURRENCYUNIT as SDL_K_CURRENCYUNIT;
    pub use crate::sdl3_keycode::K_CURRENCYUNIT as SDLK_CURRENCYUNIT;
    pub use crate::sdl3_keycode::K_CUT as SDL_K_CUT;
    pub use crate::sdl3_keycode::K_CUT as SDLK_CUT;
    pub use crate::sdl3_keycode::K_D as SDL_K_D;
    pub use crate::sdl3_keycode::K_D as SDLK_D;
    pub use crate::sdl3_keycode::K_DBLAPOSTROPHE as SDL_K_DBLAPOSTROPHE;
    pub use crate::sdl3_keycode::K_DBLAPOSTROPHE as SDLK_DBLAPOSTROPHE;
    pub use crate::sdl3_keycode::K_DECIMALSEPARATOR as SDL_K_DECIMALSEPARATOR;
    pub use crate::sdl3_keycode::K_DECIMALSEPARATOR as SDLK_DECIMALSEPARATOR;
    pub use crate::sdl3_keycode::K_DELETE as SDL_K_DELETE;
    pub use crate::sdl3_keycode::K_DELETE as SDLK_DELETE;
    pub use crate::sdl3_keycode::K_DOLLAR as SDL_K_DOLLAR;
    pub use crate::sdl3_keycode::K_DOLLAR as SDLK_DOLLAR;
    pub use crate::sdl3_keycode::K_DOWN as SDL_K_DOWN;
    pub use crate::sdl3_keycode::K_DOWN as SDLK_DOWN;
    pub use crate::sdl3_keycode::K_E as SDL_K_E;
    pub use crate::sdl3_keycode::K_E as SDLK_E;
    pub use crate::sdl3_keycode::K_END as SDL_K_END;
    pub use crate::sdl3_keycode::K_END as SDLK_END;
    pub use crate::sdl3_keycode::K_ENDCALL as SDL_K_ENDCALL;
    pub use crate::sdl3_keycode::K_ENDCALL as SDLK_ENDCALL;
    pub use crate::sdl3_keycode::K_EQUALS as SDL_K_EQUALS;
    pub use crate::sdl3_keycode::K_EQUALS as SDLK_EQUALS;
    pub use crate::sdl3_keycode::K_ESCAPE as SDL_K_ESCAPE;
    pub use crate::sdl3_keycode::K_ESCAPE as SDLK_ESCAPE;
    pub use crate::sdl3_keycode::K_EXCLAIM as SDL_K_EXCLAIM;
    pub use crate::sdl3_keycode::K_EXCLAIM as SDLK_EXCLAIM;
    pub use crate::sdl3_keycode::K_EXECUTE as SDL_K_EXECUTE;
    pub use crate::sdl3_keycode::K_EXECUTE as SDLK_EXECUTE;
    pub use crate::sdl3_keycode::K_EXSEL as SDL_K_EXSEL;
    pub use crate::sdl3_keycode::K_EXSEL as SDLK_EXSEL;
    pub use crate::sdl3_keycode::K_EXTENDED_MASK as SDL_K_EXTENDED_MASK;
    pub use crate::sdl3_keycode::K_EXTENDED_MASK as SDLK_EXTENDED_MASK;
    pub use crate::sdl3_keycode::K_F as SDL_K_F;
    pub use crate::sdl3_keycode::K_F as SDLK_F;
    pub use crate::sdl3_keycode::K_F1 as SDL_K_F1;
    pub use crate::sdl3_keycode::K_F1 as SDLK_F1;
    pub use crate::sdl3_keycode::K_F10 as SDL_K_F10;
    pub use crate::sdl3_keycode::K_F10 as SDLK_F10;
    pub use crate::sdl3_keycode::K_F11 as SDL_K_F11;
    pub use crate::sdl3_keycode::K_F11 as SDLK_F11;
    pub use crate::sdl3_keycode::K_F12 as SDL_K_F12;
    pub use crate::sdl3_keycode::K_F12 as SDLK_F12;
    pub use crate::sdl3_keycode::K_F13 as SDL_K_F13;
    pub use crate::sdl3_keycode::K_F13 as SDLK_F13;
    pub use crate::sdl3_keycode::K_F14 as SDL_K_F14;
    pub use crate::sdl3_keycode::K_F14 as SDLK_F14;
    pub use crate::sdl3_keycode::K_F15 as SDL_K_F15;
    pub use crate::sdl3_keycode::K_F15 as SDLK_F15;
    pub use crate::sdl3_keycode::K_F16 as SDL_K_F16;
    pub use crate::sdl3_keycode::K_F16 as SDLK_F16;
    pub use crate::sdl3_keycode::K_F17 as SDL_K_F17;
    pub use crate::sdl3_keycode::K_F17 as SDLK_F17;
    pub use crate::sdl3_keycode::K_F18 as SDL_K_F18;
    pub use crate::sdl3_keycode::K_F18 as SDLK_F18;
    pub use crate::sdl3_keycode::K_F19 as SDL_K_F19;
    pub use crate::sdl3_keycode::K_F19 as SDLK_F19;
    pub use crate::sdl3_keycode::K_F2 as SDL_K_F2;
    pub use crate::sdl3_keycode::K_F2 as SDLK_F2;
    pub use crate::sdl3_keycode::K_F20 as SDL_K_F20;
    pub use crate::sdl3_keycode::K_F20 as SDLK_F20;
    pub use crate::sdl3_keycode::K_F21 as SDL_K_F21;
    pub use crate::sdl3_keycode::K_F21 as SDLK_F21;
    pub use crate::sdl3_keycode::K_F22 as SDL_K_F22;
    pub use crate::sdl3_keycode::K_F22 as SDLK_F22;
    pub use crate::sdl3_keycode::K_F23 as SDL_K_F23;
    pub use crate::sdl3_keycode::K_F23 as SDLK_F23;
    pub use crate::sdl3_keycode::K_F24 as SDL_K_F24;
    pub use crate::sdl3_keycode::K_F24 as SDLK_F24;
    pub use crate::sdl3_keycode::K_F3 as SDL_K_F3;
    pub use crate::sdl3_keycode::K_F3 as SDLK_F3;
    pub use crate::sdl3_keycode::K_F4 as SDL_K_F4;
    pub use crate::sdl3_keycode::K_F4 as SDLK_F4;
    pub use crate::sdl3_keycode::K_F5 as SDL_K_F5;
    pub use crate::sdl3_keycode::K_F5 as SDLK_F5;
    pub use crate::sdl3_keycode::K_F6 as SDL_K_F6;
    pub use crate::sdl3_keycode::K_F6 as SDLK_F6;
    pub use crate::sdl3_keycode::K_F7 as SDL_K_F7;
    pub use crate::sdl3_keycode::K_F7 as SDLK_F7;
    pub use crate::sdl3_keycode::K_F8 as SDL_K_F8;
    pub use crate::sdl3_keycode::K_F8 as SDLK_F8;
    pub use crate::sdl3_keycode::K_F9 as SDL_K_F9;
    pub use crate::sdl3_keycode::K_F9 as SDLK_F9;
    pub use crate::sdl3_keycode::K_FIND as SDL_K_FIND;
    pub use crate::sdl3_keycode::K_FIND as SDLK_FIND;
    pub use crate::sdl3_keycode::K_FRONT as SDL_K_FRONT;
    pub use crate::sdl3_keycode::K_FRONT as SDLK_FRONT;
    pub use crate::sdl3_keycode::K_G as SDL_K_G;
    pub use crate::sdl3_keycode::K_G as SDLK_G;
    pub use crate::sdl3_keycode::K_GRAVE as SDL_K_GRAVE;
    pub use crate::sdl3_keycode::K_GRAVE as SDLK_GRAVE;
    pub use crate::sdl3_keycode::K_GREATER as SDL_K_GREATER;
    pub use crate::sdl3_keycode::K_GREATER as SDLK_GREATER;
    pub use crate::sdl3_keycode::K_H as SDL_K_H;
    pub use crate::sdl3_keycode::K_H as SDLK_H;
    pub use crate::sdl3_keycode::K_HASH as SDL_K_HASH;
    pub use crate::sdl3_keycode::K_HASH as SDLK_HASH;
    pub use crate::sdl3_keycode::K_HELP as SDL_K_HELP;
    pub use crate::sdl3_keycode::K_HELP as SDLK_HELP;
    pub use crate::sdl3_keycode::K_HOME as SDL_K_HOME;
    pub use crate::sdl3_keycode::K_HOME as SDLK_HOME;
    pub use crate::sdl3_keycode::K_I as SDL_K_I;
    pub use crate::sdl3_keycode::K_I as SDLK_I;
    pub use crate::sdl3_keycode::K_INSERT as SDL_K_INSERT;
    pub use crate::sdl3_keycode::K_INSERT as SDLK_INSERT;
    pub use crate::sdl3_keycode::K_J as SDL_K_J;
    pub use crate::sdl3_keycode::K_J as SDLK_J;
    pub use crate::sdl3_keycode::K_K as SDL_K_K;
    pub use crate::sdl3_keycode::K_K as SDLK_K;
    pub use crate::sdl3_keycode::K_KP_0 as SDL_K_KP_0;
    pub use crate::sdl3_keycode::K_KP_0 as SDLK_KP_0;
    pub use crate::sdl3_keycode::K_KP_00 as SDL_K_KP_00;
    pub use crate::sdl3_keycode::K_KP_00 as SDLK_KP_00;
    pub use crate::sdl3_keycode::K_KP_000 as SDL_K_KP_000;
    pub use crate::sdl3_keycode::K_KP_000 as SDLK_KP_000;
    pub use crate::sdl3_keycode::K_KP_1 as SDL_K_KP_1;
    pub use crate::sdl3_keycode::K_KP_1 as SDLK_KP_1;
    pub use crate::sdl3_keycode::K_KP_2 as SDL_K_KP_2;
    pub use crate::sdl3_keycode::K_KP_2 as SDLK_KP_2;
    pub use crate::sdl3_keycode::K_KP_3 as SDL_K_KP_3;
    pub use crate::sdl3_keycode::K_KP_3 as SDLK_KP_3;
    pub use crate::sdl3_keycode::K_KP_4 as SDL_K_KP_4;
    pub use crate::sdl3_keycode::K_KP_4 as SDLK_KP_4;
    pub use crate::sdl3_keycode::K_KP_5 as SDL_K_KP_5;
    pub use crate::sdl3_keycode::K_KP_5 as SDLK_KP_5;
    pub use crate::sdl3_keycode::K_KP_6 as SDL_K_KP_6;
    pub use crate::sdl3_keycode::K_KP_6 as SDLK_KP_6;
    pub use crate::sdl3_keycode::K_KP_7 as SDL_K_KP_7;
    pub use crate::sdl3_keycode::K_KP_7 as SDLK_KP_7;
    pub use crate::sdl3_keycode::K_KP_8 as SDL_K_KP_8;
    pub use crate::sdl3_keycode::K_KP_8 as SDLK_KP_8;
    pub use crate::sdl3_keycode::K_KP_9 as SDL_K_KP_9;
    pub use crate::sdl3_keycode::K_KP_9 as SDLK_KP_9;
    pub use crate::sdl3_keycode::K_KP_A as SDL_K_KP_A;
    pub use crate::sdl3_keycode::K_KP_A as SDLK_KP_A;
    pub use crate::sdl3_keycode::K_KP_AMPERSAND as SDL_K_KP_AMPERSAND;
    pub use crate::sdl3_keycode::K_KP_AMPERSAND as SDLK_KP_AMPERSAND;
    pub use crate::sdl3_keycode::K_KP_AT as SDL_K_KP_AT;
    pub use crate::sdl3_keycode::K_KP_AT as SDLK_KP_AT;
    pub use crate::sdl3_keycode::K_KP_B as SDL_K_KP_B;
    pub use crate::sdl3_keycode::K_KP_B as SDLK_KP_B;
    pub use crate::sdl3_keycode::K_KP_BACKSPACE as SDL_K_KP_BACKSPACE;
    pub use crate::sdl3_keycode::K_KP_BACKSPACE as SDLK_KP_BACKSPACE;
    pub use crate::sdl3_keycode::K_KP_BINARY as SDL_K_KP_BINARY;
    pub use crate::sdl3_keycode::K_KP_BINARY as SDLK_KP_BINARY;
    pub use crate::sdl3_keycode::K_KP_C as SDL_K_KP_C;
    pub use crate::sdl3_keycode::K_KP_C as SDLK_KP_C;
    pub use crate::sdl3_keycode::K_KP_CLEAR as SDL_K_KP_CLEAR;
    pub use crate::sdl3_keycode::K_KP_CLEAR as SDLK_KP_CLEAR;
    pub use crate::sdl3_keycode::K_KP_CLEARENTRY as SDL_K_KP_CLEARENTRY;
    pub use crate::sdl3_keycode::K_KP_CLEARENTRY as SDLK_KP_CLEARENTRY;
    pub use crate::sdl3_keycode::K_KP_COLON as SDL_K_KP_COLON;
    pub use crate::sdl3_keycode::K_KP_COLON as SDLK_KP_COLON;
    pub use crate::sdl3_keycode::K_KP_COMMA as SDL_K_KP_COMMA;
    pub use crate::sdl3_keycode::K_KP_COMMA as SDLK_KP_COMMA;
    pub use crate::sdl3_keycode::K_KP_D as SDL_K_KP_D;
    pub use crate::sdl3_keycode::K_KP_D as SDLK_KP_D;
    pub use crate::sdl3_keycode::K_KP_DBLAMPERSAND as SDL_K_KP_DBLAMPERSAND;
    pub use crate::sdl3_keycode::K_KP_DBLAMPERSAND as SDLK_KP_DBLAMPERSAND;
    pub use crate::sdl3_keycode::K_KP_DBLVERTICALBAR as SDL_K_KP_DBLVERTICALBAR;
    pub use crate::sdl3_keycode::K_KP_DBLVERTICALBAR as SDLK_KP_DBLVERTICALBAR;
    pub use crate::sdl3_keycode::K_KP_DECIMAL as SDL_K_KP_DECIMAL;
    pub use crate::sdl3_keycode::K_KP_DECIMAL as SDLK_KP_DECIMAL;
    pub use crate::sdl3_keycode::K_KP_DIVIDE as SDL_K_KP_DIVIDE;
    pub use crate::sdl3_keycode::K_KP_DIVIDE as SDLK_KP_DIVIDE;
    pub use crate::sdl3_keycode::K_KP_E as SDL_K_KP_E;
    pub use crate::sdl3_keycode::K_KP_E as SDLK_KP_E;
    pub use crate::sdl3_keycode::K_KP_ENTER as SDL_K_KP_ENTER;
    pub use crate::sdl3_keycode::K_KP_ENTER as SDLK_KP_ENTER;
    pub use crate::sdl3_keycode::K_KP_EQUALS as SDL_K_KP_EQUALS;
    pub use crate::sdl3_keycode::K_KP_EQUALS as SDLK_KP_EQUALS;
    pub use crate::sdl3_keycode::K_KP_EQUALSAS400 as SDL_K_KP_EQUALSAS400;
    pub use crate::sdl3_keycode::K_KP_EQUALSAS400 as SDLK_KP_EQUALSAS400;
    pub use crate::sdl3_keycode::K_KP_EXCLAM as SDL_K_KP_EXCLAM;
    pub use crate::sdl3_keycode::K_KP_EXCLAM as SDLK_KP_EXCLAM;
    pub use crate::sdl3_keycode::K_KP_F as SDL_K_KP_F;
    pub use crate::sdl3_keycode::K_KP_F as SDLK_KP_F;
    pub use crate::sdl3_keycode::K_KP_GREATER as SDL_K_KP_GREATER;
    pub use crate::sdl3_keycode::K_KP_GREATER as SDLK_KP_GREATER;
    pub use crate::sdl3_keycode::K_KP_HASH as SDL_K_KP_HASH;
    pub use crate::sdl3_keycode::K_KP_HASH as SDLK_KP_HASH;
    pub use crate::sdl3_keycode::K_KP_HEXADECIMAL as SDL_K_KP_HEXADECIMAL;
    pub use crate::sdl3_keycode::K_KP_HEXADECIMAL as SDLK_KP_HEXADECIMAL;
    pub use crate::sdl3_keycode::K_KP_LEFTBRACE as SDL_K_KP_LEFTBRACE;
    pub use crate::sdl3_keycode::K_KP_LEFTBRACE as SDLK_KP_LEFTBRACE;
    pub use crate::sdl3_keycode::K_KP_LEFTPAREN as SDL_K_KP_LEFTPAREN;
    pub use crate::sdl3_keycode::K_KP_LEFTPAREN as SDLK_KP_LEFTPAREN;
    pub use crate::sdl3_keycode::K_KP_LESS as SDL_K_KP_LESS;
    pub use crate::sdl3_keycode::K_KP_LESS as SDLK_KP_LESS;
    pub use crate::sdl3_keycode::K_KP_MEMADD as SDL_K_KP_MEMADD;
    pub use crate::sdl3_keycode::K_KP_MEMADD as SDLK_KP_MEMADD;
    pub use crate::sdl3_keycode::K_KP_MEMCLEAR as SDL_K_KP_MEMCLEAR;
    pub use crate::sdl3_keycode::K_KP_MEMCLEAR as SDLK_KP_MEMCLEAR;
    pub use crate::sdl3_keycode::K_KP_MEMDIVIDE as SDL_K_KP_MEMDIVIDE;
    pub use crate::sdl3_keycode::K_KP_MEMDIVIDE as SDLK_KP_MEMDIVIDE;
    pub use crate::sdl3_keycode::K_KP_MEMMULTIPLY as SDL_K_KP_MEMMULTIPLY;
    pub use crate::sdl3_keycode::K_KP_MEMMULTIPLY as SDLK_KP_MEMMULTIPLY;
    pub use crate::sdl3_keycode::K_KP_MEMRECALL as SDL_K_KP_MEMRECALL;
    pub use crate::sdl3_keycode::K_KP_MEMRECALL as SDLK_KP_MEMRECALL;
    pub use crate::sdl3_keycode::K_KP_MEMSTORE as SDL_K_KP_MEMSTORE;
    pub use crate::sdl3_keycode::K_KP_MEMSTORE as SDLK_KP_MEMSTORE;
    pub use crate::sdl3_keycode::K_KP_MEMSUBTRACT as SDL_K_KP_MEMSUBTRACT;
    pub use crate::sdl3_keycode::K_KP_MEMSUBTRACT as SDLK_KP_MEMSUBTRACT;
    pub use crate::sdl3_keycode::K_KP_MINUS as SDL_K_KP_MINUS;
    pub use crate::sdl3_keycode::K_KP_MINUS as SDLK_KP_MINUS;
    pub use crate::sdl3_keycode::K_KP_MULTIPLY as SDL_K_KP_MULTIPLY;
    pub use crate::sdl3_keycode::K_KP_MULTIPLY as SDLK_KP_MULTIPLY;
    pub use crate::sdl3_keycode::K_KP_OCTAL as SDL_K_KP_OCTAL;
    pub use crate::sdl3_keycode::K_KP_OCTAL as SDLK_KP_OCTAL;
    pub use crate::sdl3_keycode::K_KP_PERCENT as SDL_K_KP_PERCENT;
    pub use crate::sdl3_keycode::K_KP_PERCENT as SDLK_KP_PERCENT;
    pub use crate::sdl3_keycode::K_KP_PERIOD as SDL_K_KP_PERIOD;
    pub use crate::sdl3_keycode::K_KP_PERIOD as SDLK_KP_PERIOD;
    pub use crate::sdl3_keycode::K_KP_PLUS as SDL_K_KP_PLUS;
    pub use crate::sdl3_keycode::K_KP_PLUS as SDLK_KP_PLUS;
    pub use crate::sdl3_keycode::K_KP_PLUSMINUS as SDL_K_KP_PLUSMINUS;
    pub use crate::sdl3_keycode::K_KP_PLUSMINUS as SDLK_KP_PLUSMINUS;
    pub use crate::sdl3_keycode::K_KP_POWER as SDL_K_KP_POWER;
    pub use crate::sdl3_keycode::K_KP_POWER as SDLK_KP_POWER;
    pub use crate::sdl3_keycode::K_KP_RIGHTBRACE as SDL_K_KP_RIGHTBRACE;
    pub use crate::sdl3_keycode::K_KP_RIGHTBRACE as SDLK_KP_RIGHTBRACE;
    pub use crate::sdl3_keycode::K_KP_RIGHTPAREN as SDL_K_KP_RIGHTPAREN;
    pub use crate::sdl3_keycode::K_KP_RIGHTPAREN as SDLK_KP_RIGHTPAREN;
    pub use crate::sdl3_keycode::K_KP_SPACE as SDL_K_KP_SPACE;
    pub use crate::sdl3_keycode::K_KP_SPACE as SDLK_KP_SPACE;
    pub use crate::sdl3_keycode::K_KP_TAB as SDL_K_KP_TAB;
    pub use crate::sdl3_keycode::K_KP_TAB as SDLK_KP_TAB;
    pub use crate::sdl3_keycode::K_KP_VERTICALBAR as SDL_K_KP_VERTICALBAR;
    pub use crate::sdl3_keycode::K_KP_VERTICALBAR as SDLK_KP_VERTICALBAR;
    pub use crate::sdl3_keycode::K_KP_XOR as SDL_K_KP_XOR;
    pub use crate::sdl3_keycode::K_KP_XOR as SDLK_KP_XOR;
    pub use crate::sdl3_keycode::K_L as SDL_K_L;
    pub use crate::sdl3_keycode::K_L as SDLK_L;
    pub use crate::sdl3_keycode::K_LALT as SDL_K_LALT;
    pub use crate::sdl3_keycode::K_LALT as SDLK_LALT;
    pub use crate::sdl3_keycode::K_LCTRL as SDL_K_LCTRL;
    pub use crate::sdl3_keycode::K_LCTRL as SDLK_LCTRL;
    pub use crate::sdl3_keycode::K_LEFT as SDL_K_LEFT;
    pub use crate::sdl3_keycode::K_LEFT as SDLK_LEFT;
    pub use crate::sdl3_keycode::K_LEFTBRACE as SDL_K_LEFTBRACE;
    pub use crate::sdl3_keycode::K_LEFTBRACE as SDLK_LEFTBRACE;
    pub use crate::sdl3_keycode::K_LEFTBRACKET as SDL_K_LEFTBRACKET;
    pub use crate::sdl3_keycode::K_LEFTBRACKET as SDLK_LEFTBRACKET;
    pub use crate::sdl3_keycode::K_LEFTPAREN as SDL_K_LEFTPAREN;
    pub use crate::sdl3_keycode::K_LEFTPAREN as SDLK_LEFTPAREN;
    pub use crate::sdl3_keycode::K_LEFT_TAB as SDL_K_LEFT_TAB;
    pub use crate::sdl3_keycode::K_LEFT_TAB as SDLK_LEFT_TAB;
    pub use crate::sdl3_keycode::K_LESS as SDL_K_LESS;
    pub use crate::sdl3_keycode::K_LESS as SDLK_LESS;
    pub use crate::sdl3_keycode::K_LEVEL5_SHIFT as SDL_K_LEVEL5_SHIFT;
    pub use crate::sdl3_keycode::K_LEVEL5_SHIFT as SDLK_LEVEL5_SHIFT;
    pub use crate::sdl3_keycode::K_LGUI as SDL_K_LGUI;
    pub use crate::sdl3_keycode::K_LGUI as SDLK_LGUI;
    pub use crate::sdl3_keycode::K_LHYPER as SDL_K_LHYPER;
    pub use crate::sdl3_keycode::K_LHYPER as SDLK_LHYPER;
    pub use crate::sdl3_keycode::K_LMETA as SDL_K_LMETA;
    pub use crate::sdl3_keycode::K_LMETA as SDLK_LMETA;
    pub use crate::sdl3_keycode::K_LSHIFT as SDL_K_LSHIFT;
    pub use crate::sdl3_keycode::K_LSHIFT as SDLK_LSHIFT;
    pub use crate::sdl3_keycode::K_M as SDL_K_M;
    pub use crate::sdl3_keycode::K_M as SDLK_M;
    pub use crate::sdl3_keycode::K_MEDIA_EJECT as SDL_K_MEDIA_EJECT;
    pub use crate::sdl3_keycode::K_MEDIA_EJECT as SDLK_MEDIA_EJECT;
    pub use crate::sdl3_keycode::K_MEDIA_FAST_FORWARD as SDL_K_MEDIA_FAST_FORWARD;
    pub use crate::sdl3_keycode::K_MEDIA_FAST_FORWARD as SDLK_MEDIA_FAST_FORWARD;
    pub use crate::sdl3_keycode::K_MEDIA_NEXT_TRACK as SDL_K_MEDIA_NEXT_TRACK;
    pub use crate::sdl3_keycode::K_MEDIA_NEXT_TRACK as SDLK_MEDIA_NEXT_TRACK;
    pub use crate::sdl3_keycode::K_MEDIA_PAUSE as SDL_K_MEDIA_PAUSE;
    pub use crate::sdl3_keycode::K_MEDIA_PAUSE as SDLK_MEDIA_PAUSE;
    pub use crate::sdl3_keycode::K_MEDIA_PLAY as SDL_K_MEDIA_PLAY;
    pub use crate::sdl3_keycode::K_MEDIA_PLAY as SDLK_MEDIA_PLAY;
    pub use crate::sdl3_keycode::K_MEDIA_PLAY_PAUSE as SDL_K_MEDIA_PLAY_PAUSE;
    pub use crate::sdl3_keycode::K_MEDIA_PLAY_PAUSE as SDLK_MEDIA_PLAY_PAUSE;
    pub use crate::sdl3_keycode::K_MEDIA_PREVIOUS_TRACK as SDL_K_MEDIA_PREVIOUS_TRACK;
    pub use crate::sdl3_keycode::K_MEDIA_PREVIOUS_TRACK as SDLK_MEDIA_PREVIOUS_TRACK;
    pub use crate::sdl3_keycode::K_MEDIA_RECORD as SDL_K_MEDIA_RECORD;
    pub use crate::sdl3_keycode::K_MEDIA_RECORD as SDLK_MEDIA_RECORD;
    pub use crate::sdl3_keycode::K_MEDIA_REWIND as SDL_K_MEDIA_REWIND;
    pub use crate::sdl3_keycode::K_MEDIA_REWIND as SDLK_MEDIA_REWIND;
    pub use crate::sdl3_keycode::K_MEDIA_SELECT as SDL_K_MEDIA_SELECT;
    pub use crate::sdl3_keycode::K_MEDIA_SELECT as SDLK_MEDIA_SELECT;
    pub use crate::sdl3_keycode::K_MEDIA_STOP as SDL_K_MEDIA_STOP;
    pub use crate::sdl3_keycode::K_MEDIA_STOP as SDLK_MEDIA_STOP;
    pub use crate::sdl3_keycode::K_MENU as SDL_K_MENU;
    pub use crate::sdl3_keycode::K_MENU as SDLK_MENU;
    pub use crate::sdl3_keycode::K_MINUS as SDL_K_MINUS;
    pub use crate::sdl3_keycode::K_MINUS as SDLK_MINUS;
    pub use crate::sdl3_keycode::K_MODE as SDL_K_MODE;
    pub use crate::sdl3_keycode::K_MODE as SDLK_MODE;
    pub use crate::sdl3_keycode::K_MULTI_KEY_COMPOSE as SDL_K_MULTI_KEY_COMPOSE;
    pub use crate::sdl3_keycode::K_MULTI_KEY_COMPOSE as SDLK_MULTI_KEY_COMPOSE;
    pub use crate::sdl3_keycode::K_MUTE as SDL_K_MUTE;
    pub use crate::sdl3_keycode::K_MUTE as SDLK_MUTE;
    pub use crate::sdl3_keycode::K_N as SDL_K_N;
    pub use crate::sdl3_keycode::K_N as SDLK_N;
    pub use crate::sdl3_keycode::K_NUMLOCKCLEAR as SDL_K_NUMLOCKCLEAR;
    pub use crate::sdl3_keycode::K_NUMLOCKCLEAR as SDLK_NUMLOCKCLEAR;
    pub use crate::sdl3_keycode::K_O as SDL_K_O;
    pub use crate::sdl3_keycode::K_O as SDLK_O;
    pub use crate::sdl3_keycode::K_OPER as SDL_K_OPER;
    pub use crate::sdl3_keycode::K_OPER as SDLK_OPER;
    pub use crate::sdl3_keycode::K_OUT as SDL_K_OUT;
    pub use crate::sdl3_keycode::K_OUT as SDLK_OUT;
    pub use crate::sdl3_keycode::K_P as SDL_K_P;
    pub use crate::sdl3_keycode::K_P as SDLK_P;
    pub use crate::sdl3_keycode::K_PAGEDOWN as SDL_K_PAGEDOWN;
    pub use crate::sdl3_keycode::K_PAGEDOWN as SDLK_PAGEDOWN;
    pub use crate::sdl3_keycode::K_PAGEUP as SDL_K_PAGEUP;
    pub use crate::sdl3_keycode::K_PAGEUP as SDLK_PAGEUP;
    pub use crate::sdl3_keycode::K_PASTE as SDL_K_PASTE;
    pub use crate::sdl3_keycode::K_PASTE as SDLK_PASTE;
    pub use crate::sdl3_keycode::K_PAUSE as SDL_K_PAUSE;
    pub use crate::sdl3_keycode::K_PAUSE as SDLK_PAUSE;
    pub use crate::sdl3_keycode::K_PERCENT as SDL_K_PERCENT;
    pub use crate::sdl3_keycode::K_PERCENT as SDLK_PERCENT;
    pub use crate::sdl3_keycode::K_PERIOD as SDL_K_PERIOD;
    pub use crate::sdl3_keycode::K_PERIOD as SDLK_PERIOD;
    pub use crate::sdl3_keycode::K_PIPE as SDL_K_PIPE;
    pub use crate::sdl3_keycode::K_PIPE as SDLK_PIPE;
    pub use crate::sdl3_keycode::K_PLUS as SDL_K_PLUS;
    pub use crate::sdl3_keycode::K_PLUS as SDLK_PLUS;
    pub use crate::sdl3_keycode::K_PLUSMINUS as SDL_K_PLUSMINUS;
    pub use crate::sdl3_keycode::K_PLUSMINUS as SDLK_PLUSMINUS;
    pub use crate::sdl3_keycode::K_POWER as SDL_K_POWER;
    pub use crate::sdl3_keycode::K_POWER as SDLK_POWER;
    pub use crate::sdl3_keycode::K_PRINTSCREEN as SDL_K_PRINTSCREEN;
    pub use crate::sdl3_keycode::K_PRINTSCREEN as SDLK_PRINTSCREEN;
    pub use crate::sdl3_keycode::K_PRIOR as SDL_K_PRIOR;
    pub use crate::sdl3_keycode::K_PRIOR as SDLK_PRIOR;
    pub use crate::sdl3_keycode::K_Q as SDL_K_Q;
    pub use crate::sdl3_keycode::K_Q as SDLK_Q;
    pub use crate::sdl3_keycode::K_QUESTION as SDL_K_QUESTION;
    pub use crate::sdl3_keycode::K_QUESTION as SDLK_QUESTION;
    pub use crate::sdl3_keycode::K_R as SDL_K_R;
    pub use crate::sdl3_keycode::K_R as SDLK_R;
    pub use crate::sdl3_keycode::K_RALT as SDL_K_RALT;
    pub use crate::sdl3_keycode::K_RALT as SDLK_RALT;
    pub use crate::sdl3_keycode::K_RCTRL as SDL_K_RCTRL;
    pub use crate::sdl3_keycode::K_RCTRL as SDLK_RCTRL;
    pub use crate::sdl3_keycode::K_RETURN as SDL_K_RETURN;
    pub use crate::sdl3_keycode::K_RETURN as SDLK_RETURN;
    pub use crate::sdl3_keycode::K_RETURN2 as SDL_K_RETURN2;
    pub use crate::sdl3_keycode::K_RETURN2 as SDLK_RETURN2;
    pub use crate::sdl3_keycode::K_RGUI as SDL_K_RGUI;
    pub use crate::sdl3_keycode::K_RGUI as SDLK_RGUI;
    pub use crate::sdl3_keycode::K_RHYPER as SDL_K_RHYPER;
    pub use crate::sdl3_keycode::K_RHYPER as SDLK_RHYPER;
    pub use crate::sdl3_keycode::K_RIGHT as SDL_K_RIGHT;
    pub use crate::sdl3_keycode::K_RIGHT as SDLK_RIGHT;
    pub use crate::sdl3_keycode::K_RIGHTBRACE as SDL_K_RIGHTBRACE;
    pub use crate::sdl3_keycode::K_RIGHTBRACE as SDLK_RIGHTBRACE;
    pub use crate::sdl3_keycode::K_RIGHTBRACKET as SDL_K_RIGHTBRACKET;
    pub use crate::sdl3_keycode::K_RIGHTBRACKET as SDLK_RIGHTBRACKET;
    pub use crate::sdl3_keycode::K_RIGHTPAREN as SDL_K_RIGHTPAREN;
    pub use crate::sdl3_keycode::K_RIGHTPAREN as SDLK_RIGHTPAREN;
    pub use crate::sdl3_keycode::K_RMETA as SDL_K_RMETA;
    pub use crate::sdl3_keycode::K_RMETA as SDLK_RMETA;
    pub use crate::sdl3_keycode::K_RSHIFT as SDL_K_RSHIFT;
    pub use crate::sdl3_keycode::K_RSHIFT as SDLK_RSHIFT;
    pub use crate::sdl3_keycode::K_S as SDL_K_S;
    pub use crate::sdl3_keycode::K_S as SDLK_S;
    pub use crate::sdl3_keycode::K_SCANCODE_MASK as SDL_K_SCANCODE_MASK;
    pub use crate::sdl3_keycode::K_SCANCODE_MASK as SDLK_SCANCODE_MASK;
    pub use crate::sdl3_keycode::K_SCROLLLOCK as SDL_K_SCROLLLOCK;
    pub use crate::sdl3_keycode::K_SCROLLLOCK as SDLK_SCROLLLOCK;
    pub use crate::sdl3_keycode::K_SELECT as SDL_K_SELECT;
    pub use crate::sdl3_keycode::K_SELECT as SDLK_SELECT;
    pub use crate::sdl3_keycode::K_SEMICOLON as SDL_K_SEMICOLON;
    pub use crate::sdl3_keycode::K_SEMICOLON as SDLK_SEMICOLON;
    pub use crate::sdl3_keycode::K_SEPARATOR as SDL_K_SEPARATOR;
    pub use crate::sdl3_keycode::K_SEPARATOR as SDLK_SEPARATOR;
    pub use crate::sdl3_keycode::K_SLASH as SDL_K_SLASH;
    pub use crate::sdl3_keycode::K_SLASH as SDLK_SLASH;
    pub use crate::sdl3_keycode::K_SLEEP as SDL_K_SLEEP;
    pub use crate::sdl3_keycode::K_SLEEP as SDLK_SLEEP;
    pub use crate::sdl3_keycode::K_SOFTLEFT as SDL_K_SOFTLEFT;
    pub use crate::sdl3_keycode::K_SOFTLEFT as SDLK_SOFTLEFT;
    pub use crate::sdl3_keycode::K_SOFTRIGHT as SDL_K_SOFTRIGHT;
    pub use crate::sdl3_keycode::K_SOFTRIGHT as SDLK_SOFTRIGHT;
    pub use crate::sdl3_keycode::K_SPACE as SDL_K_SPACE;
    pub use crate::sdl3_keycode::K_SPACE as SDLK_SPACE;
    pub use crate::sdl3_keycode::K_STOP as SDL_K_STOP;
    pub use crate::sdl3_keycode::K_STOP as SDLK_STOP;
    pub use crate::sdl3_keycode::K_SYSREQ as SDL_K_SYSREQ;
    pub use crate::sdl3_keycode::K_SYSREQ as SDLK_SYSREQ;
    pub use crate::sdl3_keycode::K_T as SDL_K_T;
    pub use crate::sdl3_keycode::K_T as SDLK_T;
    pub use crate::sdl3_keycode::K_TAB as SDL_K_TAB;
    pub use crate::sdl3_keycode::K_TAB as SDLK_TAB;
    pub use crate::sdl3_keycode::K_THOUSANDSSEPARATOR as SDL_K_THOUSANDSSEPARATOR;
    pub use crate::sdl3_keycode::K_THOUSANDSSEPARATOR as SDLK_THOUSANDSSEPARATOR;
    pub use crate::sdl3_keycode::K_TILDE as SDL_K_TILDE;
    pub use crate::sdl3_keycode::K_TILDE as SDLK_TILDE;
    pub use crate::sdl3_keycode::K_U as SDL_K_U;
    pub use crate::sdl3_keycode::K_U as SDLK_U;
    pub use crate::sdl3_keycode::K_UNDERSCORE as SDL_K_UNDERSCORE;
    pub use crate::sdl3_keycode::K_UNDERSCORE as SDLK_UNDERSCORE;
    pub use crate::sdl3_keycode::K_UNDO as SDL_K_UNDO;
    pub use crate::sdl3_keycode::K_UNDO as SDLK_UNDO;
    pub use crate::sdl3_keycode::K_UNKNOWN as SDL_K_UNKNOWN;
    pub use crate::sdl3_keycode::K_UNKNOWN as SDLK_UNKNOWN;
    pub use crate::sdl3_keycode::K_UP as SDL_K_UP;
    pub use crate::sdl3_keycode::K_UP as SDLK_UP;
    pub use crate::sdl3_keycode::K_V as SDL_K_V;
    pub use crate::sdl3_keycode::K_V as SDLK_V;
    pub use crate::sdl3_keycode::K_VOLUMEDOWN as SDL_K_VOLUMEDOWN;
    pub use crate::sdl3_keycode::K_VOLUMEDOWN as SDLK_VOLUMEDOWN;
    pub use crate::sdl3_keycode::K_VOLUMEUP as SDL_K_VOLUMEUP;
    pub use crate::sdl3_keycode::K_VOLUMEUP as SDLK_VOLUMEUP;
    pub use crate::sdl3_keycode::K_W as SDL_K_W;
    pub use crate::sdl3_keycode::K_W as SDLK_W;
    pub use crate::sdl3_keycode::K_WAKE as SDL_K_WAKE;
    pub use crate::sdl3_keycode::K_WAKE as SDLK_WAKE;
    pub use crate::sdl3_keycode::K_X as SDL_K_X;
    pub use crate::sdl3_keycode::K_X as SDLK_X;
    pub use crate::sdl3_keycode::K_Y as SDL_K_Y;
    pub use crate::sdl3_keycode::K_Y as SDLK_Y;
    pub use crate::sdl3_keycode::K_Z as SDL_K_Z;
    pub use crate::sdl3_keycode::K_Z as SDLK_Z;
    pub use crate::sdl3_keycode::SCANCODE_TO_KEYCODE as SDL_SCANCODE_TO_KEYCODE;
    pub use crate::sdl3_keycode::*;
}

pub mod system {
    pub use crate::sdl3_system::iOSAnimationCallback as SDL_iOSAnimationCallback;
    pub use crate::sdl3_system::AndroidExternalStorageFlag as SDL_AndroidExternalStorageFlag;
    pub use crate::sdl3_system::AndroidExternalStorageFlags as SDL_AndroidExternalStorageFlags;
    pub use crate::sdl3_system::GetAndroidActivity as SDL_GetAndroidActivity;
    pub use crate::sdl3_system::GetAndroidCachePath as SDL_GetAndroidCachePath;
    pub use crate::sdl3_system::GetAndroidExternalStoragePath as SDL_GetAndroidExternalStoragePath;
    pub use crate::sdl3_system::GetAndroidExternalStorageState as SDL_GetAndroidExternalStorageState;
    pub use crate::sdl3_system::GetAndroidInternalStoragePath as SDL_GetAndroidInternalStoragePath;
    pub use crate::sdl3_system::GetAndroidJNIEnv as SDL_GetAndroidJNIEnv;
    pub use crate::sdl3_system::GetAndroidSDKVersion as SDL_GetAndroidSDKVersion;
    pub use crate::sdl3_system::GetDXGIOutputInfo as SDL_GetDXGIOutputInfo;
    pub use crate::sdl3_system::GetDirect3D9AdapterIndex as SDL_GetDirect3D9AdapterIndex;
    pub use crate::sdl3_system::GetGDKDefaultUser as SDL_GetGDKDefaultUser;
    pub use crate::sdl3_system::GetGDKTaskQueue as SDL_GetGDKTaskQueue;
    pub use crate::sdl3_system::GetSandbox as SDL_GetSandbox;
    pub use crate::sdl3_system::IsChromebook as SDL_IsChromebook;
    pub use crate::sdl3_system::IsDeXMode as SDL_IsDeXMode;
    pub use crate::sdl3_system::IsTV as SDL_IsTV;
    pub use crate::sdl3_system::IsTablet as SDL_IsTablet;
    pub use crate::sdl3_system::OnApplicationDidChangeStatusBarOrientation as SDL_OnApplicationDidChangeStatusBarOrientation;
    pub use crate::sdl3_system::OnApplicationDidEnterBackground as SDL_OnApplicationDidEnterBackground;
    pub use crate::sdl3_system::OnApplicationDidEnterForeground as SDL_OnApplicationDidEnterForeground;
    pub use crate::sdl3_system::OnApplicationDidReceiveMemoryWarning as SDL_OnApplicationDidReceiveMemoryWarning;
    pub use crate::sdl3_system::OnApplicationWillEnterBackground as SDL_OnApplicationWillEnterBackground;
    pub use crate::sdl3_system::OnApplicationWillEnterForeground as SDL_OnApplicationWillEnterForeground;
    pub use crate::sdl3_system::OnApplicationWillTerminate as SDL_OnApplicationWillTerminate;
    pub use crate::sdl3_system::RequestAndroidPermission as SDL_RequestAndroidPermission;
    pub use crate::sdl3_system::RequestAndroidPermissionCallback as SDL_RequestAndroidPermissionCallback;
    pub use crate::sdl3_system::Sandbox as SDL_Sandbox;
    pub use crate::sdl3_system::SendAndroidBackButton as SDL_SendAndroidBackButton;
    pub use crate::sdl3_system::SendAndroidMessage as SDL_SendAndroidMessage;
    pub use crate::sdl3_system::SetLinuxThreadPriority as SDL_SetLinuxThreadPriority;
    pub use crate::sdl3_system::SetLinuxThreadPriorityAndPolicy as SDL_SetLinuxThreadPriorityAndPolicy;
    pub use crate::sdl3_system::SetWindowsMessageHook as SDL_SetWindowsMessageHook;
    pub use crate::sdl3_system::SetX11EventHook as SDL_SetX11EventHook;
    pub use crate::sdl3_system::SetiOSAnimationCallback as SDL_SetiOSAnimationCallback;
    pub use crate::sdl3_system::SetiOSEventPump as SDL_SetiOSEventPump;
    pub use crate::sdl3_system::ShowAndroidToast as SDL_ShowAndroidToast;
    pub use crate::sdl3_system::WindowsMessageHook as SDL_WindowsMessageHook;
    pub use crate::sdl3_system::X11EventHook as SDL_X11EventHook;
    pub use crate::sdl3_system::XTaskQueueHandle as SDL_XTaskQueueHandle;
    pub use crate::sdl3_system::XUserHandle as SDL_XUserHandle;
    pub use crate::sdl3_system::*;
}

pub mod platform {
    pub use crate::sdl3_platform::GetPlatform as SDL_GetPlatform;
    pub use crate::sdl3_platform::*;
}

pub mod hints {
    pub use crate::sdl3_hints::AddHintCallback as SDL_AddHintCallback;
    pub use crate::sdl3_hints::GetHint as SDL_GetHint;
    pub use crate::sdl3_hints::GetHintBoolean as SDL_GetHintBoolean;
    pub use crate::sdl3_hints::HintCallback as SDL_HintCallback;
    pub use crate::sdl3_hints::HintPriority as SDL_HintPriority;
    pub use crate::sdl3_hints::RemoveHintCallback as SDL_RemoveHintCallback;
    pub use crate::sdl3_hints::ResetHint as SDL_ResetHint;
    pub use crate::sdl3_hints::ResetHints as SDL_ResetHints;
    pub use crate::sdl3_hints::SetHint as SDL_SetHint;
    pub use crate::sdl3_hints::SetHintWithPriority as SDL_SetHintWithPriority;
    pub use crate::sdl3_hints::HINT_ALLOW_ALT_TAB_WHILE_GRABBED as SDL_HINT_ALLOW_ALT_TAB_WHILE_GRABBED;
    pub use crate::sdl3_hints::HINT_ANDROID_AAUDIO_INPUT_PRESET as SDL_HINT_ANDROID_AAUDIO_INPUT_PRESET;
    pub use crate::sdl3_hints::HINT_ANDROID_ALLOW_RECREATE_ACTIVITY as SDL_HINT_ANDROID_ALLOW_RECREATE_ACTIVITY;
    pub use crate::sdl3_hints::HINT_ANDROID_BLOCK_ON_PAUSE as SDL_HINT_ANDROID_BLOCK_ON_PAUSE;
    pub use crate::sdl3_hints::HINT_ANDROID_LOW_LATENCY_AUDIO as SDL_HINT_ANDROID_LOW_LATENCY_AUDIO;
    pub use crate::sdl3_hints::HINT_ANDROID_TRAP_BACK_BUTTON as SDL_HINT_ANDROID_TRAP_BACK_BUTTON;
    pub use crate::sdl3_hints::HINT_APPLE_TV_CONTROLLER_UI_EVENTS as SDL_HINT_APPLE_TV_CONTROLLER_UI_EVENTS;
    pub use crate::sdl3_hints::HINT_APPLE_TV_REMOTE_ALLOW_ROTATION as SDL_HINT_APPLE_TV_REMOTE_ALLOW_ROTATION;
    pub use crate::sdl3_hints::HINT_APP_ID as SDL_HINT_APP_ID;
    pub use crate::sdl3_hints::HINT_APP_NAME as SDL_HINT_APP_NAME;
    pub use crate::sdl3_hints::HINT_ASSERT as SDL_HINT_ASSERT;
    pub use crate::sdl3_hints::HINT_AUDIO_ALSA_DEFAULT_DEVICE as SDL_HINT_AUDIO_ALSA_DEFAULT_DEVICE;
    pub use crate::sdl3_hints::HINT_AUDIO_ALSA_DEFAULT_PLAYBACK_DEVICE as SDL_HINT_AUDIO_ALSA_DEFAULT_PLAYBACK_DEVICE;
    pub use crate::sdl3_hints::HINT_AUDIO_ALSA_DEFAULT_RECORDING_DEVICE as SDL_HINT_AUDIO_ALSA_DEFAULT_RECORDING_DEVICE;
    pub use crate::sdl3_hints::HINT_AUDIO_CATEGORY as SDL_HINT_AUDIO_CATEGORY;
    pub use crate::sdl3_hints::HINT_AUDIO_CHANNELS as SDL_HINT_AUDIO_CHANNELS;
    pub use crate::sdl3_hints::HINT_AUDIO_DEVICE_APP_ICON_NAME as SDL_HINT_AUDIO_DEVICE_APP_ICON_NAME;
    pub use crate::sdl3_hints::HINT_AUDIO_DEVICE_RAW_STREAM as SDL_HINT_AUDIO_DEVICE_RAW_STREAM;
    pub use crate::sdl3_hints::HINT_AUDIO_DEVICE_SAMPLE_FRAMES as SDL_HINT_AUDIO_DEVICE_SAMPLE_FRAMES;
    pub use crate::sdl3_hints::HINT_AUDIO_DEVICE_STREAM_NAME as SDL_HINT_AUDIO_DEVICE_STREAM_NAME;
    pub use crate::sdl3_hints::HINT_AUDIO_DEVICE_STREAM_ROLE as SDL_HINT_AUDIO_DEVICE_STREAM_ROLE;
    pub use crate::sdl3_hints::HINT_AUDIO_DISK_INPUT_FILE as SDL_HINT_AUDIO_DISK_INPUT_FILE;
    pub use crate::sdl3_hints::HINT_AUDIO_DISK_OUTPUT_FILE as SDL_HINT_AUDIO_DISK_OUTPUT_FILE;
    pub use crate::sdl3_hints::HINT_AUDIO_DISK_TIMESCALE as SDL_HINT_AUDIO_DISK_TIMESCALE;
    pub use crate::sdl3_hints::HINT_AUDIO_DRIVER as SDL_HINT_AUDIO_DRIVER;
    pub use crate::sdl3_hints::HINT_AUDIO_DUMMY_TIMESCALE as SDL_HINT_AUDIO_DUMMY_TIMESCALE;
    pub use crate::sdl3_hints::HINT_AUDIO_FORMAT as SDL_HINT_AUDIO_FORMAT;
    pub use crate::sdl3_hints::HINT_AUDIO_FREQUENCY as SDL_HINT_AUDIO_FREQUENCY;
    pub use crate::sdl3_hints::HINT_AUDIO_INCLUDE_MONITORS as SDL_HINT_AUDIO_INCLUDE_MONITORS;
    pub use crate::sdl3_hints::HINT_AUTO_UPDATE_JOYSTICKS as SDL_HINT_AUTO_UPDATE_JOYSTICKS;
    pub use crate::sdl3_hints::HINT_AUTO_UPDATE_SENSORS as SDL_HINT_AUTO_UPDATE_SENSORS;
    pub use crate::sdl3_hints::HINT_BMP_SAVE_LEGACY_FORMAT as SDL_HINT_BMP_SAVE_LEGACY_FORMAT;
    pub use crate::sdl3_hints::HINT_CAMERA_DRIVER as SDL_HINT_CAMERA_DRIVER;
    pub use crate::sdl3_hints::HINT_CPU_FEATURE_MASK as SDL_HINT_CPU_FEATURE_MASK;
    pub use crate::sdl3_hints::HINT_DISPLAY_USABLE_BOUNDS as SDL_HINT_DISPLAY_USABLE_BOUNDS;
    pub use crate::sdl3_hints::HINT_EGL_LIBRARY as SDL_HINT_EGL_LIBRARY;
    pub use crate::sdl3_hints::HINT_EMSCRIPTEN_ASYNCIFY as SDL_HINT_EMSCRIPTEN_ASYNCIFY;
    pub use crate::sdl3_hints::HINT_EMSCRIPTEN_CANVAS_SELECTOR as SDL_HINT_EMSCRIPTEN_CANVAS_SELECTOR;
    pub use crate::sdl3_hints::HINT_EMSCRIPTEN_KEYBOARD_ELEMENT as SDL_HINT_EMSCRIPTEN_KEYBOARD_ELEMENT;
    pub use crate::sdl3_hints::HINT_ENABLE_SCREEN_KEYBOARD as SDL_HINT_ENABLE_SCREEN_KEYBOARD;
    pub use crate::sdl3_hints::HINT_ENABLE_STEAM_SCREEN_KEYBOARD as SDL_HINT_ENABLE_STEAM_SCREEN_KEYBOARD;
    pub use crate::sdl3_hints::HINT_EVDEV_DEVICES as SDL_HINT_EVDEV_DEVICES;
    pub use crate::sdl3_hints::HINT_EVENT_LOGGING as SDL_HINT_EVENT_LOGGING;
    pub use crate::sdl3_hints::HINT_FILE_DIALOG_DRIVER as SDL_HINT_FILE_DIALOG_DRIVER;
    pub use crate::sdl3_hints::HINT_FORCE_RAISEWINDOW as SDL_HINT_FORCE_RAISEWINDOW;
    pub use crate::sdl3_hints::HINT_FRAMEBUFFER_ACCELERATION as SDL_HINT_FRAMEBUFFER_ACCELERATION;
    pub use crate::sdl3_hints::HINT_GAMECONTROLLERCONFIG as SDL_HINT_GAMECONTROLLERCONFIG;
    pub use crate::sdl3_hints::HINT_GAMECONTROLLERCONFIG_FILE as SDL_HINT_GAMECONTROLLERCONFIG_FILE;
    pub use crate::sdl3_hints::HINT_GAMECONTROLLERTYPE as SDL_HINT_GAMECONTROLLERTYPE;
    pub use crate::sdl3_hints::HINT_GAMECONTROLLER_IGNORE_DEVICES as SDL_HINT_GAMECONTROLLER_IGNORE_DEVICES;
    pub use crate::sdl3_hints::HINT_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT as SDL_HINT_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT;
    pub use crate::sdl3_hints::HINT_GAMECONTROLLER_SENSOR_FUSION as SDL_HINT_GAMECONTROLLER_SENSOR_FUSION;
    pub use crate::sdl3_hints::HINT_GDK_TEXTINPUT_DEFAULT_TEXT as SDL_HINT_GDK_TEXTINPUT_DEFAULT_TEXT;
    pub use crate::sdl3_hints::HINT_GDK_TEXTINPUT_DESCRIPTION as SDL_HINT_GDK_TEXTINPUT_DESCRIPTION;
    pub use crate::sdl3_hints::HINT_GDK_TEXTINPUT_MAX_LENGTH as SDL_HINT_GDK_TEXTINPUT_MAX_LENGTH;
    pub use crate::sdl3_hints::HINT_GDK_TEXTINPUT_SCOPE as SDL_HINT_GDK_TEXTINPUT_SCOPE;
    pub use crate::sdl3_hints::HINT_GDK_TEXTINPUT_TITLE as SDL_HINT_GDK_TEXTINPUT_TITLE;
    pub use crate::sdl3_hints::HINT_GPU_DRIVER as SDL_HINT_GPU_DRIVER;
    pub use crate::sdl3_hints::HINT_HIDAPI_ENUMERATE_ONLY_CONTROLLERS as SDL_HINT_HIDAPI_ENUMERATE_ONLY_CONTROLLERS;
    pub use crate::sdl3_hints::HINT_HIDAPI_IGNORE_DEVICES as SDL_HINT_HIDAPI_IGNORE_DEVICES;
    pub use crate::sdl3_hints::HINT_HIDAPI_LIBUSB as SDL_HINT_HIDAPI_LIBUSB;
    pub use crate::sdl3_hints::HINT_HIDAPI_LIBUSB_GAMECUBE as SDL_HINT_HIDAPI_LIBUSB_GAMECUBE;
    pub use crate::sdl3_hints::HINT_HIDAPI_LIBUSB_WHITELIST as SDL_HINT_HIDAPI_LIBUSB_WHITELIST;
    pub use crate::sdl3_hints::HINT_HIDAPI_UDEV as SDL_HINT_HIDAPI_UDEV;
    pub use crate::sdl3_hints::HINT_IME_IMPLEMENTED_UI as SDL_HINT_IME_IMPLEMENTED_UI;
    pub use crate::sdl3_hints::HINT_INVALID_PARAM_CHECKS as SDL_HINT_INVALID_PARAM_CHECKS;
    pub use crate::sdl3_hints::HINT_IOS_HIDE_HOME_INDICATOR as SDL_HINT_IOS_HIDE_HOME_INDICATOR;
    pub use crate::sdl3_hints::HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS as SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS;
    pub use crate::sdl3_hints::HINT_JOYSTICK_ARCADESTICK_DEVICES as SDL_HINT_JOYSTICK_ARCADESTICK_DEVICES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_ARCADESTICK_DEVICES_EXCLUDED as SDL_HINT_JOYSTICK_ARCADESTICK_DEVICES_EXCLUDED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_BLACKLIST_DEVICES as SDL_HINT_JOYSTICK_BLACKLIST_DEVICES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_BLACKLIST_DEVICES_EXCLUDED as SDL_HINT_JOYSTICK_BLACKLIST_DEVICES_EXCLUDED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_DEVICE as SDL_HINT_JOYSTICK_DEVICE;
    pub use crate::sdl3_hints::HINT_JOYSTICK_DIRECTINPUT as SDL_HINT_JOYSTICK_DIRECTINPUT;
    pub use crate::sdl3_hints::HINT_JOYSTICK_ENHANCED_REPORTS as SDL_HINT_JOYSTICK_ENHANCED_REPORTS;
    pub use crate::sdl3_hints::HINT_JOYSTICK_FLIGHTSTICK_DEVICES as SDL_HINT_JOYSTICK_FLIGHTSTICK_DEVICES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_FLIGHTSTICK_DEVICES_EXCLUDED as SDL_HINT_JOYSTICK_FLIGHTSTICK_DEVICES_EXCLUDED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_GAMECUBE_DEVICES as SDL_HINT_JOYSTICK_GAMECUBE_DEVICES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_GAMECUBE_DEVICES_EXCLUDED as SDL_HINT_JOYSTICK_GAMECUBE_DEVICES_EXCLUDED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_GAMEINPUT as SDL_HINT_JOYSTICK_GAMEINPUT;
    pub use crate::sdl3_hints::HINT_JOYSTICK_GAMEINPUT_RAW as SDL_HINT_JOYSTICK_GAMEINPUT_RAW;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HAPTIC_AXES as SDL_HINT_JOYSTICK_HAPTIC_AXES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI as SDL_HINT_JOYSTICK_HIDAPI;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_8BITDO as SDL_HINT_JOYSTICK_HIDAPI_8BITDO;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_COMBINE_JOY_CONS as SDL_HINT_JOYSTICK_HIDAPI_COMBINE_JOY_CONS;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_FLYDIGI as SDL_HINT_JOYSTICK_HIDAPI_FLYDIGI;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_GAMECUBE as SDL_HINT_JOYSTICK_HIDAPI_GAMECUBE;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_GAMECUBE_RUMBLE_BRAKE as SDL_HINT_JOYSTICK_HIDAPI_GAMECUBE_RUMBLE_BRAKE;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_GIP as SDL_HINT_JOYSTICK_HIDAPI_GIP;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_GIP_RESET_FOR_METADATA as SDL_HINT_JOYSTICK_HIDAPI_GIP_RESET_FOR_METADATA;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_JOYCON_HOME_LED as SDL_HINT_JOYSTICK_HIDAPI_JOYCON_HOME_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_JOY_CONS as SDL_HINT_JOYSTICK_HIDAPI_JOY_CONS;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_LG4FF as SDL_HINT_JOYSTICK_HIDAPI_LG4FF;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_LUNA as SDL_HINT_JOYSTICK_HIDAPI_LUNA;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_NINTENDO_CLASSIC as SDL_HINT_JOYSTICK_HIDAPI_NINTENDO_CLASSIC;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_PS3 as SDL_HINT_JOYSTICK_HIDAPI_PS3;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_PS3_SIXAXIS_DRIVER as SDL_HINT_JOYSTICK_HIDAPI_PS3_SIXAXIS_DRIVER;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_PS4 as SDL_HINT_JOYSTICK_HIDAPI_PS4;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_PS4_REPORT_INTERVAL as SDL_HINT_JOYSTICK_HIDAPI_PS4_REPORT_INTERVAL;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_PS5 as SDL_HINT_JOYSTICK_HIDAPI_PS5;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_PS5_PLAYER_LED as SDL_HINT_JOYSTICK_HIDAPI_PS5_PLAYER_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_SHIELD as SDL_HINT_JOYSTICK_HIDAPI_SHIELD;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_SINPUT as SDL_HINT_JOYSTICK_HIDAPI_SINPUT;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_STADIA as SDL_HINT_JOYSTICK_HIDAPI_STADIA;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_STEAM as SDL_HINT_JOYSTICK_HIDAPI_STEAM;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_STEAMDECK as SDL_HINT_JOYSTICK_HIDAPI_STEAMDECK;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_STEAM_HOME_LED as SDL_HINT_JOYSTICK_HIDAPI_STEAM_HOME_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_STEAM_HORI as SDL_HINT_JOYSTICK_HIDAPI_STEAM_HORI;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_SWITCH as SDL_HINT_JOYSTICK_HIDAPI_SWITCH;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_SWITCH2 as SDL_HINT_JOYSTICK_HIDAPI_SWITCH2;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_SWITCH_HOME_LED as SDL_HINT_JOYSTICK_HIDAPI_SWITCH_HOME_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_SWITCH_PLAYER_LED as SDL_HINT_JOYSTICK_HIDAPI_SWITCH_PLAYER_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_VERTICAL_JOY_CONS as SDL_HINT_JOYSTICK_HIDAPI_VERTICAL_JOY_CONS;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_WII as SDL_HINT_JOYSTICK_HIDAPI_WII;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_WII_PLAYER_LED as SDL_HINT_JOYSTICK_HIDAPI_WII_PLAYER_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_XBOX as SDL_HINT_JOYSTICK_HIDAPI_XBOX;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_XBOX_360 as SDL_HINT_JOYSTICK_HIDAPI_XBOX_360;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_XBOX_360_PLAYER_LED as SDL_HINT_JOYSTICK_HIDAPI_XBOX_360_PLAYER_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_XBOX_360_WIRELESS as SDL_HINT_JOYSTICK_HIDAPI_XBOX_360_WIRELESS;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_XBOX_ONE as SDL_HINT_JOYSTICK_HIDAPI_XBOX_ONE;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_XBOX_ONE_HOME_LED as SDL_HINT_JOYSTICK_HIDAPI_XBOX_ONE_HOME_LED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_HIDAPI_ZUIKI as SDL_HINT_JOYSTICK_HIDAPI_ZUIKI;
    pub use crate::sdl3_hints::HINT_JOYSTICK_IOKIT as SDL_HINT_JOYSTICK_IOKIT;
    pub use crate::sdl3_hints::HINT_JOYSTICK_LINUX_CLASSIC as SDL_HINT_JOYSTICK_LINUX_CLASSIC;
    pub use crate::sdl3_hints::HINT_JOYSTICK_LINUX_DEADZONES as SDL_HINT_JOYSTICK_LINUX_DEADZONES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_LINUX_DIGITAL_HATS as SDL_HINT_JOYSTICK_LINUX_DIGITAL_HATS;
    pub use crate::sdl3_hints::HINT_JOYSTICK_LINUX_HAT_DEADZONES as SDL_HINT_JOYSTICK_LINUX_HAT_DEADZONES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_MFI as SDL_HINT_JOYSTICK_MFI;
    pub use crate::sdl3_hints::HINT_JOYSTICK_RAWINPUT as SDL_HINT_JOYSTICK_RAWINPUT;
    pub use crate::sdl3_hints::HINT_JOYSTICK_RAWINPUT_CORRELATE_XINPUT as SDL_HINT_JOYSTICK_RAWINPUT_CORRELATE_XINPUT;
    pub use crate::sdl3_hints::HINT_JOYSTICK_ROG_CHAKRAM as SDL_HINT_JOYSTICK_ROG_CHAKRAM;
    pub use crate::sdl3_hints::HINT_JOYSTICK_THREAD as SDL_HINT_JOYSTICK_THREAD;
    pub use crate::sdl3_hints::HINT_JOYSTICK_THROTTLE_DEVICES as SDL_HINT_JOYSTICK_THROTTLE_DEVICES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_THROTTLE_DEVICES_EXCLUDED as SDL_HINT_JOYSTICK_THROTTLE_DEVICES_EXCLUDED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_WGI as SDL_HINT_JOYSTICK_WGI;
    pub use crate::sdl3_hints::HINT_JOYSTICK_WHEEL_DEVICES as SDL_HINT_JOYSTICK_WHEEL_DEVICES;
    pub use crate::sdl3_hints::HINT_JOYSTICK_WHEEL_DEVICES_EXCLUDED as SDL_HINT_JOYSTICK_WHEEL_DEVICES_EXCLUDED;
    pub use crate::sdl3_hints::HINT_JOYSTICK_ZERO_CENTERED_DEVICES as SDL_HINT_JOYSTICK_ZERO_CENTERED_DEVICES;
    pub use crate::sdl3_hints::HINT_KEYCODE_OPTIONS as SDL_HINT_KEYCODE_OPTIONS;
    pub use crate::sdl3_hints::HINT_KMSDRM_ATOMIC as SDL_HINT_KMSDRM_ATOMIC;
    pub use crate::sdl3_hints::HINT_KMSDRM_DEVICE_INDEX as SDL_HINT_KMSDRM_DEVICE_INDEX;
    pub use crate::sdl3_hints::HINT_KMSDRM_REQUIRE_DRM_MASTER as SDL_HINT_KMSDRM_REQUIRE_DRM_MASTER;
    pub use crate::sdl3_hints::HINT_LOGGING as SDL_HINT_LOGGING;
    pub use crate::sdl3_hints::HINT_MAC_BACKGROUND_APP as SDL_HINT_MAC_BACKGROUND_APP;
    pub use crate::sdl3_hints::HINT_MAC_CTRL_CLICK_EMULATE_RIGHT_CLICK as SDL_HINT_MAC_CTRL_CLICK_EMULATE_RIGHT_CLICK;
    pub use crate::sdl3_hints::HINT_MAC_OPENGL_ASYNC_DISPATCH as SDL_HINT_MAC_OPENGL_ASYNC_DISPATCH;
    pub use crate::sdl3_hints::HINT_MAC_OPTION_AS_ALT as SDL_HINT_MAC_OPTION_AS_ALT;
    pub use crate::sdl3_hints::HINT_MAC_PRESS_AND_HOLD as SDL_HINT_MAC_PRESS_AND_HOLD;
    pub use crate::sdl3_hints::HINT_MAC_SCROLL_MOMENTUM as SDL_HINT_MAC_SCROLL_MOMENTUM;
    pub use crate::sdl3_hints::HINT_MAIN_CALLBACK_RATE as SDL_HINT_MAIN_CALLBACK_RATE;
    pub use crate::sdl3_hints::HINT_MOUSE_AUTO_CAPTURE as SDL_HINT_MOUSE_AUTO_CAPTURE;
    pub use crate::sdl3_hints::HINT_MOUSE_DEFAULT_SYSTEM_CURSOR as SDL_HINT_MOUSE_DEFAULT_SYSTEM_CURSOR;
    pub use crate::sdl3_hints::HINT_MOUSE_DOUBLE_CLICK_RADIUS as SDL_HINT_MOUSE_DOUBLE_CLICK_RADIUS;
    pub use crate::sdl3_hints::HINT_MOUSE_DOUBLE_CLICK_TIME as SDL_HINT_MOUSE_DOUBLE_CLICK_TIME;
    pub use crate::sdl3_hints::HINT_MOUSE_DPI_SCALE_CURSORS as SDL_HINT_MOUSE_DPI_SCALE_CURSORS;
    pub use crate::sdl3_hints::HINT_MOUSE_EMULATE_WARP_WITH_RELATIVE as SDL_HINT_MOUSE_EMULATE_WARP_WITH_RELATIVE;
    pub use crate::sdl3_hints::HINT_MOUSE_FOCUS_CLICKTHROUGH as SDL_HINT_MOUSE_FOCUS_CLICKTHROUGH;
    pub use crate::sdl3_hints::HINT_MOUSE_NORMAL_SPEED_SCALE as SDL_HINT_MOUSE_NORMAL_SPEED_SCALE;
    pub use crate::sdl3_hints::HINT_MOUSE_RELATIVE_CURSOR_VISIBLE as SDL_HINT_MOUSE_RELATIVE_CURSOR_VISIBLE;
    pub use crate::sdl3_hints::HINT_MOUSE_RELATIVE_MODE_CENTER as SDL_HINT_MOUSE_RELATIVE_MODE_CENTER;
    pub use crate::sdl3_hints::HINT_MOUSE_RELATIVE_SPEED_SCALE as SDL_HINT_MOUSE_RELATIVE_SPEED_SCALE;
    pub use crate::sdl3_hints::HINT_MOUSE_RELATIVE_SYSTEM_SCALE as SDL_HINT_MOUSE_RELATIVE_SYSTEM_SCALE;
    pub use crate::sdl3_hints::HINT_MOUSE_RELATIVE_WARP_MOTION as SDL_HINT_MOUSE_RELATIVE_WARP_MOTION;
    pub use crate::sdl3_hints::HINT_MOUSE_TOUCH_EVENTS as SDL_HINT_MOUSE_TOUCH_EVENTS;
    pub use crate::sdl3_hints::HINT_MUTE_CONSOLE_KEYBOARD as SDL_HINT_MUTE_CONSOLE_KEYBOARD;
    pub use crate::sdl3_hints::HINT_NO_SIGNAL_HANDLERS as SDL_HINT_NO_SIGNAL_HANDLERS;
    pub use crate::sdl3_hints::HINT_OPENGL_ES_DRIVER as SDL_HINT_OPENGL_ES_DRIVER;
    pub use crate::sdl3_hints::HINT_OPENGL_FORCE_SRGB_FRAMEBUFFER as SDL_HINT_OPENGL_FORCE_SRGB_FRAMEBUFFER;
    pub use crate::sdl3_hints::HINT_OPENGL_LIBRARY as SDL_HINT_OPENGL_LIBRARY;
    pub use crate::sdl3_hints::HINT_OPENVR_LIBRARY as SDL_HINT_OPENVR_LIBRARY;
    pub use crate::sdl3_hints::HINT_ORIENTATIONS as SDL_HINT_ORIENTATIONS;
    pub use crate::sdl3_hints::HINT_PEN_MOUSE_EVENTS as SDL_HINT_PEN_MOUSE_EVENTS;
    pub use crate::sdl3_hints::HINT_PEN_TOUCH_EVENTS as SDL_HINT_PEN_TOUCH_EVENTS;
    pub use crate::sdl3_hints::HINT_POLL_SENTINEL as SDL_HINT_POLL_SENTINEL;
    pub use crate::sdl3_hints::HINT_PREFERRED_LOCALES as SDL_HINT_PREFERRED_LOCALES;
    pub use crate::sdl3_hints::HINT_PS2_GS_COLOR_DEPTH as SDL_HINT_PS2_GS_COLOR_DEPTH;
    pub use crate::sdl3_hints::HINT_PS2_GS_HEIGHT as SDL_HINT_PS2_GS_HEIGHT;
    pub use crate::sdl3_hints::HINT_PS2_GS_MODE as SDL_HINT_PS2_GS_MODE;
    pub use crate::sdl3_hints::HINT_PS2_GS_PROGRESSIVE as SDL_HINT_PS2_GS_PROGRESSIVE;
    pub use crate::sdl3_hints::HINT_PS2_GS_WIDTH as SDL_HINT_PS2_GS_WIDTH;
    pub use crate::sdl3_hints::HINT_QUIT_ON_LAST_WINDOW_CLOSE as SDL_HINT_QUIT_ON_LAST_WINDOW_CLOSE;
    pub use crate::sdl3_hints::HINT_RENDER_DIRECT3D11_DEBUG as SDL_HINT_RENDER_DIRECT3D11_DEBUG;
    pub use crate::sdl3_hints::HINT_RENDER_DIRECT3D11_WARP as SDL_HINT_RENDER_DIRECT3D11_WARP;
    pub use crate::sdl3_hints::HINT_RENDER_DIRECT3D_THREADSAFE as SDL_HINT_RENDER_DIRECT3D_THREADSAFE;
    pub use crate::sdl3_hints::HINT_RENDER_DRIVER as SDL_HINT_RENDER_DRIVER;
    pub use crate::sdl3_hints::HINT_RENDER_GPU_DEBUG as SDL_HINT_RENDER_GPU_DEBUG;
    pub use crate::sdl3_hints::HINT_RENDER_GPU_LOW_POWER as SDL_HINT_RENDER_GPU_LOW_POWER;
    pub use crate::sdl3_hints::HINT_RENDER_LINE_METHOD as SDL_HINT_RENDER_LINE_METHOD;
    pub use crate::sdl3_hints::HINT_RENDER_METAL_PREFER_LOW_POWER_DEVICE as SDL_HINT_RENDER_METAL_PREFER_LOW_POWER_DEVICE;
    pub use crate::sdl3_hints::HINT_RENDER_VSYNC as SDL_HINT_RENDER_VSYNC;
    pub use crate::sdl3_hints::HINT_RENDER_VULKAN_DEBUG as SDL_HINT_RENDER_VULKAN_DEBUG;
    pub use crate::sdl3_hints::HINT_RETURN_KEY_HIDES_IME as SDL_HINT_RETURN_KEY_HIDES_IME;
    pub use crate::sdl3_hints::HINT_ROG_GAMEPAD_MICE as SDL_HINT_ROG_GAMEPAD_MICE;
    pub use crate::sdl3_hints::HINT_ROG_GAMEPAD_MICE_EXCLUDED as SDL_HINT_ROG_GAMEPAD_MICE_EXCLUDED;
    pub use crate::sdl3_hints::HINT_RPI_VIDEO_LAYER as SDL_HINT_RPI_VIDEO_LAYER;
    pub use crate::sdl3_hints::HINT_SCREENSAVER_INHIBIT_ACTIVITY_NAME as SDL_HINT_SCREENSAVER_INHIBIT_ACTIVITY_NAME;
    pub use crate::sdl3_hints::HINT_SHUTDOWN_DBUS_ON_QUIT as SDL_HINT_SHUTDOWN_DBUS_ON_QUIT;
    pub use crate::sdl3_hints::HINT_STORAGE_TITLE_DRIVER as SDL_HINT_STORAGE_TITLE_DRIVER;
    pub use crate::sdl3_hints::HINT_STORAGE_USER_DRIVER as SDL_HINT_STORAGE_USER_DRIVER;
    pub use crate::sdl3_hints::HINT_THREAD_FORCE_REALTIME_TIME_CRITICAL as SDL_HINT_THREAD_FORCE_REALTIME_TIME_CRITICAL;
    pub use crate::sdl3_hints::HINT_THREAD_PRIORITY_POLICY as SDL_HINT_THREAD_PRIORITY_POLICY;
    pub use crate::sdl3_hints::HINT_TIMER_RESOLUTION as SDL_HINT_TIMER_RESOLUTION;
    pub use crate::sdl3_hints::HINT_TOUCH_MOUSE_EVENTS as SDL_HINT_TOUCH_MOUSE_EVENTS;
    pub use crate::sdl3_hints::HINT_TRACKPAD_IS_TOUCH_ONLY as SDL_HINT_TRACKPAD_IS_TOUCH_ONLY;
    pub use crate::sdl3_hints::HINT_TV_REMOTE_AS_JOYSTICK as SDL_HINT_TV_REMOTE_AS_JOYSTICK;
    pub use crate::sdl3_hints::HINT_VIDEO_ALLOW_SCREENSAVER as SDL_HINT_VIDEO_ALLOW_SCREENSAVER;
    pub use crate::sdl3_hints::HINT_VIDEO_DISPLAY_PRIORITY as SDL_HINT_VIDEO_DISPLAY_PRIORITY;
    pub use crate::sdl3_hints::HINT_VIDEO_DOUBLE_BUFFER as SDL_HINT_VIDEO_DOUBLE_BUFFER;
    pub use crate::sdl3_hints::HINT_VIDEO_DRIVER as SDL_HINT_VIDEO_DRIVER;
    pub use crate::sdl3_hints::HINT_VIDEO_DUMMY_SAVE_FRAMES as SDL_HINT_VIDEO_DUMMY_SAVE_FRAMES;
    pub use crate::sdl3_hints::HINT_VIDEO_EGL_ALLOW_GETDISPLAY_FALLBACK as SDL_HINT_VIDEO_EGL_ALLOW_GETDISPLAY_FALLBACK;
    pub use crate::sdl3_hints::HINT_VIDEO_FORCE_EGL as SDL_HINT_VIDEO_FORCE_EGL;
    pub use crate::sdl3_hints::HINT_VIDEO_MAC_FULLSCREEN_MENU_VISIBILITY as SDL_HINT_VIDEO_MAC_FULLSCREEN_MENU_VISIBILITY;
    pub use crate::sdl3_hints::HINT_VIDEO_MAC_FULLSCREEN_SPACES as SDL_HINT_VIDEO_MAC_FULLSCREEN_SPACES;
    pub use crate::sdl3_hints::HINT_VIDEO_MATCH_EXCLUSIVE_MODE_ON_MOVE as SDL_HINT_VIDEO_MATCH_EXCLUSIVE_MODE_ON_MOVE;
    pub use crate::sdl3_hints::HINT_VIDEO_METAL_AUTO_RESIZE_DRAWABLE as SDL_HINT_VIDEO_METAL_AUTO_RESIZE_DRAWABLE;
    pub use crate::sdl3_hints::HINT_VIDEO_MINIMIZE_ON_FOCUS_LOSS as SDL_HINT_VIDEO_MINIMIZE_ON_FOCUS_LOSS;
    pub use crate::sdl3_hints::HINT_VIDEO_OFFSCREEN_SAVE_FRAMES as SDL_HINT_VIDEO_OFFSCREEN_SAVE_FRAMES;
    pub use crate::sdl3_hints::HINT_VIDEO_SYNC_WINDOW_OPERATIONS as SDL_HINT_VIDEO_SYNC_WINDOW_OPERATIONS;
    pub use crate::sdl3_hints::HINT_VIDEO_WAYLAND_ALLOW_LIBDECOR as SDL_HINT_VIDEO_WAYLAND_ALLOW_LIBDECOR;
    pub use crate::sdl3_hints::HINT_VIDEO_WAYLAND_MODE_EMULATION as SDL_HINT_VIDEO_WAYLAND_MODE_EMULATION;
    pub use crate::sdl3_hints::HINT_VIDEO_WAYLAND_MODE_SCALING as SDL_HINT_VIDEO_WAYLAND_MODE_SCALING;
    pub use crate::sdl3_hints::HINT_VIDEO_WAYLAND_PREFER_LIBDECOR as SDL_HINT_VIDEO_WAYLAND_PREFER_LIBDECOR;
    pub use crate::sdl3_hints::HINT_VIDEO_WAYLAND_SCALE_TO_DISPLAY as SDL_HINT_VIDEO_WAYLAND_SCALE_TO_DISPLAY;
    pub use crate::sdl3_hints::HINT_VIDEO_WIN_D3DCOMPILER as SDL_HINT_VIDEO_WIN_D3DCOMPILER;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_ENABLE_XSYNC_EXT as SDL_HINT_VIDEO_X11_ENABLE_XSYNC_EXT;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_EXTERNAL_WINDOW_INPUT as SDL_HINT_VIDEO_X11_EXTERNAL_WINDOW_INPUT;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR as SDL_HINT_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_NET_WM_PING as SDL_HINT_VIDEO_X11_NET_WM_PING;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_NODIRECTCOLOR as SDL_HINT_VIDEO_X11_NODIRECTCOLOR;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_SCALING_FACTOR as SDL_HINT_VIDEO_X11_SCALING_FACTOR;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_VISUALID as SDL_HINT_VIDEO_X11_VISUALID;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_WINDOW_VISUALID as SDL_HINT_VIDEO_X11_WINDOW_VISUALID;
    pub use crate::sdl3_hints::HINT_VIDEO_X11_XRANDR as SDL_HINT_VIDEO_X11_XRANDR;
    pub use crate::sdl3_hints::HINT_VITA_ENABLE_BACK_TOUCH as SDL_HINT_VITA_ENABLE_BACK_TOUCH;
    pub use crate::sdl3_hints::HINT_VITA_ENABLE_FRONT_TOUCH as SDL_HINT_VITA_ENABLE_FRONT_TOUCH;
    pub use crate::sdl3_hints::HINT_VITA_MODULE_PATH as SDL_HINT_VITA_MODULE_PATH;
    pub use crate::sdl3_hints::HINT_VITA_PVR_INIT as SDL_HINT_VITA_PVR_INIT;
    pub use crate::sdl3_hints::HINT_VITA_PVR_OPENGL as SDL_HINT_VITA_PVR_OPENGL;
    pub use crate::sdl3_hints::HINT_VITA_RESOLUTION as SDL_HINT_VITA_RESOLUTION;
    pub use crate::sdl3_hints::HINT_VITA_TOUCH_MOUSE_DEVICE as SDL_HINT_VITA_TOUCH_MOUSE_DEVICE;
    pub use crate::sdl3_hints::HINT_VULKAN_DISPLAY as SDL_HINT_VULKAN_DISPLAY;
    pub use crate::sdl3_hints::HINT_VULKAN_LIBRARY as SDL_HINT_VULKAN_LIBRARY;
    pub use crate::sdl3_hints::HINT_WAVE_CHUNK_LIMIT as SDL_HINT_WAVE_CHUNK_LIMIT;
    pub use crate::sdl3_hints::HINT_WAVE_FACT_CHUNK as SDL_HINT_WAVE_FACT_CHUNK;
    pub use crate::sdl3_hints::HINT_WAVE_RIFF_CHUNK_SIZE as SDL_HINT_WAVE_RIFF_CHUNK_SIZE;
    pub use crate::sdl3_hints::HINT_WAVE_TRUNCATION as SDL_HINT_WAVE_TRUNCATION;
    pub use crate::sdl3_hints::HINT_WINDOWS_CLOSE_ON_ALT_F4 as SDL_HINT_WINDOWS_CLOSE_ON_ALT_F4;
    pub use crate::sdl3_hints::HINT_WINDOWS_ENABLE_MENU_MNEMONICS as SDL_HINT_WINDOWS_ENABLE_MENU_MNEMONICS;
    pub use crate::sdl3_hints::HINT_WINDOWS_ENABLE_MESSAGELOOP as SDL_HINT_WINDOWS_ENABLE_MESSAGELOOP;
    pub use crate::sdl3_hints::HINT_WINDOWS_ERASE_BACKGROUND_MODE as SDL_HINT_WINDOWS_ERASE_BACKGROUND_MODE;
    pub use crate::sdl3_hints::HINT_WINDOWS_FORCE_SEMAPHORE_KERNEL as SDL_HINT_WINDOWS_FORCE_SEMAPHORE_KERNEL;
    pub use crate::sdl3_hints::HINT_WINDOWS_GAMEINPUT as SDL_HINT_WINDOWS_GAMEINPUT;
    pub use crate::sdl3_hints::HINT_WINDOWS_INTRESOURCE_ICON as SDL_HINT_WINDOWS_INTRESOURCE_ICON;
    pub use crate::sdl3_hints::HINT_WINDOWS_INTRESOURCE_ICON_SMALL as SDL_HINT_WINDOWS_INTRESOURCE_ICON_SMALL;
    pub use crate::sdl3_hints::HINT_WINDOWS_RAW_KEYBOARD as SDL_HINT_WINDOWS_RAW_KEYBOARD;
    pub use crate::sdl3_hints::HINT_WINDOWS_RAW_KEYBOARD_EXCLUDE_HOTKEYS as SDL_HINT_WINDOWS_RAW_KEYBOARD_EXCLUDE_HOTKEYS;
    pub use crate::sdl3_hints::HINT_WINDOWS_RAW_KEYBOARD_INPUTSINK as SDL_HINT_WINDOWS_RAW_KEYBOARD_INPUTSINK;
    pub use crate::sdl3_hints::HINT_WINDOWS_USE_D3D9EX as SDL_HINT_WINDOWS_USE_D3D9EX;
    pub use crate::sdl3_hints::HINT_WINDOW_ACTIVATE_WHEN_RAISED as SDL_HINT_WINDOW_ACTIVATE_WHEN_RAISED;
    pub use crate::sdl3_hints::HINT_WINDOW_ACTIVATE_WHEN_SHOWN as SDL_HINT_WINDOW_ACTIVATE_WHEN_SHOWN;
    pub use crate::sdl3_hints::HINT_WINDOW_ALLOW_TOPMOST as SDL_HINT_WINDOW_ALLOW_TOPMOST;
    pub use crate::sdl3_hints::HINT_WINDOW_FRAME_USABLE_WHILE_CURSOR_HIDDEN as SDL_HINT_WINDOW_FRAME_USABLE_WHILE_CURSOR_HIDDEN;
    pub use crate::sdl3_hints::HINT_X11_FORCE_OVERRIDE_REDIRECT as SDL_HINT_X11_FORCE_OVERRIDE_REDIRECT;
    pub use crate::sdl3_hints::HINT_X11_WINDOW_TYPE as SDL_HINT_X11_WINDOW_TYPE;
    pub use crate::sdl3_hints::HINT_X11_XCB_LIBRARY as SDL_HINT_X11_XCB_LIBRARY;
    pub use crate::sdl3_hints::HINT_XINPUT_ENABLED as SDL_HINT_XINPUT_ENABLED;
    pub use crate::sdl3_hints::*;
}

pub mod timer {
    pub use crate::sdl3_timer::AddTimer as SDL_AddTimer;
    pub use crate::sdl3_timer::AddTimerNS as SDL_AddTimerNS;
    pub use crate::sdl3_timer::Delay as SDL_Delay;
    pub use crate::sdl3_timer::DelayNS as SDL_DelayNS;
    pub use crate::sdl3_timer::DelayPrecise as SDL_DelayPrecise;
    pub use crate::sdl3_timer::GetPerformanceCounter as SDL_GetPerformanceCounter;
    pub use crate::sdl3_timer::GetPerformanceFrequency as SDL_GetPerformanceFrequency;
    pub use crate::sdl3_timer::GetTicks as SDL_GetTicks;
    pub use crate::sdl3_timer::GetTicksNS as SDL_GetTicksNS;
    pub use crate::sdl3_timer::NSTimerCallback as SDL_NSTimerCallback;
    pub use crate::sdl3_timer::RemoveTimer as SDL_RemoveTimer;
    pub use crate::sdl3_timer::TimerCallback as SDL_TimerCallback;
    pub use crate::sdl3_timer::TimerID as SDL_TimerID;
    pub use crate::sdl3_timer::MS_PER_SECOND as SDL_MS_PER_SECOND;
    pub use crate::sdl3_timer::MS_TO_NS as SDL_MS_TO_NS;
    pub use crate::sdl3_timer::NS_PER_MS as SDL_NS_PER_MS;
    pub use crate::sdl3_timer::NS_PER_SECOND as SDL_NS_PER_SECOND;
    pub use crate::sdl3_timer::NS_PER_US as SDL_NS_PER_US;
    pub use crate::sdl3_timer::NS_TO_MS as SDL_NS_TO_MS;
    pub use crate::sdl3_timer::NS_TO_SECONDS as SDL_NS_TO_SECONDS;
    pub use crate::sdl3_timer::NS_TO_US as SDL_NS_TO_US;
    pub use crate::sdl3_timer::SECONDS_TO_NS as SDL_SECONDS_TO_NS;
    pub use crate::sdl3_timer::US_PER_SECOND as SDL_US_PER_SECOND;
    pub use crate::sdl3_timer::US_TO_NS as SDL_US_TO_NS;
    pub use crate::sdl3_timer::*;
}

pub mod log {
    pub use crate::sdl3_log::GetDefaultLogOutputFunction as SDL_GetDefaultLogOutputFunction;
    pub use crate::sdl3_log::GetLogOutputFunction as SDL_GetLogOutputFunction;
    pub use crate::sdl3_log::GetLogPriority as SDL_GetLogPriority;
    pub use crate::sdl3_log::Log as SDL_Log;
    pub use crate::sdl3_log::LogCategory as SDL_LogCategory;
    pub use crate::sdl3_log::LogCritical as SDL_LogCritical;
    pub use crate::sdl3_log::LogDebug as SDL_LogDebug;
    pub use crate::sdl3_log::LogError as SDL_LogError;
    pub use crate::sdl3_log::LogInfo as SDL_LogInfo;
    pub use crate::sdl3_log::LogMessage as SDL_LogMessage;
    pub use crate::sdl3_log::LogMessageV as SDL_LogMessageV;
    pub use crate::sdl3_log::LogOutputFunction as SDL_LogOutputFunction;
    pub use crate::sdl3_log::LogPriority as SDL_LogPriority;
    pub use crate::sdl3_log::LogTrace as SDL_LogTrace;
    pub use crate::sdl3_log::LogVerbose as SDL_LogVerbose;
    pub use crate::sdl3_log::LogWarn as SDL_LogWarn;
    pub use crate::sdl3_log::ResetLogPriorities as SDL_ResetLogPriorities;
    pub use crate::sdl3_log::SetLogOutputFunction as SDL_SetLogOutputFunction;
    pub use crate::sdl3_log::SetLogPriorities as SDL_SetLogPriorities;
    pub use crate::sdl3_log::SetLogPriority as SDL_SetLogPriority;
    pub use crate::sdl3_log::SetLogPriorityPrefix as SDL_SetLogPriorityPrefix;
    pub use crate::sdl3_log::*;
}

pub mod filesystem {
    pub use crate::sdl3_filesystem::CopyFile as SDL_CopyFile;
    pub use crate::sdl3_filesystem::CreateDirectory as SDL_CreateDirectory;
    pub use crate::sdl3_filesystem::EnumerateDirectory as SDL_EnumerateDirectory;
    pub use crate::sdl3_filesystem::EnumerateDirectoryCallback as SDL_EnumerateDirectoryCallback;
    pub use crate::sdl3_filesystem::EnumerationResult as SDL_EnumerationResult;
    pub use crate::sdl3_filesystem::Folder as SDL_Folder;
    pub use crate::sdl3_filesystem::GetBasePath as SDL_GetBasePath;
    pub use crate::sdl3_filesystem::GetCurrentDirectory as SDL_GetCurrentDirectory;
    pub use crate::sdl3_filesystem::GetPathInfo as SDL_GetPathInfo;
    pub use crate::sdl3_filesystem::GetPrefPath as SDL_GetPrefPath;
    pub use crate::sdl3_filesystem::GetUserFolder as SDL_GetUserFolder;
    pub use crate::sdl3_filesystem::GlobDirectory as SDL_GlobDirectory;
    pub use crate::sdl3_filesystem::GlobFlag as SDL_GlobFlag;
    pub use crate::sdl3_filesystem::GlobFlags as SDL_GlobFlags;
    pub use crate::sdl3_filesystem::PathInfo as SDL_PathInfo;
    pub use crate::sdl3_filesystem::PathType as SDL_PathType;
    pub use crate::sdl3_filesystem::RemovePath as SDL_RemovePath;
    pub use crate::sdl3_filesystem::RenamePath as SDL_RenamePath;
    pub use crate::sdl3_filesystem::GLOB_CASEINSENSITIVE as SDL_GLOB_CASEINSENSITIVE;
    pub use crate::sdl3_filesystem::*;
}

pub mod power {
    pub use crate::sdl3_power::GetPowerInfo as SDL_GetPowerInfo;
    pub use crate::sdl3_power::PowerState as SDL_PowerState;
    pub use crate::sdl3_power::*;
}

pub mod misc {
    pub use crate::sdl3_misc::OpenURL as SDL_OpenURL;
    pub use crate::sdl3_misc::*;
}

pub mod messagebox {
    pub use crate::sdl3_messagebox::MessageBoxButtonData as SDL_MessageBoxButtonData;
    pub use crate::sdl3_messagebox::MessageBoxButtonFlag as SDL_MessageBoxButtonFlag;
    pub use crate::sdl3_messagebox::MessageBoxButtonFlags as SDL_MessageBoxButtonFlags;
    pub use crate::sdl3_messagebox::MessageBoxColor as SDL_MessageBoxColor;
    pub use crate::sdl3_messagebox::MessageBoxColorScheme as SDL_MessageBoxColorScheme;
    pub use crate::sdl3_messagebox::MessageBoxColorType as SDL_MessageBoxColorType;
    pub use crate::sdl3_messagebox::MessageBoxData as SDL_MessageBoxData;
    pub use crate::sdl3_messagebox::MessageBoxFlag as SDL_MessageBoxFlag;
    pub use crate::sdl3_messagebox::MessageBoxFlags as SDL_MessageBoxFlags;
    pub use crate::sdl3_messagebox::ShowMessageBox as SDL_ShowMessageBox;
    pub use crate::sdl3_messagebox::ShowSimpleMessageBox as SDL_ShowSimpleMessageBox;
    pub use crate::sdl3_messagebox::*;
}

pub mod dialog {
    pub use crate::sdl3_dialog::DialogFileCallback as SDL_DialogFileCallback;
    pub use crate::sdl3_dialog::DialogFileFilter as SDL_DialogFileFilter;
    pub use crate::sdl3_dialog::FileDialogType as SDL_FileDialogType;
    pub use crate::sdl3_dialog::ShowFileDialogWithProperties as SDL_ShowFileDialogWithProperties;
    pub use crate::sdl3_dialog::ShowOpenFileDialog as SDL_ShowOpenFileDialog;
    pub use crate::sdl3_dialog::ShowOpenFolderDialog as SDL_ShowOpenFolderDialog;
    pub use crate::sdl3_dialog::ShowSaveFileDialog as SDL_ShowSaveFileDialog;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_ACCEPT_STRING as SDL_PROP_FILE_DIALOG_ACCEPT_STRING;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_CANCEL_STRING as SDL_PROP_FILE_DIALOG_CANCEL_STRING;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_FILTERS_POINTER as SDL_PROP_FILE_DIALOG_FILTERS_POINTER;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_LOCATION_STRING as SDL_PROP_FILE_DIALOG_LOCATION_STRING;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_MANY_BOOLEAN as SDL_PROP_FILE_DIALOG_MANY_BOOLEAN;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_NFILTERS_NUMBER as SDL_PROP_FILE_DIALOG_NFILTERS_NUMBER;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_TITLE_STRING as SDL_PROP_FILE_DIALOG_TITLE_STRING;
    pub use crate::sdl3_dialog::PROP_FILE_DIALOG_WINDOW_POINTER as SDL_PROP_FILE_DIALOG_WINDOW_POINTER;
    pub use crate::sdl3_dialog::*;
}

pub mod camera {
    pub use crate::sdl3_camera::AcquireCameraFrame as SDL_AcquireCameraFrame;
    pub use crate::sdl3_camera::Camera as SDL_Camera;
    pub use crate::sdl3_camera::CameraID as SDL_CameraID;
    pub use crate::sdl3_camera::CameraPermissionState as SDL_CameraPermissionState;
    pub use crate::sdl3_camera::CameraPosition as SDL_CameraPosition;
    pub use crate::sdl3_camera::CameraSpec as SDL_CameraSpec;
    pub use crate::sdl3_camera::CloseCamera as SDL_CloseCamera;
    pub use crate::sdl3_camera::GetCameraDriver as SDL_GetCameraDriver;
    pub use crate::sdl3_camera::GetCameraFormat as SDL_GetCameraFormat;
    pub use crate::sdl3_camera::GetCameraID as SDL_GetCameraID;
    pub use crate::sdl3_camera::GetCameraName as SDL_GetCameraName;
    pub use crate::sdl3_camera::GetCameraPermissionState as SDL_GetCameraPermissionState;
    pub use crate::sdl3_camera::GetCameraPosition as SDL_GetCameraPosition;
    pub use crate::sdl3_camera::GetCameraProperties as SDL_GetCameraProperties;
    pub use crate::sdl3_camera::GetCameraSupportedFormats as SDL_GetCameraSupportedFormats;
    pub use crate::sdl3_camera::GetCameras as SDL_GetCameras;
    pub use crate::sdl3_camera::GetCurrentCameraDriver as SDL_GetCurrentCameraDriver;
    pub use crate::sdl3_camera::GetNumCameraDrivers as SDL_GetNumCameraDrivers;
    pub use crate::sdl3_camera::OpenCamera as SDL_OpenCamera;
    pub use crate::sdl3_camera::ReleaseCameraFrame as SDL_ReleaseCameraFrame;
    pub use crate::sdl3_camera::*;
}

pub mod cpuinfo {
    pub use crate::sdl3_cpuinfo::GetCPUCacheLineSize as SDL_GetCPUCacheLineSize;
    pub use crate::sdl3_cpuinfo::GetNumLogicalCPUCores as SDL_GetNumLogicalCPUCores;
    pub use crate::sdl3_cpuinfo::GetSIMDAlignment as SDL_GetSIMDAlignment;
    pub use crate::sdl3_cpuinfo::GetSystemPageSize as SDL_GetSystemPageSize;
    pub use crate::sdl3_cpuinfo::GetSystemRAM as SDL_GetSystemRAM;
    pub use crate::sdl3_cpuinfo::HasARMSIMD as SDL_HasARMSIMD;
    pub use crate::sdl3_cpuinfo::HasAVX as SDL_HasAVX;
    pub use crate::sdl3_cpuinfo::HasAVX2 as SDL_HasAVX2;
    pub use crate::sdl3_cpuinfo::HasAVX512F as SDL_HasAVX512F;
    pub use crate::sdl3_cpuinfo::HasAltiVec as SDL_HasAltiVec;
    pub use crate::sdl3_cpuinfo::HasLASX as SDL_HasLASX;
    pub use crate::sdl3_cpuinfo::HasLSX as SDL_HasLSX;
    pub use crate::sdl3_cpuinfo::HasMMX as SDL_HasMMX;
    pub use crate::sdl3_cpuinfo::HasNEON as SDL_HasNEON;
    pub use crate::sdl3_cpuinfo::HasSSE as SDL_HasSSE;
    pub use crate::sdl3_cpuinfo::HasSSE2 as SDL_HasSSE2;
    pub use crate::sdl3_cpuinfo::HasSSE3 as SDL_HasSSE3;
    pub use crate::sdl3_cpuinfo::HasSSE41 as SDL_HasSSE41;
    pub use crate::sdl3_cpuinfo::HasSSE42 as SDL_HasSSE42;
    pub use crate::sdl3_cpuinfo::CACHELINE_SIZE as SDL_CACHELINE_SIZE;
    pub use crate::sdl3_cpuinfo::*;
}

pub mod locale {
    pub use crate::sdl3_locale::GetPreferredLocales as SDL_GetPreferredLocales;
    pub use crate::sdl3_locale::Locale as SDL_Locale;
    pub use crate::sdl3_locale::*;
}

pub mod thread {
    pub use crate::sdl3_thread::BeginThreadFunction as SDL_BeginThreadFunction;
    pub use crate::sdl3_thread::CleanupTLS as SDL_CleanupTLS;
    pub use crate::sdl3_thread::CreateThread as SDL_CreateThread;
    pub use crate::sdl3_thread::CreateThreadRuntime as SDL_CreateThreadRuntime;
    pub use crate::sdl3_thread::CreateThreadWithProperties as SDL_CreateThreadWithProperties;
    pub use crate::sdl3_thread::CreateThreadWithPropertiesRuntime as SDL_CreateThreadWithPropertiesRuntime;
    pub use crate::sdl3_thread::DetachThread as SDL_DetachThread;
    pub use crate::sdl3_thread::EndThreadFunction as SDL_EndThreadFunction;
    pub use crate::sdl3_thread::GetCurrentThreadID as SDL_GetCurrentThreadID;
    pub use crate::sdl3_thread::GetTLS as SDL_GetTLS;
    pub use crate::sdl3_thread::GetThreadID as SDL_GetThreadID;
    pub use crate::sdl3_thread::GetThreadName as SDL_GetThreadName;
    pub use crate::sdl3_thread::GetThreadState as SDL_GetThreadState;
    pub use crate::sdl3_thread::SetCurrentThreadPriority as SDL_SetCurrentThreadPriority;
    pub use crate::sdl3_thread::SetTLS as SDL_SetTLS;
    pub use crate::sdl3_thread::TLSDestructorCallback as SDL_TLSDestructorCallback;
    pub use crate::sdl3_thread::Thread as SDL_Thread;
    pub use crate::sdl3_thread::ThreadFunction as SDL_ThreadFunction;
    pub use crate::sdl3_thread::ThreadID as SDL_ThreadID;
    pub use crate::sdl3_thread::ThreadPriority as SDL_ThreadPriority;
    pub use crate::sdl3_thread::ThreadState as SDL_ThreadState;
    pub use crate::sdl3_thread::WaitThread as SDL_WaitThread;
    pub use crate::sdl3_thread::PROP_THREAD_CREATE_ENTRY_FUNCTION_POINTER as SDL_PROP_THREAD_CREATE_ENTRY_FUNCTION_POINTER;
    pub use crate::sdl3_thread::PROP_THREAD_CREATE_NAME_STRING as SDL_PROP_THREAD_CREATE_NAME_STRING;
    pub use crate::sdl3_thread::PROP_THREAD_CREATE_STACKSIZE_NUMBER as SDL_PROP_THREAD_CREATE_STACKSIZE_NUMBER;
    pub use crate::sdl3_thread::PROP_THREAD_CREATE_USERDATA_POINTER as SDL_PROP_THREAD_CREATE_USERDATA_POINTER;
    pub use crate::sdl3_thread::TLSID as SDL_TLSID;
    pub use crate::sdl3_thread::*;
}

pub mod time {
    pub use crate::sdl3_time::DateFormat as SDL_DateFormat;
    pub use crate::sdl3_time::DateTime as SDL_DateTime;
    pub use crate::sdl3_time::DateTimeToTime as SDL_DateTimeToTime;
    pub use crate::sdl3_time::GetCurrentTime as SDL_GetCurrentTime;
    pub use crate::sdl3_time::GetDateTimeLocalePreferences as SDL_GetDateTimeLocalePreferences;
    pub use crate::sdl3_time::GetDayOfWeek as SDL_GetDayOfWeek;
    pub use crate::sdl3_time::GetDayOfYear as SDL_GetDayOfYear;
    pub use crate::sdl3_time::GetDaysInMonth as SDL_GetDaysInMonth;
    pub use crate::sdl3_time::TimeFormat as SDL_TimeFormat;
    pub use crate::sdl3_time::TimeFromWindows as SDL_TimeFromWindows;
    pub use crate::sdl3_time::TimeToDateTime as SDL_TimeToDateTime;
    pub use crate::sdl3_time::TimeToWindows as SDL_TimeToWindows;
    pub use crate::sdl3_time::*;
}

pub mod touch {
    pub use crate::sdl3_touch::Finger as SDL_Finger;
    pub use crate::sdl3_touch::FingerID as SDL_FingerID;
    pub use crate::sdl3_touch::GetTouchDeviceName as SDL_GetTouchDeviceName;
    pub use crate::sdl3_touch::GetTouchDeviceType as SDL_GetTouchDeviceType;
    pub use crate::sdl3_touch::GetTouchDevices as SDL_GetTouchDevices;
    pub use crate::sdl3_touch::GetTouchFingers as SDL_GetTouchFingers;
    pub use crate::sdl3_touch::TouchDeviceType as SDL_TouchDeviceType;
    pub use crate::sdl3_touch::TouchID as SDL_TouchID;
    pub use crate::sdl3_touch::MOUSE_TOUCHID as SDL_MOUSE_TOUCHID;
    pub use crate::sdl3_touch::TOUCH_MOUSEID as SDL_TOUCH_MOUSEID;
    pub use crate::sdl3_touch::*;
}

pub mod pen {
    pub use crate::sdl3_pen::GetPenDeviceType as SDL_GetPenDeviceType;
    pub use crate::sdl3_pen::PenAxis as SDL_PenAxis;
    pub use crate::sdl3_pen::PenDeviceType as SDL_PenDeviceType;
    pub use crate::sdl3_pen::PenID as SDL_PenID;
    pub use crate::sdl3_pen::PenInputFlag as SDL_PenInputFlag;
    pub use crate::sdl3_pen::PenInputFlags as SDL_PenInputFlags;
    pub use crate::sdl3_pen::PEN_MOUSEID as SDL_PEN_MOUSEID;
    pub use crate::sdl3_pen::PEN_TOUCHID as SDL_PEN_TOUCHID;
    pub use crate::sdl3_pen::*;
}

pub mod sensor {
    pub use crate::sdl3_sensor::CloseSensor as SDL_CloseSensor;
    pub use crate::sdl3_sensor::GetSensorData as SDL_GetSensorData;
    pub use crate::sdl3_sensor::GetSensorFromID as SDL_GetSensorFromID;
    pub use crate::sdl3_sensor::GetSensorID as SDL_GetSensorID;
    pub use crate::sdl3_sensor::GetSensorName as SDL_GetSensorName;
    pub use crate::sdl3_sensor::GetSensorNameForID as SDL_GetSensorNameForID;
    pub use crate::sdl3_sensor::GetSensorNonPortableType as SDL_GetSensorNonPortableType;
    pub use crate::sdl3_sensor::GetSensorNonPortableTypeForID as SDL_GetSensorNonPortableTypeForID;
    pub use crate::sdl3_sensor::GetSensorProperties as SDL_GetSensorProperties;
    pub use crate::sdl3_sensor::GetSensorType as SDL_GetSensorType;
    pub use crate::sdl3_sensor::GetSensorTypeForID as SDL_GetSensorTypeForID;
    pub use crate::sdl3_sensor::GetSensors as SDL_GetSensors;
    pub use crate::sdl3_sensor::OpenSensor as SDL_OpenSensor;
    pub use crate::sdl3_sensor::Sensor as SDL_Sensor;
    pub use crate::sdl3_sensor::SensorID as SDL_SensorID;
    pub use crate::sdl3_sensor::SensorType as SDL_SensorType;
    pub use crate::sdl3_sensor::UpdateSensors as SDL_UpdateSensors;
    pub use crate::sdl3_sensor::STANDARD_GRAVITY as SDL_STANDARD_GRAVITY;
    pub use crate::sdl3_sensor::*;
}

pub mod joystick {
    pub use crate::sdl3_joystick::AttachVirtualJoystick as SDL_AttachVirtualJoystick;
    pub use crate::sdl3_joystick::CloseJoystick as SDL_CloseJoystick;
    pub use crate::sdl3_joystick::DetachVirtualJoystick as SDL_DetachVirtualJoystick;
    pub use crate::sdl3_joystick::GetJoystickAxis as SDL_GetJoystickAxis;
    pub use crate::sdl3_joystick::GetJoystickAxisInitialState as SDL_GetJoystickAxisInitialState;
    pub use crate::sdl3_joystick::GetJoystickBall as SDL_GetJoystickBall;
    pub use crate::sdl3_joystick::GetJoystickButton as SDL_GetJoystickButton;
    pub use crate::sdl3_joystick::GetJoystickConnectionState as SDL_GetJoystickConnectionState;
    pub use crate::sdl3_joystick::GetJoystickFirmwareVersion as SDL_GetJoystickFirmwareVersion;
    pub use crate::sdl3_joystick::GetJoystickFromID as SDL_GetJoystickFromID;
    pub use crate::sdl3_joystick::GetJoystickFromPlayerIndex as SDL_GetJoystickFromPlayerIndex;
    pub use crate::sdl3_joystick::GetJoystickGUID as SDL_GetJoystickGUID;
    pub use crate::sdl3_joystick::GetJoystickGUIDForID as SDL_GetJoystickGUIDForID;
    pub use crate::sdl3_joystick::GetJoystickGUIDInfo as SDL_GetJoystickGUIDInfo;
    pub use crate::sdl3_joystick::GetJoystickHat as SDL_GetJoystickHat;
    pub use crate::sdl3_joystick::GetJoystickID as SDL_GetJoystickID;
    pub use crate::sdl3_joystick::GetJoystickName as SDL_GetJoystickName;
    pub use crate::sdl3_joystick::GetJoystickNameForID as SDL_GetJoystickNameForID;
    pub use crate::sdl3_joystick::GetJoystickPath as SDL_GetJoystickPath;
    pub use crate::sdl3_joystick::GetJoystickPathForID as SDL_GetJoystickPathForID;
    pub use crate::sdl3_joystick::GetJoystickPlayerIndex as SDL_GetJoystickPlayerIndex;
    pub use crate::sdl3_joystick::GetJoystickPlayerIndexForID as SDL_GetJoystickPlayerIndexForID;
    pub use crate::sdl3_joystick::GetJoystickPowerInfo as SDL_GetJoystickPowerInfo;
    pub use crate::sdl3_joystick::GetJoystickProduct as SDL_GetJoystickProduct;
    pub use crate::sdl3_joystick::GetJoystickProductForID as SDL_GetJoystickProductForID;
    pub use crate::sdl3_joystick::GetJoystickProductVersion as SDL_GetJoystickProductVersion;
    pub use crate::sdl3_joystick::GetJoystickProductVersionForID as SDL_GetJoystickProductVersionForID;
    pub use crate::sdl3_joystick::GetJoystickProperties as SDL_GetJoystickProperties;
    pub use crate::sdl3_joystick::GetJoystickSerial as SDL_GetJoystickSerial;
    pub use crate::sdl3_joystick::GetJoystickType as SDL_GetJoystickType;
    pub use crate::sdl3_joystick::GetJoystickTypeForID as SDL_GetJoystickTypeForID;
    pub use crate::sdl3_joystick::GetJoystickVendor as SDL_GetJoystickVendor;
    pub use crate::sdl3_joystick::GetJoystickVendorForID as SDL_GetJoystickVendorForID;
    pub use crate::sdl3_joystick::GetJoysticks as SDL_GetJoysticks;
    pub use crate::sdl3_joystick::GetNumJoystickAxes as SDL_GetNumJoystickAxes;
    pub use crate::sdl3_joystick::GetNumJoystickBalls as SDL_GetNumJoystickBalls;
    pub use crate::sdl3_joystick::GetNumJoystickButtons as SDL_GetNumJoystickButtons;
    pub use crate::sdl3_joystick::GetNumJoystickHats as SDL_GetNumJoystickHats;
    pub use crate::sdl3_joystick::HasJoystick as SDL_HasJoystick;
    pub use crate::sdl3_joystick::IsJoystickVirtual as SDL_IsJoystickVirtual;
    pub use crate::sdl3_joystick::Joystick as SDL_Joystick;
    pub use crate::sdl3_joystick::JoystickConnected as SDL_JoystickConnected;
    pub use crate::sdl3_joystick::JoystickConnectionState as SDL_JoystickConnectionState;
    pub use crate::sdl3_joystick::JoystickEventsEnabled as SDL_JoystickEventsEnabled;
    pub use crate::sdl3_joystick::JoystickID as SDL_JoystickID;
    pub use crate::sdl3_joystick::JoystickType as SDL_JoystickType;
    pub use crate::sdl3_joystick::LockJoysticks as SDL_LockJoysticks;
    pub use crate::sdl3_joystick::OpenJoystick as SDL_OpenJoystick;
    pub use crate::sdl3_joystick::RumbleJoystick as SDL_RumbleJoystick;
    pub use crate::sdl3_joystick::RumbleJoystickTriggers as SDL_RumbleJoystickTriggers;
    pub use crate::sdl3_joystick::SendJoystickEffect as SDL_SendJoystickEffect;
    pub use crate::sdl3_joystick::SendJoystickVirtualSensorData as SDL_SendJoystickVirtualSensorData;
    pub use crate::sdl3_joystick::SetJoystickEventsEnabled as SDL_SetJoystickEventsEnabled;
    pub use crate::sdl3_joystick::SetJoystickLED as SDL_SetJoystickLED;
    pub use crate::sdl3_joystick::SetJoystickPlayerIndex as SDL_SetJoystickPlayerIndex;
    pub use crate::sdl3_joystick::SetJoystickVirtualAxis as SDL_SetJoystickVirtualAxis;
    pub use crate::sdl3_joystick::SetJoystickVirtualBall as SDL_SetJoystickVirtualBall;
    pub use crate::sdl3_joystick::SetJoystickVirtualButton as SDL_SetJoystickVirtualButton;
    pub use crate::sdl3_joystick::SetJoystickVirtualHat as SDL_SetJoystickVirtualHat;
    pub use crate::sdl3_joystick::SetJoystickVirtualTouchpad as SDL_SetJoystickVirtualTouchpad;
    pub use crate::sdl3_joystick::UnlockJoysticks as SDL_UnlockJoysticks;
    pub use crate::sdl3_joystick::UpdateJoysticks as SDL_UpdateJoysticks;
    pub use crate::sdl3_joystick::VirtualJoystickDesc as SDL_VirtualJoystickDesc;
    pub use crate::sdl3_joystick::VirtualJoystickSensorDesc as SDL_VirtualJoystickSensorDesc;
    pub use crate::sdl3_joystick::VirtualJoystickTouchpadDesc as SDL_VirtualJoystickTouchpadDesc;
    pub use crate::sdl3_joystick::HAT_CENTERED as SDL_HAT_CENTERED;
    pub use crate::sdl3_joystick::HAT_DOWN as SDL_HAT_DOWN;
    pub use crate::sdl3_joystick::HAT_LEFT as SDL_HAT_LEFT;
    pub use crate::sdl3_joystick::HAT_LEFTDOWN as SDL_HAT_LEFTDOWN;
    pub use crate::sdl3_joystick::HAT_LEFTUP as SDL_HAT_LEFTUP;
    pub use crate::sdl3_joystick::HAT_RIGHT as SDL_HAT_RIGHT;
    pub use crate::sdl3_joystick::HAT_RIGHTDOWN as SDL_HAT_RIGHTDOWN;
    pub use crate::sdl3_joystick::HAT_RIGHTUP as SDL_HAT_RIGHTUP;
    pub use crate::sdl3_joystick::HAT_UP as SDL_HAT_UP;
    pub use crate::sdl3_joystick::JOYSTICK_AXIS_MAX as SDL_JOYSTICK_AXIS_MAX;
    pub use crate::sdl3_joystick::JOYSTICK_AXIS_MIN as SDL_JOYSTICK_AXIS_MIN;
    pub use crate::sdl3_joystick::JOYSTICK_TYPE_COUNT as SDL_JOYSTICK_TYPE_COUNT;
    pub use crate::sdl3_joystick::PROP_JOYSTICK_CAP_MONO_LED_BOOLEAN as SDL_PROP_JOYSTICK_CAP_MONO_LED_BOOLEAN;
    pub use crate::sdl3_joystick::PROP_JOYSTICK_CAP_PLAYER_LED_BOOLEAN as SDL_PROP_JOYSTICK_CAP_PLAYER_LED_BOOLEAN;
    pub use crate::sdl3_joystick::PROP_JOYSTICK_CAP_RGB_LED_BOOLEAN as SDL_PROP_JOYSTICK_CAP_RGB_LED_BOOLEAN;
    pub use crate::sdl3_joystick::PROP_JOYSTICK_CAP_RUMBLE_BOOLEAN as SDL_PROP_JOYSTICK_CAP_RUMBLE_BOOLEAN;
    pub use crate::sdl3_joystick::PROP_JOYSTICK_CAP_TRIGGER_RUMBLE_BOOLEAN as SDL_PROP_JOYSTICK_CAP_TRIGGER_RUMBLE_BOOLEAN;
    pub use crate::sdl3_joystick::*;
}

pub mod gamepad {
    pub use crate::sdl3_gamepad::AddGamepadMapping as SDL_AddGamepadMapping;
    pub use crate::sdl3_gamepad::AddGamepadMappingsFromFile as SDL_AddGamepadMappingsFromFile;
    pub use crate::sdl3_gamepad::AddGamepadMappingsFromIO as SDL_AddGamepadMappingsFromIO;
    pub use crate::sdl3_gamepad::CloseGamepad as SDL_CloseGamepad;
    pub use crate::sdl3_gamepad::Gamepad as SDL_Gamepad;
    pub use crate::sdl3_gamepad::GamepadAxis as SDL_GamepadAxis;
    pub use crate::sdl3_gamepad::GamepadBinding as SDL_GamepadBinding;
    pub use crate::sdl3_gamepad::GamepadBindingType as SDL_GamepadBindingType;
    pub use crate::sdl3_gamepad::GamepadBinding_input as SDL_GamepadBinding_input;
    pub use crate::sdl3_gamepad::GamepadBinding_input_axis as SDL_GamepadBinding_input_axis;
    pub use crate::sdl3_gamepad::GamepadBinding_input_hat as SDL_GamepadBinding_input_hat;
    pub use crate::sdl3_gamepad::GamepadBinding_output as SDL_GamepadBinding_output;
    pub use crate::sdl3_gamepad::GamepadBinding_output_axis as SDL_GamepadBinding_output_axis;
    pub use crate::sdl3_gamepad::GamepadButton as SDL_GamepadButton;
    pub use crate::sdl3_gamepad::GamepadButtonLabel as SDL_GamepadButtonLabel;
    pub use crate::sdl3_gamepad::GamepadConnected as SDL_GamepadConnected;
    pub use crate::sdl3_gamepad::GamepadEventsEnabled as SDL_GamepadEventsEnabled;
    pub use crate::sdl3_gamepad::GamepadHasAxis as SDL_GamepadHasAxis;
    pub use crate::sdl3_gamepad::GamepadHasButton as SDL_GamepadHasButton;
    pub use crate::sdl3_gamepad::GamepadHasSensor as SDL_GamepadHasSensor;
    pub use crate::sdl3_gamepad::GamepadSensorEnabled as SDL_GamepadSensorEnabled;
    pub use crate::sdl3_gamepad::GamepadType as SDL_GamepadType;
    pub use crate::sdl3_gamepad::GetGamepadAppleSFSymbolsNameForAxis as SDL_GetGamepadAppleSFSymbolsNameForAxis;
    pub use crate::sdl3_gamepad::GetGamepadAppleSFSymbolsNameForButton as SDL_GetGamepadAppleSFSymbolsNameForButton;
    pub use crate::sdl3_gamepad::GetGamepadAxis as SDL_GetGamepadAxis;
    pub use crate::sdl3_gamepad::GetGamepadAxisFromString as SDL_GetGamepadAxisFromString;
    pub use crate::sdl3_gamepad::GetGamepadBindings as SDL_GetGamepadBindings;
    pub use crate::sdl3_gamepad::GetGamepadButton as SDL_GetGamepadButton;
    pub use crate::sdl3_gamepad::GetGamepadButtonFromString as SDL_GetGamepadButtonFromString;
    pub use crate::sdl3_gamepad::GetGamepadButtonLabel as SDL_GetGamepadButtonLabel;
    pub use crate::sdl3_gamepad::GetGamepadButtonLabelForType as SDL_GetGamepadButtonLabelForType;
    pub use crate::sdl3_gamepad::GetGamepadConnectionState as SDL_GetGamepadConnectionState;
    pub use crate::sdl3_gamepad::GetGamepadFirmwareVersion as SDL_GetGamepadFirmwareVersion;
    pub use crate::sdl3_gamepad::GetGamepadFromID as SDL_GetGamepadFromID;
    pub use crate::sdl3_gamepad::GetGamepadFromPlayerIndex as SDL_GetGamepadFromPlayerIndex;
    pub use crate::sdl3_gamepad::GetGamepadGUIDForID as SDL_GetGamepadGUIDForID;
    pub use crate::sdl3_gamepad::GetGamepadID as SDL_GetGamepadID;
    pub use crate::sdl3_gamepad::GetGamepadJoystick as SDL_GetGamepadJoystick;
    pub use crate::sdl3_gamepad::GetGamepadMapping as SDL_GetGamepadMapping;
    pub use crate::sdl3_gamepad::GetGamepadMappingForGUID as SDL_GetGamepadMappingForGUID;
    pub use crate::sdl3_gamepad::GetGamepadMappingForID as SDL_GetGamepadMappingForID;
    pub use crate::sdl3_gamepad::GetGamepadMappings as SDL_GetGamepadMappings;
    pub use crate::sdl3_gamepad::GetGamepadName as SDL_GetGamepadName;
    pub use crate::sdl3_gamepad::GetGamepadNameForID as SDL_GetGamepadNameForID;
    pub use crate::sdl3_gamepad::GetGamepadPath as SDL_GetGamepadPath;
    pub use crate::sdl3_gamepad::GetGamepadPathForID as SDL_GetGamepadPathForID;
    pub use crate::sdl3_gamepad::GetGamepadPlayerIndex as SDL_GetGamepadPlayerIndex;
    pub use crate::sdl3_gamepad::GetGamepadPlayerIndexForID as SDL_GetGamepadPlayerIndexForID;
    pub use crate::sdl3_gamepad::GetGamepadPowerInfo as SDL_GetGamepadPowerInfo;
    pub use crate::sdl3_gamepad::GetGamepadProduct as SDL_GetGamepadProduct;
    pub use crate::sdl3_gamepad::GetGamepadProductForID as SDL_GetGamepadProductForID;
    pub use crate::sdl3_gamepad::GetGamepadProductVersion as SDL_GetGamepadProductVersion;
    pub use crate::sdl3_gamepad::GetGamepadProductVersionForID as SDL_GetGamepadProductVersionForID;
    pub use crate::sdl3_gamepad::GetGamepadProperties as SDL_GetGamepadProperties;
    pub use crate::sdl3_gamepad::GetGamepadSensorData as SDL_GetGamepadSensorData;
    pub use crate::sdl3_gamepad::GetGamepadSensorDataRate as SDL_GetGamepadSensorDataRate;
    pub use crate::sdl3_gamepad::GetGamepadSerial as SDL_GetGamepadSerial;
    pub use crate::sdl3_gamepad::GetGamepadSteamHandle as SDL_GetGamepadSteamHandle;
    pub use crate::sdl3_gamepad::GetGamepadStringForAxis as SDL_GetGamepadStringForAxis;
    pub use crate::sdl3_gamepad::GetGamepadStringForButton as SDL_GetGamepadStringForButton;
    pub use crate::sdl3_gamepad::GetGamepadStringForType as SDL_GetGamepadStringForType;
    pub use crate::sdl3_gamepad::GetGamepadTouchpadFinger as SDL_GetGamepadTouchpadFinger;
    pub use crate::sdl3_gamepad::GetGamepadType as SDL_GetGamepadType;
    pub use crate::sdl3_gamepad::GetGamepadTypeForID as SDL_GetGamepadTypeForID;
    pub use crate::sdl3_gamepad::GetGamepadTypeFromString as SDL_GetGamepadTypeFromString;
    pub use crate::sdl3_gamepad::GetGamepadVendor as SDL_GetGamepadVendor;
    pub use crate::sdl3_gamepad::GetGamepadVendorForID as SDL_GetGamepadVendorForID;
    pub use crate::sdl3_gamepad::GetGamepads as SDL_GetGamepads;
    pub use crate::sdl3_gamepad::GetNumGamepadTouchpadFingers as SDL_GetNumGamepadTouchpadFingers;
    pub use crate::sdl3_gamepad::GetNumGamepadTouchpads as SDL_GetNumGamepadTouchpads;
    pub use crate::sdl3_gamepad::GetRealGamepadType as SDL_GetRealGamepadType;
    pub use crate::sdl3_gamepad::GetRealGamepadTypeForID as SDL_GetRealGamepadTypeForID;
    pub use crate::sdl3_gamepad::HasGamepad as SDL_HasGamepad;
    pub use crate::sdl3_gamepad::IsGamepad as SDL_IsGamepad;
    pub use crate::sdl3_gamepad::OpenGamepad as SDL_OpenGamepad;
    pub use crate::sdl3_gamepad::ReloadGamepadMappings as SDL_ReloadGamepadMappings;
    pub use crate::sdl3_gamepad::RumbleGamepad as SDL_RumbleGamepad;
    pub use crate::sdl3_gamepad::RumbleGamepadTriggers as SDL_RumbleGamepadTriggers;
    pub use crate::sdl3_gamepad::SendGamepadEffect as SDL_SendGamepadEffect;
    pub use crate::sdl3_gamepad::SetGamepadEventsEnabled as SDL_SetGamepadEventsEnabled;
    pub use crate::sdl3_gamepad::SetGamepadLED as SDL_SetGamepadLED;
    pub use crate::sdl3_gamepad::SetGamepadMapping as SDL_SetGamepadMapping;
    pub use crate::sdl3_gamepad::SetGamepadPlayerIndex as SDL_SetGamepadPlayerIndex;
    pub use crate::sdl3_gamepad::SetGamepadSensorEnabled as SDL_SetGamepadSensorEnabled;
    pub use crate::sdl3_gamepad::UpdateGamepads as SDL_UpdateGamepads;
    pub use crate::sdl3_gamepad::PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN as SDL_PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN;
    pub use crate::sdl3_gamepad::PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN as SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN;
    pub use crate::sdl3_gamepad::PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN as SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN;
    pub use crate::sdl3_gamepad::PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN as SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN;
    pub use crate::sdl3_gamepad::PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN as SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN;
    pub use crate::sdl3_gamepad::*;
}

pub mod storage {
    pub use crate::sdl3_storage::CloseStorage as SDL_CloseStorage;
    pub use crate::sdl3_storage::CopyStorageFile as SDL_CopyStorageFile;
    pub use crate::sdl3_storage::CreateStorageDirectory as SDL_CreateStorageDirectory;
    pub use crate::sdl3_storage::EnumerateStorageDirectory as SDL_EnumerateStorageDirectory;
    pub use crate::sdl3_storage::GetStorageFileSize as SDL_GetStorageFileSize;
    pub use crate::sdl3_storage::GetStoragePathInfo as SDL_GetStoragePathInfo;
    pub use crate::sdl3_storage::GetStorageSpaceRemaining as SDL_GetStorageSpaceRemaining;
    pub use crate::sdl3_storage::GlobStorageDirectory as SDL_GlobStorageDirectory;
    pub use crate::sdl3_storage::OpenFileStorage as SDL_OpenFileStorage;
    pub use crate::sdl3_storage::OpenStorage as SDL_OpenStorage;
    pub use crate::sdl3_storage::OpenTitleStorage as SDL_OpenTitleStorage;
    pub use crate::sdl3_storage::OpenUserStorage as SDL_OpenUserStorage;
    pub use crate::sdl3_storage::ReadStorageFile as SDL_ReadStorageFile;
    pub use crate::sdl3_storage::RemoveStoragePath as SDL_RemoveStoragePath;
    pub use crate::sdl3_storage::RenameStoragePath as SDL_RenameStoragePath;
    pub use crate::sdl3_storage::Storage as SDL_Storage;
    pub use crate::sdl3_storage::StorageInterface as SDL_StorageInterface;
    pub use crate::sdl3_storage::StorageReady as SDL_StorageReady;
    pub use crate::sdl3_storage::WriteStorageFile as SDL_WriteStorageFile;
    pub use crate::sdl3_storage::*;
}

pub mod version {
    pub use crate::sdl3_version::GetRevision as SDL_GetRevision;
    pub use crate::sdl3_version::GetVersion as SDL_GetVersion;
    pub use crate::sdl3_version::MAJOR_VERSION as SDL_MAJOR_VERSION;
    pub use crate::sdl3_version::MICRO_VERSION as SDL_MICRO_VERSION;
    pub use crate::sdl3_version::MINOR_VERSION as SDL_MINOR_VERSION;
    pub use crate::sdl3_version::VERSION as SDL_VERSION;
    pub use crate::sdl3_version::VERSIONNUM as SDL_VERSIONNUM;
    pub use crate::sdl3_version::VERSIONNUM_MAJOR as SDL_VERSIONNUM_MAJOR;
    pub use crate::sdl3_version::VERSIONNUM_MICRO as SDL_VERSIONNUM_MICRO;
    pub use crate::sdl3_version::VERSIONNUM_MINOR as SDL_VERSIONNUM_MINOR;
    pub use crate::sdl3_version::VERSION_ATLEAST as SDL_VERSION_ATLEAST;
    pub use crate::sdl3_version::*;
}

pub mod vulkan {
    pub use crate::sdl3_vulkan::Vulkan_CreateSurface as SDL_Vulkan_CreateSurface;
    pub use crate::sdl3_vulkan::Vulkan_DestroySurface as SDL_Vulkan_DestroySurface;
    pub use crate::sdl3_vulkan::Vulkan_GetInstanceExtensions as SDL_Vulkan_GetInstanceExtensions;
    pub use crate::sdl3_vulkan::Vulkan_GetPresentationSupport as SDL_Vulkan_GetPresentationSupport;
    pub use crate::sdl3_vulkan::Vulkan_GetVkGetInstanceProcAddr as SDL_Vulkan_GetVkGetInstanceProcAddr;
    pub use crate::sdl3_vulkan::Vulkan_LoadLibrary as SDL_Vulkan_LoadLibrary;
    pub use crate::sdl3_vulkan::Vulkan_UnloadLibrary as SDL_Vulkan_UnloadLibrary;
    pub use crate::sdl3_vulkan::*;
}

pub mod metal {
    pub use crate::sdl3_metal::MetalView as SDL_MetalView;
    pub use crate::sdl3_metal::Metal_CreateView as SDL_Metal_CreateView;
    pub use crate::sdl3_metal::Metal_DestroyView as SDL_Metal_DestroyView;
    pub use crate::sdl3_metal::Metal_GetLayer as SDL_Metal_GetLayer;
    pub use crate::sdl3_metal::*;
}

pub mod atomic {
    pub use crate::sdl3_atomic::AddAtomicInt as SDL_AddAtomicInt;
    pub use crate::sdl3_atomic::AddAtomicU32 as SDL_AddAtomicU32;
    pub use crate::sdl3_atomic::AtomicInt as SDL_AtomicInt;
    pub use crate::sdl3_atomic::AtomicU32 as SDL_AtomicU32;
    pub use crate::sdl3_atomic::CPUPauseInstruction as SDL_CPUPauseInstruction;
    pub use crate::sdl3_atomic::CompareAndSwapAtomicInt as SDL_CompareAndSwapAtomicInt;
    pub use crate::sdl3_atomic::CompareAndSwapAtomicPointer as SDL_CompareAndSwapAtomicPointer;
    pub use crate::sdl3_atomic::CompareAndSwapAtomicU32 as SDL_CompareAndSwapAtomicU32;
    pub use crate::sdl3_atomic::GetAtomicInt as SDL_GetAtomicInt;
    pub use crate::sdl3_atomic::GetAtomicPointer as SDL_GetAtomicPointer;
    pub use crate::sdl3_atomic::GetAtomicU32 as SDL_GetAtomicU32;
    pub use crate::sdl3_atomic::LockSpinlock as SDL_LockSpinlock;
    pub use crate::sdl3_atomic::MemoryBarrierAcquire as SDL_MemoryBarrierAcquire;
    pub use crate::sdl3_atomic::MemoryBarrierAcquireFunction as SDL_MemoryBarrierAcquireFunction;
    pub use crate::sdl3_atomic::MemoryBarrierRelease as SDL_MemoryBarrierRelease;
    pub use crate::sdl3_atomic::MemoryBarrierReleaseFunction as SDL_MemoryBarrierReleaseFunction;
    pub use crate::sdl3_atomic::SetAtomicInt as SDL_SetAtomicInt;
    pub use crate::sdl3_atomic::SetAtomicPointer as SDL_SetAtomicPointer;
    pub use crate::sdl3_atomic::SetAtomicU32 as SDL_SetAtomicU32;
    pub use crate::sdl3_atomic::SpinLock as SDL_SpinLock;
    pub use crate::sdl3_atomic::TryLockSpinlock as SDL_TryLockSpinlock;
    pub use crate::sdl3_atomic::UnlockSpinlock as SDL_UnlockSpinlock;
    pub use crate::sdl3_atomic::*;
}

pub mod asyncio {
    pub use crate::sdl3_asyncio::AsyncIO as SDL_AsyncIO;
    pub use crate::sdl3_asyncio::AsyncIOFromFile as SDL_AsyncIOFromFile;
    pub use crate::sdl3_asyncio::AsyncIOOutcome as SDL_AsyncIOOutcome;
    pub use crate::sdl3_asyncio::AsyncIOQueue as SDL_AsyncIOQueue;
    pub use crate::sdl3_asyncio::AsyncIOResult as SDL_AsyncIOResult;
    pub use crate::sdl3_asyncio::AsyncIOTaskType as SDL_AsyncIOTaskType;
    pub use crate::sdl3_asyncio::CloseAsyncIO as SDL_CloseAsyncIO;
    pub use crate::sdl3_asyncio::CreateAsyncIOQueue as SDL_CreateAsyncIOQueue;
    pub use crate::sdl3_asyncio::DestroyAsyncIOQueue as SDL_DestroyAsyncIOQueue;
    pub use crate::sdl3_asyncio::GetAsyncIOResult as SDL_GetAsyncIOResult;
    pub use crate::sdl3_asyncio::GetAsyncIOSize as SDL_GetAsyncIOSize;
    pub use crate::sdl3_asyncio::LoadFileAsync as SDL_LoadFileAsync;
    pub use crate::sdl3_asyncio::ReadAsyncIO as SDL_ReadAsyncIO;
    pub use crate::sdl3_asyncio::SignalAsyncIOQueue as SDL_SignalAsyncIOQueue;
    pub use crate::sdl3_asyncio::WaitAsyncIOResult as SDL_WaitAsyncIOResult;
    pub use crate::sdl3_asyncio::WriteAsyncIO as SDL_WriteAsyncIO;
    pub use crate::sdl3_asyncio::*;
}

pub mod assert {
    pub use crate::sdl3_assert::assert as SDL_assert;
    pub use crate::sdl3_assert::assert_always as SDL_assert_always;
    pub use crate::sdl3_assert::assert_release as SDL_assert_release;
    pub use crate::sdl3_assert::disabled_assert as SDL_disabled_assert;
    pub use crate::sdl3_assert::enabled_assert as SDL_enabled_assert;
    pub use crate::sdl3_assert::AssertBreakpoint as SDL_AssertBreakpoint;
    pub use crate::sdl3_assert::AssertData as SDL_AssertData;
    pub use crate::sdl3_assert::AssertState as SDL_AssertState;
    pub use crate::sdl3_assert::AssertionHandler as SDL_AssertionHandler;
    pub use crate::sdl3_assert::GetAssertionReport as SDL_GetAssertionReport;
    pub use crate::sdl3_assert::GetDefaultAssertionHandler as SDL_GetDefaultAssertionHandler;
    pub use crate::sdl3_assert::ReportAssertion as SDL_ReportAssertion;
    pub use crate::sdl3_assert::ResetAssertionReport as SDL_ResetAssertionReport;
    pub use crate::sdl3_assert::SetAssertionHandler as SDL_SetAssertionHandler;
    pub use crate::sdl3_assert::TriggerBreakpoint as SDL_TriggerBreakpoint;
    pub use crate::sdl3_assert::*;
}

pub mod blendmode {
    pub use crate::sdl3_blendmode::BlendFactor as SDL_BlendFactor;
    pub use crate::sdl3_blendmode::BlendMode as SDL_BlendMode;
    pub use crate::sdl3_blendmode::BlendModeFlag as SDL_BlendModeFlag;
    pub use crate::sdl3_blendmode::BlendOperation as SDL_BlendOperation;
    pub use crate::sdl3_blendmode::ComposeCustomBlendMode as SDL_ComposeCustomBlendMode;
    pub use crate::sdl3_blendmode::BLENDMODE_ADD as SDL_BLENDMODE_ADD;
    pub use crate::sdl3_blendmode::BLENDMODE_ADD_PREMULTIPLIED as SDL_BLENDMODE_ADD_PREMULTIPLIED;
    pub use crate::sdl3_blendmode::BLENDMODE_BLEND as SDL_BLENDMODE_BLEND;
    pub use crate::sdl3_blendmode::BLENDMODE_BLEND_PREMULTIPLIED as SDL_BLENDMODE_BLEND_PREMULTIPLIED;
    pub use crate::sdl3_blendmode::BLENDMODE_INVALID as SDL_BLENDMODE_INVALID;
    pub use crate::sdl3_blendmode::BLENDMODE_MOD as SDL_BLENDMODE_MOD;
    pub use crate::sdl3_blendmode::BLENDMODE_MUL as SDL_BLENDMODE_MUL;
    pub use crate::sdl3_blendmode::BLENDMODE_NONE as SDL_BLENDMODE_NONE;
    pub use crate::sdl3_blendmode::*;
}

pub mod bits {
    pub use crate::sdl3_bits::HasExactlyOneBitSet32 as SDL_HasExactlyOneBitSet32;
    pub use crate::sdl3_bits::MostSignificantBitIndex32 as SDL_MostSignificantBitIndex32;
    pub use crate::sdl3_bits::*;
}

pub mod endian {
    pub use crate::sdl3_endian::Swap16 as SDL_Swap16;
    pub use crate::sdl3_endian::Swap16BE as SDL_Swap16BE;
    pub use crate::sdl3_endian::Swap16LE as SDL_Swap16LE;
    pub use crate::sdl3_endian::Swap32 as SDL_Swap32;
    pub use crate::sdl3_endian::Swap32BE as SDL_Swap32BE;
    pub use crate::sdl3_endian::Swap32LE as SDL_Swap32LE;
    pub use crate::sdl3_endian::Swap64 as SDL_Swap64;
    pub use crate::sdl3_endian::Swap64BE as SDL_Swap64BE;
    pub use crate::sdl3_endian::Swap64LE as SDL_Swap64LE;
    pub use crate::sdl3_endian::SwapFloat as SDL_SwapFloat;
    pub use crate::sdl3_endian::SwapFloatBE as SDL_SwapFloatBE;
    pub use crate::sdl3_endian::SwapFloatLE as SDL_SwapFloatLE;
    pub use crate::sdl3_endian::BIG_ENDIAN as SDL_BIG_ENDIAN;
    pub use crate::sdl3_endian::BYTEORDER as SDL_BYTEORDER;
    pub use crate::sdl3_endian::LIL_ENDIAN as SDL_LIL_ENDIAN;
    pub use crate::sdl3_endian::*;
}

pub mod main {
    pub use crate::sdl3_main::main_func as SDL_main_func;
    pub use crate::sdl3_main::AppEvent as SDL_AppEvent;
    pub use crate::sdl3_main::AppInit as SDL_AppInit;
    pub use crate::sdl3_main::AppIterate as SDL_AppIterate;
    pub use crate::sdl3_main::AppQuit as SDL_AppQuit;
    pub use crate::sdl3_main::EnterAppMainCallbacks as SDL_EnterAppMainCallbacks;
    pub use crate::sdl3_main::GDKSuspendComplete as SDL_GDKSuspendComplete;
    pub use crate::sdl3_main::RegisterApp as SDL_RegisterApp;
    pub use crate::sdl3_main::RunApp as SDL_RunApp;
    pub use crate::sdl3_main::SetMainReady as SDL_SetMainReady;
    pub use crate::sdl3_main::UnregisterApp as SDL_UnregisterApp;
    pub use crate::sdl3_main::*;
}

pub mod guid {
    pub use crate::sdl3_guid::GUIDToString as SDL_GUIDToString;
    pub use crate::sdl3_guid::StringToGUID as SDL_StringToGUID;
    pub use crate::sdl3_guid::GUID as SDL_GUID;
    pub use crate::sdl3_guid::*;
}

pub mod hidapi {
    pub use crate::sdl3_hidapi::hid_ble_scan as SDL_hid_ble_scan;
    pub use crate::sdl3_hidapi::hid_bus_type as SDL_hid_bus_type;
    pub use crate::sdl3_hidapi::hid_close as SDL_hid_close;
    pub use crate::sdl3_hidapi::hid_device as SDL_hid_device;
    pub use crate::sdl3_hidapi::hid_device_change_count as SDL_hid_device_change_count;
    pub use crate::sdl3_hidapi::hid_device_info as SDL_hid_device_info;
    pub use crate::sdl3_hidapi::hid_enumerate as SDL_hid_enumerate;
    pub use crate::sdl3_hidapi::hid_exit as SDL_hid_exit;
    pub use crate::sdl3_hidapi::hid_free_enumeration as SDL_hid_free_enumeration;
    pub use crate::sdl3_hidapi::hid_get_device_info as SDL_hid_get_device_info;
    pub use crate::sdl3_hidapi::hid_get_feature_report as SDL_hid_get_feature_report;
    pub use crate::sdl3_hidapi::hid_get_indexed_string as SDL_hid_get_indexed_string;
    pub use crate::sdl3_hidapi::hid_get_input_report as SDL_hid_get_input_report;
    pub use crate::sdl3_hidapi::hid_get_manufacturer_string as SDL_hid_get_manufacturer_string;
    pub use crate::sdl3_hidapi::hid_get_product_string as SDL_hid_get_product_string;
    pub use crate::sdl3_hidapi::hid_get_properties as SDL_hid_get_properties;
    pub use crate::sdl3_hidapi::hid_get_report_descriptor as SDL_hid_get_report_descriptor;
    pub use crate::sdl3_hidapi::hid_get_serial_number_string as SDL_hid_get_serial_number_string;
    pub use crate::sdl3_hidapi::hid_init as SDL_hid_init;
    pub use crate::sdl3_hidapi::hid_open as SDL_hid_open;
    pub use crate::sdl3_hidapi::hid_open_path as SDL_hid_open_path;
    pub use crate::sdl3_hidapi::hid_read as SDL_hid_read;
    pub use crate::sdl3_hidapi::hid_read_timeout as SDL_hid_read_timeout;
    pub use crate::sdl3_hidapi::hid_send_feature_report as SDL_hid_send_feature_report;
    pub use crate::sdl3_hidapi::hid_set_nonblocking as SDL_hid_set_nonblocking;
    pub use crate::sdl3_hidapi::hid_write as SDL_hid_write;
    pub use crate::sdl3_hidapi::PROP_HIDAPI_LIBUSB_DEVICE_HANDLE_POINTER as SDL_PROP_HIDAPI_LIBUSB_DEVICE_HANDLE_POINTER;
    pub use crate::sdl3_hidapi::*;
}

pub mod haptic {
    pub use crate::sdl3_haptic::CloseHaptic as SDL_CloseHaptic;
    pub use crate::sdl3_haptic::CreateHapticEffect as SDL_CreateHapticEffect;
    pub use crate::sdl3_haptic::DestroyHapticEffect as SDL_DestroyHapticEffect;
    pub use crate::sdl3_haptic::GetHapticEffectStatus as SDL_GetHapticEffectStatus;
    pub use crate::sdl3_haptic::GetHapticFeatures as SDL_GetHapticFeatures;
    pub use crate::sdl3_haptic::GetHapticFromID as SDL_GetHapticFromID;
    pub use crate::sdl3_haptic::GetHapticID as SDL_GetHapticID;
    pub use crate::sdl3_haptic::GetHapticName as SDL_GetHapticName;
    pub use crate::sdl3_haptic::GetHapticNameForID as SDL_GetHapticNameForID;
    pub use crate::sdl3_haptic::GetHaptics as SDL_GetHaptics;
    pub use crate::sdl3_haptic::GetMaxHapticEffects as SDL_GetMaxHapticEffects;
    pub use crate::sdl3_haptic::GetMaxHapticEffectsPlaying as SDL_GetMaxHapticEffectsPlaying;
    pub use crate::sdl3_haptic::GetNumHapticAxes as SDL_GetNumHapticAxes;
    pub use crate::sdl3_haptic::Haptic as SDL_Haptic;
    pub use crate::sdl3_haptic::HapticCondition as SDL_HapticCondition;
    pub use crate::sdl3_haptic::HapticConstant as SDL_HapticConstant;
    pub use crate::sdl3_haptic::HapticCustom as SDL_HapticCustom;
    pub use crate::sdl3_haptic::HapticDirection as SDL_HapticDirection;
    pub use crate::sdl3_haptic::HapticDirectionType as SDL_HapticDirectionType;
    pub use crate::sdl3_haptic::HapticEffect as SDL_HapticEffect;
    pub use crate::sdl3_haptic::HapticEffectId as SDL_HapticEffectId;
    pub use crate::sdl3_haptic::HapticEffectSupported as SDL_HapticEffectSupported;
    pub use crate::sdl3_haptic::HapticID as SDL_HapticID;
    pub use crate::sdl3_haptic::HapticLeftRight as SDL_HapticLeftRight;
    pub use crate::sdl3_haptic::HapticPeriodic as SDL_HapticPeriodic;
    pub use crate::sdl3_haptic::HapticRamp as SDL_HapticRamp;
    pub use crate::sdl3_haptic::HapticRumbleSupported as SDL_HapticRumbleSupported;
    pub use crate::sdl3_haptic::HapticType as SDL_HapticType;
    pub use crate::sdl3_haptic::InitHapticRumble as SDL_InitHapticRumble;
    pub use crate::sdl3_haptic::IsJoystickHaptic as SDL_IsJoystickHaptic;
    pub use crate::sdl3_haptic::IsMouseHaptic as SDL_IsMouseHaptic;
    pub use crate::sdl3_haptic::OpenHaptic as SDL_OpenHaptic;
    pub use crate::sdl3_haptic::OpenHapticFromJoystick as SDL_OpenHapticFromJoystick;
    pub use crate::sdl3_haptic::OpenHapticFromMouse as SDL_OpenHapticFromMouse;
    pub use crate::sdl3_haptic::PauseHaptic as SDL_PauseHaptic;
    pub use crate::sdl3_haptic::PlayHapticRumble as SDL_PlayHapticRumble;
    pub use crate::sdl3_haptic::ResumeHaptic as SDL_ResumeHaptic;
    pub use crate::sdl3_haptic::RunHapticEffect as SDL_RunHapticEffect;
    pub use crate::sdl3_haptic::SetHapticAutocenter as SDL_SetHapticAutocenter;
    pub use crate::sdl3_haptic::SetHapticGain as SDL_SetHapticGain;
    pub use crate::sdl3_haptic::StopHapticEffect as SDL_StopHapticEffect;
    pub use crate::sdl3_haptic::StopHapticEffects as SDL_StopHapticEffects;
    pub use crate::sdl3_haptic::StopHapticRumble as SDL_StopHapticRumble;
    pub use crate::sdl3_haptic::UpdateHapticEffect as SDL_UpdateHapticEffect;
    pub use crate::sdl3_haptic::HAPTIC_AUTOCENTER as SDL_HAPTIC_AUTOCENTER;
    pub use crate::sdl3_haptic::HAPTIC_CONSTANT as SDL_HAPTIC_CONSTANT;
    pub use crate::sdl3_haptic::HAPTIC_CUSTOM as SDL_HAPTIC_CUSTOM;
    pub use crate::sdl3_haptic::HAPTIC_DAMPER as SDL_HAPTIC_DAMPER;
    pub use crate::sdl3_haptic::HAPTIC_FRICTION as SDL_HAPTIC_FRICTION;
    pub use crate::sdl3_haptic::HAPTIC_GAIN as SDL_HAPTIC_GAIN;
    pub use crate::sdl3_haptic::HAPTIC_INERTIA as SDL_HAPTIC_INERTIA;
    pub use crate::sdl3_haptic::HAPTIC_INFINITY as SDL_HAPTIC_INFINITY;
    pub use crate::sdl3_haptic::HAPTIC_LEFTRIGHT as SDL_HAPTIC_LEFTRIGHT;
    pub use crate::sdl3_haptic::HAPTIC_PAUSE as SDL_HAPTIC_PAUSE;
    pub use crate::sdl3_haptic::HAPTIC_RAMP as SDL_HAPTIC_RAMP;
    pub use crate::sdl3_haptic::HAPTIC_RESERVED1 as SDL_HAPTIC_RESERVED1;
    pub use crate::sdl3_haptic::HAPTIC_RESERVED2 as SDL_HAPTIC_RESERVED2;
    pub use crate::sdl3_haptic::HAPTIC_RESERVED3 as SDL_HAPTIC_RESERVED3;
    pub use crate::sdl3_haptic::HAPTIC_SAWTOOTHDOWN as SDL_HAPTIC_SAWTOOTHDOWN;
    pub use crate::sdl3_haptic::HAPTIC_SAWTOOTHUP as SDL_HAPTIC_SAWTOOTHUP;
    pub use crate::sdl3_haptic::HAPTIC_SINE as SDL_HAPTIC_SINE;
    pub use crate::sdl3_haptic::HAPTIC_SPRING as SDL_HAPTIC_SPRING;
    pub use crate::sdl3_haptic::HAPTIC_SQUARE as SDL_HAPTIC_SQUARE;
    pub use crate::sdl3_haptic::HAPTIC_STATUS as SDL_HAPTIC_STATUS;
    pub use crate::sdl3_haptic::HAPTIC_TRIANGLE as SDL_HAPTIC_TRIANGLE;
    pub use crate::sdl3_haptic::*;
}

pub mod process {
    pub use crate::sdl3_process::CreateProcess as SDL_CreateProcess;
    pub use crate::sdl3_process::CreateProcessWithProperties as SDL_CreateProcessWithProperties;
    pub use crate::sdl3_process::DestroyProcess as SDL_DestroyProcess;
    pub use crate::sdl3_process::GetProcessInput as SDL_GetProcessInput;
    pub use crate::sdl3_process::GetProcessOutput as SDL_GetProcessOutput;
    pub use crate::sdl3_process::GetProcessProperties as SDL_GetProcessProperties;
    pub use crate::sdl3_process::KillProcess as SDL_KillProcess;
    pub use crate::sdl3_process::Process as SDL_Process;
    pub use crate::sdl3_process::ProcessIO as SDL_ProcessIO;
    pub use crate::sdl3_process::ReadProcess as SDL_ReadProcess;
    pub use crate::sdl3_process::WaitProcess as SDL_WaitProcess;
    pub use crate::sdl3_process::PROP_PROCESS_BACKGROUND_BOOLEAN as SDL_PROP_PROCESS_BACKGROUND_BOOLEAN;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_ARGS_POINTER as SDL_PROP_PROCESS_CREATE_ARGS_POINTER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_BACKGROUND_BOOLEAN as SDL_PROP_PROCESS_CREATE_BACKGROUND_BOOLEAN;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_CMDLINE_STRING as SDL_PROP_PROCESS_CREATE_CMDLINE_STRING;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_ENVIRONMENT_POINTER as SDL_PROP_PROCESS_CREATE_ENVIRONMENT_POINTER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_STDERR_NUMBER as SDL_PROP_PROCESS_CREATE_STDERR_NUMBER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_STDERR_POINTER as SDL_PROP_PROCESS_CREATE_STDERR_POINTER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_STDERR_TO_STDOUT_BOOLEAN as SDL_PROP_PROCESS_CREATE_STDERR_TO_STDOUT_BOOLEAN;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_STDIN_NUMBER as SDL_PROP_PROCESS_CREATE_STDIN_NUMBER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_STDIN_POINTER as SDL_PROP_PROCESS_CREATE_STDIN_POINTER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_STDOUT_NUMBER as SDL_PROP_PROCESS_CREATE_STDOUT_NUMBER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_STDOUT_POINTER as SDL_PROP_PROCESS_CREATE_STDOUT_POINTER;
    pub use crate::sdl3_process::PROP_PROCESS_CREATE_WORKING_DIRECTORY_STRING as SDL_PROP_PROCESS_CREATE_WORKING_DIRECTORY_STRING;
    pub use crate::sdl3_process::PROP_PROCESS_PID_NUMBER as SDL_PROP_PROCESS_PID_NUMBER;
    pub use crate::sdl3_process::PROP_PROCESS_STDERR_POINTER as SDL_PROP_PROCESS_STDERR_POINTER;
    pub use crate::sdl3_process::PROP_PROCESS_STDIN_POINTER as SDL_PROP_PROCESS_STDIN_POINTER;
    pub use crate::sdl3_process::PROP_PROCESS_STDOUT_POINTER as SDL_PROP_PROCESS_STDOUT_POINTER;
    pub use crate::sdl3_process::*;
}

pub mod tray {
    pub use crate::sdl3_tray::ClickTrayEntry as SDL_ClickTrayEntry;
    pub use crate::sdl3_tray::CreateTray as SDL_CreateTray;
    pub use crate::sdl3_tray::CreateTrayMenu as SDL_CreateTrayMenu;
    pub use crate::sdl3_tray::CreateTraySubmenu as SDL_CreateTraySubmenu;
    pub use crate::sdl3_tray::DestroyTray as SDL_DestroyTray;
    pub use crate::sdl3_tray::GetTrayEntries as SDL_GetTrayEntries;
    pub use crate::sdl3_tray::GetTrayEntryChecked as SDL_GetTrayEntryChecked;
    pub use crate::sdl3_tray::GetTrayEntryEnabled as SDL_GetTrayEntryEnabled;
    pub use crate::sdl3_tray::GetTrayEntryLabel as SDL_GetTrayEntryLabel;
    pub use crate::sdl3_tray::GetTrayEntryParent as SDL_GetTrayEntryParent;
    pub use crate::sdl3_tray::GetTrayMenu as SDL_GetTrayMenu;
    pub use crate::sdl3_tray::GetTrayMenuParentEntry as SDL_GetTrayMenuParentEntry;
    pub use crate::sdl3_tray::GetTrayMenuParentTray as SDL_GetTrayMenuParentTray;
    pub use crate::sdl3_tray::GetTraySubmenu as SDL_GetTraySubmenu;
    pub use crate::sdl3_tray::InsertTrayEntryAt as SDL_InsertTrayEntryAt;
    pub use crate::sdl3_tray::RemoveTrayEntry as SDL_RemoveTrayEntry;
    pub use crate::sdl3_tray::SetTrayEntryCallback as SDL_SetTrayEntryCallback;
    pub use crate::sdl3_tray::SetTrayEntryChecked as SDL_SetTrayEntryChecked;
    pub use crate::sdl3_tray::SetTrayEntryEnabled as SDL_SetTrayEntryEnabled;
    pub use crate::sdl3_tray::SetTrayEntryLabel as SDL_SetTrayEntryLabel;
    pub use crate::sdl3_tray::SetTrayIcon as SDL_SetTrayIcon;
    pub use crate::sdl3_tray::SetTrayTooltip as SDL_SetTrayTooltip;
    pub use crate::sdl3_tray::Tray as SDL_Tray;
    pub use crate::sdl3_tray::TrayCallback as SDL_TrayCallback;
    pub use crate::sdl3_tray::TrayEntry as SDL_TrayEntry;
    pub use crate::sdl3_tray::TrayEntryFlag as SDL_TrayEntryFlag;
    pub use crate::sdl3_tray::TrayEntryFlags as SDL_TrayEntryFlags;
    pub use crate::sdl3_tray::TrayMenu as SDL_TrayMenu;
    pub use crate::sdl3_tray::UpdateTrays as SDL_UpdateTrays;
    pub use crate::sdl3_tray::TRAYENTRY_BUTTON as SDL_TRAYENTRY_BUTTON;
    pub use crate::sdl3_tray::TRAYENTRY_CHECKBOX as SDL_TRAYENTRY_CHECKBOX;
    pub use crate::sdl3_tray::TRAYENTRY_CHECKED as SDL_TRAYENTRY_CHECKED;
    pub use crate::sdl3_tray::TRAYENTRY_DISABLED as SDL_TRAYENTRY_DISABLED;
    pub use crate::sdl3_tray::TRAYENTRY_SUBMENU as SDL_TRAYENTRY_SUBMENU;
    pub use crate::sdl3_tray::*;
}

pub mod render {
    pub use crate::sdl3_render::AddVulkanRenderSemaphores as SDL_AddVulkanRenderSemaphores;
    pub use crate::sdl3_render::ConvertEventToRenderCoordinates as SDL_ConvertEventToRenderCoordinates;
    pub use crate::sdl3_render::CreateGPURenderState as SDL_CreateGPURenderState;
    pub use crate::sdl3_render::CreateGPURenderer as SDL_CreateGPURenderer;
    pub use crate::sdl3_render::CreateRenderer as SDL_CreateRenderer;
    pub use crate::sdl3_render::CreateRendererWithProperties as SDL_CreateRendererWithProperties;
    pub use crate::sdl3_render::CreateSoftwareRenderer as SDL_CreateSoftwareRenderer;
    pub use crate::sdl3_render::CreateTexture as SDL_CreateTexture;
    pub use crate::sdl3_render::CreateTextureFromSurface as SDL_CreateTextureFromSurface;
    pub use crate::sdl3_render::CreateTextureWithProperties as SDL_CreateTextureWithProperties;
    pub use crate::sdl3_render::CreateWindowAndRenderer as SDL_CreateWindowAndRenderer;
    pub use crate::sdl3_render::DestroyGPURenderState as SDL_DestroyGPURenderState;
    pub use crate::sdl3_render::DestroyRenderer as SDL_DestroyRenderer;
    pub use crate::sdl3_render::DestroyTexture as SDL_DestroyTexture;
    pub use crate::sdl3_render::FlushRenderer as SDL_FlushRenderer;
    pub use crate::sdl3_render::GPURenderState as SDL_GPURenderState;
    pub use crate::sdl3_render::GPURenderStateCreateInfo as SDL_GPURenderStateCreateInfo;
    pub use crate::sdl3_render::GetCurrentRenderOutputSize as SDL_GetCurrentRenderOutputSize;
    pub use crate::sdl3_render::GetDefaultTextureScaleMode as SDL_GetDefaultTextureScaleMode;
    pub use crate::sdl3_render::GetGPURendererDevice as SDL_GetGPURendererDevice;
    pub use crate::sdl3_render::GetNumRenderDrivers as SDL_GetNumRenderDrivers;
    pub use crate::sdl3_render::GetRenderClipRect as SDL_GetRenderClipRect;
    pub use crate::sdl3_render::GetRenderColorScale as SDL_GetRenderColorScale;
    pub use crate::sdl3_render::GetRenderDrawBlendMode as SDL_GetRenderDrawBlendMode;
    pub use crate::sdl3_render::GetRenderDrawColor as SDL_GetRenderDrawColor;
    pub use crate::sdl3_render::GetRenderDrawColorFloat as SDL_GetRenderDrawColorFloat;
    pub use crate::sdl3_render::GetRenderDriver as SDL_GetRenderDriver;
    pub use crate::sdl3_render::GetRenderLogicalPresentation as SDL_GetRenderLogicalPresentation;
    pub use crate::sdl3_render::GetRenderLogicalPresentationRect as SDL_GetRenderLogicalPresentationRect;
    pub use crate::sdl3_render::GetRenderMetalCommandEncoder as SDL_GetRenderMetalCommandEncoder;
    pub use crate::sdl3_render::GetRenderMetalLayer as SDL_GetRenderMetalLayer;
    pub use crate::sdl3_render::GetRenderOutputSize as SDL_GetRenderOutputSize;
    pub use crate::sdl3_render::GetRenderSafeArea as SDL_GetRenderSafeArea;
    pub use crate::sdl3_render::GetRenderScale as SDL_GetRenderScale;
    pub use crate::sdl3_render::GetRenderTarget as SDL_GetRenderTarget;
    pub use crate::sdl3_render::GetRenderTextureAddressMode as SDL_GetRenderTextureAddressMode;
    pub use crate::sdl3_render::GetRenderVSync as SDL_GetRenderVSync;
    pub use crate::sdl3_render::GetRenderViewport as SDL_GetRenderViewport;
    pub use crate::sdl3_render::GetRenderWindow as SDL_GetRenderWindow;
    pub use crate::sdl3_render::GetRenderer as SDL_GetRenderer;
    pub use crate::sdl3_render::GetRendererFromTexture as SDL_GetRendererFromTexture;
    pub use crate::sdl3_render::GetRendererName as SDL_GetRendererName;
    pub use crate::sdl3_render::GetRendererProperties as SDL_GetRendererProperties;
    pub use crate::sdl3_render::GetTextureAlphaMod as SDL_GetTextureAlphaMod;
    pub use crate::sdl3_render::GetTextureAlphaModFloat as SDL_GetTextureAlphaModFloat;
    pub use crate::sdl3_render::GetTextureBlendMode as SDL_GetTextureBlendMode;
    pub use crate::sdl3_render::GetTextureColorMod as SDL_GetTextureColorMod;
    pub use crate::sdl3_render::GetTextureColorModFloat as SDL_GetTextureColorModFloat;
    pub use crate::sdl3_render::GetTexturePalette as SDL_GetTexturePalette;
    pub use crate::sdl3_render::GetTextureProperties as SDL_GetTextureProperties;
    pub use crate::sdl3_render::GetTextureScaleMode as SDL_GetTextureScaleMode;
    pub use crate::sdl3_render::GetTextureSize as SDL_GetTextureSize;
    pub use crate::sdl3_render::LockTexture as SDL_LockTexture;
    pub use crate::sdl3_render::LockTextureToSurface as SDL_LockTextureToSurface;
    pub use crate::sdl3_render::RenderClear as SDL_RenderClear;
    pub use crate::sdl3_render::RenderClipEnabled as SDL_RenderClipEnabled;
    pub use crate::sdl3_render::RenderCoordinatesFromWindow as SDL_RenderCoordinatesFromWindow;
    pub use crate::sdl3_render::RenderCoordinatesToWindow as SDL_RenderCoordinatesToWindow;
    pub use crate::sdl3_render::RenderDebugText as SDL_RenderDebugText;
    pub use crate::sdl3_render::RenderDebugTextFormat as SDL_RenderDebugTextFormat;
    pub use crate::sdl3_render::RenderFillRect as SDL_RenderFillRect;
    pub use crate::sdl3_render::RenderFillRects as SDL_RenderFillRects;
    pub use crate::sdl3_render::RenderGeometry as SDL_RenderGeometry;
    pub use crate::sdl3_render::RenderGeometryRaw as SDL_RenderGeometryRaw;
    pub use crate::sdl3_render::RenderLine as SDL_RenderLine;
    pub use crate::sdl3_render::RenderLines as SDL_RenderLines;
    pub use crate::sdl3_render::RenderPoint as SDL_RenderPoint;
    pub use crate::sdl3_render::RenderPoints as SDL_RenderPoints;
    pub use crate::sdl3_render::RenderPresent as SDL_RenderPresent;
    pub use crate::sdl3_render::RenderReadPixels as SDL_RenderReadPixels;
    pub use crate::sdl3_render::RenderRect as SDL_RenderRect;
    pub use crate::sdl3_render::RenderRects as SDL_RenderRects;
    pub use crate::sdl3_render::RenderTexture as SDL_RenderTexture;
    pub use crate::sdl3_render::RenderTexture9Grid as SDL_RenderTexture9Grid;
    pub use crate::sdl3_render::RenderTexture9GridTiled as SDL_RenderTexture9GridTiled;
    pub use crate::sdl3_render::RenderTextureAffine as SDL_RenderTextureAffine;
    pub use crate::sdl3_render::RenderTextureRotated as SDL_RenderTextureRotated;
    pub use crate::sdl3_render::RenderTextureTiled as SDL_RenderTextureTiled;
    pub use crate::sdl3_render::RenderViewportSet as SDL_RenderViewportSet;
    pub use crate::sdl3_render::Renderer as SDL_Renderer;
    pub use crate::sdl3_render::RendererLogicalPresentation as SDL_RendererLogicalPresentation;
    pub use crate::sdl3_render::SetDefaultTextureScaleMode as SDL_SetDefaultTextureScaleMode;
    pub use crate::sdl3_render::SetGPURenderState as SDL_SetGPURenderState;
    pub use crate::sdl3_render::SetGPURenderStateFragmentUniforms as SDL_SetGPURenderStateFragmentUniforms;
    pub use crate::sdl3_render::SetRenderClipRect as SDL_SetRenderClipRect;
    pub use crate::sdl3_render::SetRenderColorScale as SDL_SetRenderColorScale;
    pub use crate::sdl3_render::SetRenderDrawBlendMode as SDL_SetRenderDrawBlendMode;
    pub use crate::sdl3_render::SetRenderDrawColor as SDL_SetRenderDrawColor;
    pub use crate::sdl3_render::SetRenderDrawColorFloat as SDL_SetRenderDrawColorFloat;
    pub use crate::sdl3_render::SetRenderLogicalPresentation as SDL_SetRenderLogicalPresentation;
    pub use crate::sdl3_render::SetRenderScale as SDL_SetRenderScale;
    pub use crate::sdl3_render::SetRenderTarget as SDL_SetRenderTarget;
    pub use crate::sdl3_render::SetRenderTextureAddressMode as SDL_SetRenderTextureAddressMode;
    pub use crate::sdl3_render::SetRenderVSync as SDL_SetRenderVSync;
    pub use crate::sdl3_render::SetRenderViewport as SDL_SetRenderViewport;
    pub use crate::sdl3_render::SetTextureAlphaMod as SDL_SetTextureAlphaMod;
    pub use crate::sdl3_render::SetTextureAlphaModFloat as SDL_SetTextureAlphaModFloat;
    pub use crate::sdl3_render::SetTextureBlendMode as SDL_SetTextureBlendMode;
    pub use crate::sdl3_render::SetTextureColorMod as SDL_SetTextureColorMod;
    pub use crate::sdl3_render::SetTextureColorModFloat as SDL_SetTextureColorModFloat;
    pub use crate::sdl3_render::SetTexturePalette as SDL_SetTexturePalette;
    pub use crate::sdl3_render::SetTextureScaleMode as SDL_SetTextureScaleMode;
    pub use crate::sdl3_render::Texture as SDL_Texture;
    pub use crate::sdl3_render::TextureAccess as SDL_TextureAccess;
    pub use crate::sdl3_render::TextureAddressMode as SDL_TextureAddressMode;
    pub use crate::sdl3_render::UnlockTexture as SDL_UnlockTexture;
    pub use crate::sdl3_render::UpdateNVTexture as SDL_UpdateNVTexture;
    pub use crate::sdl3_render::UpdateTexture as SDL_UpdateTexture;
    pub use crate::sdl3_render::UpdateYUVTexture as SDL_UpdateYUVTexture;
    pub use crate::sdl3_render::Vertex as SDL_Vertex;
    pub use crate::sdl3_render::DEBUG_TEXT_FONT_CHARACTER_SIZE as SDL_DEBUG_TEXT_FONT_CHARACTER_SIZE;
    pub use crate::sdl3_render::GPU_RENDER as SDL_GPU_RENDER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_GPU_DEVICE_POINTER as SDL_PROP_RENDERER_CREATE_GPU_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_GPU_SHADERS_DXIL_BOOLEAN as SDL_PROP_RENDERER_CREATE_GPU_SHADERS_DXIL_BOOLEAN;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_GPU_SHADERS_MSL_BOOLEAN as SDL_PROP_RENDERER_CREATE_GPU_SHADERS_MSL_BOOLEAN;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_GPU_SHADERS_SPIRV_BOOLEAN as SDL_PROP_RENDERER_CREATE_GPU_SHADERS_SPIRV_BOOLEAN;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_NAME_STRING as SDL_PROP_RENDERER_CREATE_NAME_STRING;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_OUTPUT_COLORSPACE_NUMBER as SDL_PROP_RENDERER_CREATE_OUTPUT_COLORSPACE_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_PRESENT_VSYNC_NUMBER as SDL_PROP_RENDERER_CREATE_PRESENT_VSYNC_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_SURFACE_POINTER as SDL_PROP_RENDERER_CREATE_SURFACE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_VULKAN_DEVICE_POINTER as SDL_PROP_RENDERER_CREATE_VULKAN_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER as SDL_PROP_RENDERER_CREATE_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_VULKAN_INSTANCE_POINTER as SDL_PROP_RENDERER_CREATE_VULKAN_INSTANCE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_VULKAN_PHYSICAL_DEVICE_POINTER as SDL_PROP_RENDERER_CREATE_VULKAN_PHYSICAL_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER as SDL_PROP_RENDERER_CREATE_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_VULKAN_SURFACE_NUMBER as SDL_PROP_RENDERER_CREATE_VULKAN_SURFACE_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_CREATE_WINDOW_POINTER as SDL_PROP_RENDERER_CREATE_WINDOW_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_D3D11_DEVICE_POINTER as SDL_PROP_RENDERER_D3D11_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_D3D11_SWAPCHAIN_POINTER as SDL_PROP_RENDERER_D3D11_SWAPCHAIN_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_D3D12_COMMAND_QUEUE_POINTER as SDL_PROP_RENDERER_D3D12_COMMAND_QUEUE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_D3D12_DEVICE_POINTER as SDL_PROP_RENDERER_D3D12_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_D3D12_SWAPCHAIN_POINTER as SDL_PROP_RENDERER_D3D12_SWAPCHAIN_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_D3D9_DEVICE_POINTER as SDL_PROP_RENDERER_D3D9_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_GPU_DEVICE_POINTER as SDL_PROP_RENDERER_GPU_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_HDR_ENABLED_BOOLEAN as SDL_PROP_RENDERER_HDR_ENABLED_BOOLEAN;
    pub use crate::sdl3_render::PROP_RENDERER_HDR_HEADROOM_FLOAT as SDL_PROP_RENDERER_HDR_HEADROOM_FLOAT;
    pub use crate::sdl3_render::PROP_RENDERER_MAX_TEXTURE_SIZE_NUMBER as SDL_PROP_RENDERER_MAX_TEXTURE_SIZE_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_NAME_STRING as SDL_PROP_RENDERER_NAME_STRING;
    pub use crate::sdl3_render::PROP_RENDERER_OUTPUT_COLORSPACE_NUMBER as SDL_PROP_RENDERER_OUTPUT_COLORSPACE_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_SDR_WHITE_POINT_FLOAT as SDL_PROP_RENDERER_SDR_WHITE_POINT_FLOAT;
    pub use crate::sdl3_render::PROP_RENDERER_SURFACE_POINTER as SDL_PROP_RENDERER_SURFACE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_TEXTURE_FORMATS_POINTER as SDL_PROP_RENDERER_TEXTURE_FORMATS_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_TEXTURE_WRAPPING_BOOLEAN as SDL_PROP_RENDERER_TEXTURE_WRAPPING_BOOLEAN;
    pub use crate::sdl3_render::PROP_RENDERER_VSYNC_NUMBER as SDL_PROP_RENDERER_VSYNC_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_VULKAN_DEVICE_POINTER as SDL_PROP_RENDERER_VULKAN_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER as SDL_PROP_RENDERER_VULKAN_GRAPHICS_QUEUE_FAMILY_INDEX_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_VULKAN_INSTANCE_POINTER as SDL_PROP_RENDERER_VULKAN_INSTANCE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_VULKAN_PHYSICAL_DEVICE_POINTER as SDL_PROP_RENDERER_VULKAN_PHYSICAL_DEVICE_POINTER;
    pub use crate::sdl3_render::PROP_RENDERER_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER as SDL_PROP_RENDERER_VULKAN_PRESENT_QUEUE_FAMILY_INDEX_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_VULKAN_SURFACE_NUMBER as SDL_PROP_RENDERER_VULKAN_SURFACE_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_VULKAN_SWAPCHAIN_IMAGE_COUNT_NUMBER as SDL_PROP_RENDERER_VULKAN_SWAPCHAIN_IMAGE_COUNT_NUMBER;
    pub use crate::sdl3_render::PROP_RENDERER_WINDOW_POINTER as SDL_PROP_RENDERER_WINDOW_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_ACCESS_NUMBER as SDL_PROP_TEXTURE_ACCESS_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_COLORSPACE_NUMBER as SDL_PROP_TEXTURE_COLORSPACE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_ACCESS_NUMBER as SDL_PROP_TEXTURE_CREATE_ACCESS_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_COLORSPACE_NUMBER as SDL_PROP_TEXTURE_CREATE_COLORSPACE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_D3D11_TEXTURE_POINTER as SDL_PROP_TEXTURE_CREATE_D3D11_TEXTURE_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_D3D11_TEXTURE_U_POINTER as SDL_PROP_TEXTURE_CREATE_D3D11_TEXTURE_U_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_D3D11_TEXTURE_V_POINTER as SDL_PROP_TEXTURE_CREATE_D3D11_TEXTURE_V_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_D3D12_TEXTURE_POINTER as SDL_PROP_TEXTURE_CREATE_D3D12_TEXTURE_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_D3D12_TEXTURE_U_POINTER as SDL_PROP_TEXTURE_CREATE_D3D12_TEXTURE_U_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_D3D12_TEXTURE_V_POINTER as SDL_PROP_TEXTURE_CREATE_D3D12_TEXTURE_V_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_FORMAT_NUMBER as SDL_PROP_TEXTURE_CREATE_FORMAT_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_GPU_TEXTURE_POINTER as SDL_PROP_TEXTURE_CREATE_GPU_TEXTURE_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_GPU_TEXTURE_UV_POINTER as SDL_PROP_TEXTURE_CREATE_GPU_TEXTURE_UV_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_GPU_TEXTURE_U_POINTER as SDL_PROP_TEXTURE_CREATE_GPU_TEXTURE_U_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_GPU_TEXTURE_V_POINTER as SDL_PROP_TEXTURE_CREATE_GPU_TEXTURE_V_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_HDR_HEADROOM_FLOAT as SDL_PROP_TEXTURE_CREATE_HDR_HEADROOM_FLOAT;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_HEIGHT_NUMBER as SDL_PROP_TEXTURE_CREATE_HEIGHT_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_METAL_PIXELBUFFER_POINTER as SDL_PROP_TEXTURE_CREATE_METAL_PIXELBUFFER_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_UV_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_UV_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_U_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_U_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_V_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGLES2_TEXTURE_V_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGL_TEXTURE_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGL_TEXTURE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGL_TEXTURE_UV_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGL_TEXTURE_UV_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGL_TEXTURE_U_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGL_TEXTURE_U_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_OPENGL_TEXTURE_V_NUMBER as SDL_PROP_TEXTURE_CREATE_OPENGL_TEXTURE_V_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_PALETTE_POINTER as SDL_PROP_TEXTURE_CREATE_PALETTE_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_SDR_WHITE_POINT_FLOAT as SDL_PROP_TEXTURE_CREATE_SDR_WHITE_POINT_FLOAT;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_VULKAN_LAYOUT_NUMBER as SDL_PROP_TEXTURE_CREATE_VULKAN_LAYOUT_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_VULKAN_TEXTURE_NUMBER as SDL_PROP_TEXTURE_CREATE_VULKAN_TEXTURE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_CREATE_WIDTH_NUMBER as SDL_PROP_TEXTURE_CREATE_WIDTH_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_D3D11_TEXTURE_POINTER as SDL_PROP_TEXTURE_D3D11_TEXTURE_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_D3D11_TEXTURE_U_POINTER as SDL_PROP_TEXTURE_D3D11_TEXTURE_U_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_D3D11_TEXTURE_V_POINTER as SDL_PROP_TEXTURE_D3D11_TEXTURE_V_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_D3D12_TEXTURE_POINTER as SDL_PROP_TEXTURE_D3D12_TEXTURE_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_D3D12_TEXTURE_U_POINTER as SDL_PROP_TEXTURE_D3D12_TEXTURE_U_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_D3D12_TEXTURE_V_POINTER as SDL_PROP_TEXTURE_D3D12_TEXTURE_V_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_FORMAT_NUMBER as SDL_PROP_TEXTURE_FORMAT_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_GPU_TEXTURE_POINTER as SDL_PROP_TEXTURE_GPU_TEXTURE_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_GPU_TEXTURE_UV_POINTER as SDL_PROP_TEXTURE_GPU_TEXTURE_UV_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_GPU_TEXTURE_U_POINTER as SDL_PROP_TEXTURE_GPU_TEXTURE_U_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_GPU_TEXTURE_V_POINTER as SDL_PROP_TEXTURE_GPU_TEXTURE_V_POINTER;
    pub use crate::sdl3_render::PROP_TEXTURE_HDR_HEADROOM_FLOAT as SDL_PROP_TEXTURE_HDR_HEADROOM_FLOAT;
    pub use crate::sdl3_render::PROP_TEXTURE_HEIGHT_NUMBER as SDL_PROP_TEXTURE_HEIGHT_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGLES2_TEXTURE_NUMBER as SDL_PROP_TEXTURE_OPENGLES2_TEXTURE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGLES2_TEXTURE_TARGET_NUMBER as SDL_PROP_TEXTURE_OPENGLES2_TEXTURE_TARGET_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGLES2_TEXTURE_UV_NUMBER as SDL_PROP_TEXTURE_OPENGLES2_TEXTURE_UV_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGLES2_TEXTURE_U_NUMBER as SDL_PROP_TEXTURE_OPENGLES2_TEXTURE_U_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGLES2_TEXTURE_V_NUMBER as SDL_PROP_TEXTURE_OPENGLES2_TEXTURE_V_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGL_TEXTURE_NUMBER as SDL_PROP_TEXTURE_OPENGL_TEXTURE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGL_TEXTURE_TARGET_NUMBER as SDL_PROP_TEXTURE_OPENGL_TEXTURE_TARGET_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGL_TEXTURE_UV_NUMBER as SDL_PROP_TEXTURE_OPENGL_TEXTURE_UV_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGL_TEXTURE_U_NUMBER as SDL_PROP_TEXTURE_OPENGL_TEXTURE_U_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGL_TEXTURE_V_NUMBER as SDL_PROP_TEXTURE_OPENGL_TEXTURE_V_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGL_TEX_H_FLOAT as SDL_PROP_TEXTURE_OPENGL_TEX_H_FLOAT;
    pub use crate::sdl3_render::PROP_TEXTURE_OPENGL_TEX_W_FLOAT as SDL_PROP_TEXTURE_OPENGL_TEX_W_FLOAT;
    pub use crate::sdl3_render::PROP_TEXTURE_SDR_WHITE_POINT_FLOAT as SDL_PROP_TEXTURE_SDR_WHITE_POINT_FLOAT;
    pub use crate::sdl3_render::PROP_TEXTURE_VULKAN_TEXTURE_NUMBER as SDL_PROP_TEXTURE_VULKAN_TEXTURE_NUMBER;
    pub use crate::sdl3_render::PROP_TEXTURE_WIDTH_NUMBER as SDL_PROP_TEXTURE_WIDTH_NUMBER;
    pub use crate::sdl3_render::RENDERER_VSYNC_ADAPTIVE as SDL_RENDERER_VSYNC_ADAPTIVE;
    pub use crate::sdl3_render::RENDERER_VSYNC_DISABLED as SDL_RENDERER_VSYNC_DISABLED;
    pub use crate::sdl3_render::SOFTWARE_RENDERER as SDL_SOFTWARE_RENDERER;
    pub use crate::sdl3_render::*;
}

pub mod mutex {
    pub use crate::sdl3_mutex::BroadcastCondition as SDL_BroadcastCondition;
    pub use crate::sdl3_mutex::Condition as SDL_Condition;
    pub use crate::sdl3_mutex::CreateCondition as SDL_CreateCondition;
    pub use crate::sdl3_mutex::CreateMutex as SDL_CreateMutex;
    pub use crate::sdl3_mutex::CreateRWLock as SDL_CreateRWLock;
    pub use crate::sdl3_mutex::CreateSemaphore as SDL_CreateSemaphore;
    pub use crate::sdl3_mutex::DestroyCondition as SDL_DestroyCondition;
    pub use crate::sdl3_mutex::DestroyMutex as SDL_DestroyMutex;
    pub use crate::sdl3_mutex::DestroyRWLock as SDL_DestroyRWLock;
    pub use crate::sdl3_mutex::DestroySemaphore as SDL_DestroySemaphore;
    pub use crate::sdl3_mutex::GetSemaphoreValue as SDL_GetSemaphoreValue;
    pub use crate::sdl3_mutex::InitState as SDL_InitState;
    pub use crate::sdl3_mutex::InitStatus as SDL_InitStatus;
    pub use crate::sdl3_mutex::LockMutex as SDL_LockMutex;
    pub use crate::sdl3_mutex::LockRWLockForReading as SDL_LockRWLockForReading;
    pub use crate::sdl3_mutex::LockRWLockForWriting as SDL_LockRWLockForWriting;
    pub use crate::sdl3_mutex::Mutex as SDL_Mutex;
    pub use crate::sdl3_mutex::RWLock as SDL_RWLock;
    pub use crate::sdl3_mutex::Semaphore as SDL_Semaphore;
    pub use crate::sdl3_mutex::SetInitialized as SDL_SetInitialized;
    pub use crate::sdl3_mutex::ShouldInit as SDL_ShouldInit;
    pub use crate::sdl3_mutex::ShouldQuit as SDL_ShouldQuit;
    pub use crate::sdl3_mutex::SignalCondition as SDL_SignalCondition;
    pub use crate::sdl3_mutex::SignalSemaphore as SDL_SignalSemaphore;
    pub use crate::sdl3_mutex::TryLockMutex as SDL_TryLockMutex;
    pub use crate::sdl3_mutex::TryLockRWLockForReading as SDL_TryLockRWLockForReading;
    pub use crate::sdl3_mutex::TryLockRWLockForWriting as SDL_TryLockRWLockForWriting;
    pub use crate::sdl3_mutex::TryWaitSemaphore as SDL_TryWaitSemaphore;
    pub use crate::sdl3_mutex::UnlockMutex as SDL_UnlockMutex;
    pub use crate::sdl3_mutex::UnlockRWLock as SDL_UnlockRWLock;
    pub use crate::sdl3_mutex::WaitCondition as SDL_WaitCondition;
    pub use crate::sdl3_mutex::WaitConditionTimeout as SDL_WaitConditionTimeout;
    pub use crate::sdl3_mutex::WaitSemaphore as SDL_WaitSemaphore;
    pub use crate::sdl3_mutex::WaitSemaphoreTimeout as SDL_WaitSemaphoreTimeout;
    pub use crate::sdl3_mutex::*;
}

/// Subpackage `image` bindings.
pub mod image {
    pub use crate::image::*;
}

/// Subpackage `mixer` bindings.
pub mod mixer {
    pub use crate::mixer::*;
}

/// Subpackage `ttf` bindings.
pub mod ttf {
    pub use crate::ttf::*;
}

/// Subpackage `net` bindings.
pub mod net {
    pub use crate::net::*;
}
