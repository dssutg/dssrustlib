use super::*;

#[test]
fn shader_format_flags_and_debug() {
    let default_format = ShaderFormat::default();
    assert!(
        default_format == ShaderFormat::INVALID,
        "default is invalid"
    );
    assert!(default_format.0 == 0, "invalid bits are zero");
    assert!(ShaderFormat::SPIRV.0 == (1 << 1), "spirv bit");
    assert!(ShaderFormat::DXBC.0 == (1 << 2), "dxbc bit");
    assert!(ShaderFormat::MSL.0 == (1 << 4), "msl bit");
    let combined = ShaderFormat::SPIRV | ShaderFormat::DXIL;
    assert!(combined.0 == ((1 << 1) | (1 << 3)), "combined bits");
    let masked = combined & ShaderFormat::SPIRV;
    assert!(masked == ShaderFormat::SPIRV, "masked bits");
    let debug = format!("{:?}", combined);
    assert!(
        debug == format!("ShaderFormat({})", combined.0),
        "debug output: {}",
        debug
    );
    return;
}

#[test]
fn texture_usage_flags() {
    assert!(
        TextureUsage::default() == TextureUsage::INVALID,
        "default invalid"
    );
    assert!(TextureUsage::SAMPLER.0 .0 == (1 << 0), "sampler bit");
    assert!(
        TextureUsage::COLOR_TARGET.0 .0 == (1 << 1),
        "color target bit"
    );
    assert!(
        TextureUsage::DEPTH_STENCIL_TARGET.0 .0 == (1 << 2),
        "depth target bit"
    );
    assert!(
        TextureUsage::GRAPHICS_STORAGE_READ.0 .0 == (1 << 3),
        "graphics storage bit"
    );
    assert!(
        TextureUsage::COMPUTE_STORAGE_READ.0 .0 == (1 << 4),
        "compute storage read bit"
    );
    assert!(
        TextureUsage::COMPUTE_STORAGE_WRITE.0 .0 == (1 << 5),
        "compute storage write bit"
    );
    assert!(
        TextureUsage::COMPUTE_STORAGE_SIMULTANEOUS_READ_WRITE.0 .0 == (1 << 6),
        "simultaneous bit"
    );
    let combined = TextureUsage::SAMPLER | TextureUsage::COLOR_TARGET;
    assert!(combined.0 .0 == ((1 << 0) | (1 << 1)), "combined usage");
    let masked = combined & TextureUsage::COLOR_TARGET;
    assert!(masked == TextureUsage::COLOR_TARGET, "masked usage");
    return;
}

#[test]
fn buffer_and_color_flags() {
    assert!(
        BufferUsageFlags::default() == BufferUsageFlags::INVALID,
        "default invalid"
    );
    assert!(BufferUsageFlags::VERTEX.0 .0 == (1 << 0), "vertex bit");
    assert!(BufferUsageFlags::INDEX.0 .0 == (1 << 1), "index bit");
    assert!(BufferUsageFlags::INDIRECT.0 .0 == (1 << 2), "indirect bit");
    assert!(
        BufferUsageFlags::GRAPHICS_STORAGE_READ.0 .0 == (1 << 3),
        "graphics storage bit"
    );
    assert!(
        BufferUsageFlags::COMPUTE_STORAGE_READ.0 .0 == (1 << 4),
        "compute storage read bit"
    );
    assert!(
        BufferUsageFlags::COMPUTE_STORAGE_WRITE.0 .0 == (1 << 5),
        "compute storage write bit"
    );
    let combined = BufferUsageFlags::VERTEX | BufferUsageFlags::INDEX;
    assert!(combined.0 .0 == 3, "combined buffer flags");

    assert!(
        ColorComponentFlags::default() == ColorComponentFlags::INVALID,
        "default invalid"
    );
    assert!(ColorComponentFlags::R.0 .0 == 1, "red bit");
    assert!(ColorComponentFlags::G.0 .0 == 2, "green bit");
    assert!(ColorComponentFlags::B.0 .0 == 4, "blue bit");
    assert!(ColorComponentFlags::A.0 .0 == 8, "alpha bit");
    let rgba = ColorComponentFlags::R
        | ColorComponentFlags::G
        | ColorComponentFlags::B
        | ColorComponentFlags::A;
    assert!(rgba.0 .0 == 0x0f, "rgba mask");
    return;
}

#[test]
fn enum_defaults_and_conversions() {
    assert!(
        TextureFormat::default() == TextureFormat::Invalid,
        "format default"
    );
    assert!(
        TextureType::default() == TextureType::_2D,
        "texture type default"
    );
    assert!(
        SampleCount::default() == SampleCount::NoMultiSampling,
        "sample default"
    );
    assert!(
        ShaderStage::default() == ShaderStage::Vertex,
        "stage default"
    );
    assert!(
        PrimitiveType::default() == PrimitiveType::TriangleList,
        "primitive default"
    );
    assert!(FillMode::default() == FillMode::Fill, "fill default");
    assert!(CullMode::default() == CullMode::None, "cull default");
    assert!(
        FrontFace::default() == FrontFace::CounterClockwise,
        "front default"
    );
    assert!(
        CompareOp::default() == CompareOp::Invalid,
        "compare default"
    );
    assert!(
        StencilOp::default() == StencilOp::Invalid,
        "stencil default"
    );
    assert!(Filter::default() == Filter::Nearest, "filter default");
    assert!(
        SamplerMipmapMode::default() == SamplerMipmapMode::Nearest,
        "mipmap default"
    );
    assert!(
        SamplerAddressMode::default() == SamplerAddressMode::Repeat,
        "address default"
    );
    assert!(
        VertexInputRate::default() == VertexInputRate::Vertex,
        "input rate default"
    );
    assert!(
        BlendFactor::default() == BlendFactor::Invalid,
        "blend factor default"
    );
    assert!(BlendOp::default() == BlendOp::Invalid, "blend op default");
    assert!(
        PresentMode::default() == PresentMode::Vsync,
        "present default"
    );
    assert!(
        SwapchainComposition::default() == SwapchainComposition::Sdr,
        "composition default"
    );
    assert!(
        VertexElementFormat::default() == VertexElementFormat::Invalid,
        "element default"
    );

    assert!(
        TextureFormat::R8g8b8a8Unorm.to_raw() == raw::GPUTextureFormat::R8G8B8A8_UNORM,
        "r8g8b8a8 mapping"
    );
    assert!(
        TextureFormat::from_raw(raw::GPUTextureFormat::R16G16B16A16_FLOAT)
            == TextureFormat::R16g16b16a16Float,
        "float mapping"
    );
    assert!(
        TextureFormat::from_raw(raw::GPUTextureFormat::ASTC_12x12_FLOAT)
            == TextureFormat::Astc12x12Float,
        "astc mapping"
    );
    assert!(TextureFormat::Astc12x12Float as u32 == 104, "astc value");
    assert!(
        TextureFormat::D24UnormS8Uint.to_raw() == raw::GPUTextureFormat::D24_UNORM_S8_UINT,
        "depth mapping"
    );
    assert!(
        CompareOp::Less.to_raw() == raw::GPUCompareOp::LESS,
        "compare mapping"
    );
    assert!(
        BlendFactor::SrcAlpha.to_raw() == raw::GPUBlendFactor::SRC_ALPHA,
        "blend factor mapping"
    );
    assert!(
        BlendOp::Add.to_raw() == raw::GPUBlendOp::ADD,
        "blend op mapping"
    );
    assert!(
        TextureType::_3D.to_raw() == raw::GPUTextureType::D3,
        "texture type mapping"
    );
    assert!(
        SampleCount::MSAA4x.to_raw() == raw::GPUSampleCount::_4,
        "sample mapping"
    );
    assert!(
        VertexElementFormat::Float4.to_raw() == raw::GPUVertexElementFormat::FLOAT4,
        "vertex format mapping"
    );
    assert!(
        SamplerAddressMode::ClampToEdge.to_raw() == raw::GPUSamplerAddressMode::CLAMP_TO_EDGE,
        "address mapping"
    );
    return;
}

#[test]
fn viewport_builder() {
    let viewport = Viewport::new(1.0, 2.0, 300.0, 200.0, 0.25, 0.75);
    assert!(viewport.inner.x == 1.0, "viewport x");
    assert!(viewport.inner.y == 2.0, "viewport y");
    assert!(viewport.inner.w == 300.0, "viewport w");
    assert!(viewport.inner.h == 200.0, "viewport h");
    assert!(viewport.inner.min_depth == 0.25, "viewport min depth");
    assert!(viewport.inner.max_depth == 0.75, "viewport max depth");
    return;
}

#[test]
fn texture_create_info_builder() {
    let info = TextureCreateInfo::new()
        .with_type(TextureType::_3D)
        .with_format(TextureFormat::R8g8b8a8Unorm)
        .with_usage(TextureUsage::SAMPLER | TextureUsage::COLOR_TARGET)
        .with_width(64)
        .with_height(32)
        .with_layer_count_or_depth(8)
        .with_num_levels(4)
        .with_sample_count(SampleCount::MSAA4x);
    assert!(info.inner.r#type == raw::GPUTextureType::D3, "texture type");
    assert!(
        info.inner.format == raw::GPUTextureFormat::R8G8B8A8_UNORM,
        "format"
    );
    assert!(info.inner.usage.0 == 3, "usage bits");
    assert!(info.inner.width == 64, "width");
    assert!(info.inner.height == 32, "height");
    assert!(info.inner.layer_count_or_depth == 8, "depth");
    assert!(info.inner.num_levels == 4, "levels");
    assert!(
        info.inner.sample_count == raw::GPUSampleCount::_4,
        "samples"
    );
    return;
}

#[test]
fn sampler_create_info_builder() {
    let info = SamplerCreateInfo::new()
        .with_min_filter(Filter::Linear)
        .with_mag_filter(Filter::Linear)
        .with_mipmap_mode(SamplerMipmapMode::Linear)
        .with_address_mode_u(SamplerAddressMode::ClampToEdge)
        .with_address_mode_v(SamplerAddressMode::MirroredRepeat)
        .with_address_mode_w(SamplerAddressMode::Repeat)
        .with_mip_lod_bias(0.5)
        .with_max_anisotropy(8.0)
        .with_compare_op(CompareOp::LessOrEqual)
        .with_min_lod(0.0)
        .with_max_lod(4.0)
        .with_enable_anisotropy(true)
        .with_enable_compare(true);
    assert!(
        info.inner.min_filter == raw::GPUFilter::LINEAR,
        "min filter"
    );
    assert!(
        info.inner.mag_filter == raw::GPUFilter::LINEAR,
        "mag filter"
    );
    assert!(
        info.inner.mipmap_mode == raw::GPUSamplerMipmapMode::LINEAR,
        "mipmap mode"
    );
    assert!(
        info.inner.address_mode_u == raw::GPUSamplerAddressMode::CLAMP_TO_EDGE,
        "address u"
    );
    assert!(
        info.inner.address_mode_v == raw::GPUSamplerAddressMode::MIRRORED_REPEAT,
        "address v"
    );
    assert!(
        info.inner.address_mode_w == raw::GPUSamplerAddressMode::REPEAT,
        "address w"
    );
    assert!(info.inner.mip_lod_bias == 0.5, "bias");
    assert!(info.inner.max_anisotropy == 8.0, "anisotropy");
    assert!(
        info.inner.compare_op == raw::GPUCompareOp::LESS_OR_EQUAL,
        "compare"
    );
    assert!(info.inner.enable_anisotropy, "enable anisotropy");
    assert!(info.inner.enable_compare, "enable compare");
    return;
}

#[test]
fn pipeline_state_builders() {
    let blend = ColorTargetBlendState::new()
        .with_src_color_blendfactor(BlendFactor::SrcAlpha)
        .with_dst_color_blendfactor(BlendFactor::OneMinusSrcAlpha)
        .with_color_blend_op(BlendOp::Add)
        .with_src_alpha_blendfactor(BlendFactor::One)
        .with_dst_alpha_blendfactor(BlendFactor::Zero)
        .with_alpha_blend_op(BlendOp::Subtract)
        .with_color_write_mask(ColorComponentFlags::R | ColorComponentFlags::G)
        .with_enable_blend(true)
        .with_enable_color_write_mask(true);
    assert!(
        blend.inner.src_color_blendfactor == raw::GPUBlendFactor::SRC_ALPHA,
        "src color"
    );
    assert!(
        blend.inner.dst_color_blendfactor == raw::GPUBlendFactor::ONE_MINUS_SRC_ALPHA,
        "dst color"
    );
    assert!(
        blend.inner.color_blend_op == raw::GPUBlendOp::ADD,
        "color op"
    );
    assert!(
        blend.inner.src_alpha_blendfactor == raw::GPUBlendFactor::ONE,
        "src alpha"
    );
    assert!(
        blend.inner.dst_alpha_blendfactor == raw::GPUBlendFactor::ZERO,
        "dst alpha"
    );
    assert!(
        blend.inner.alpha_blend_op == raw::GPUBlendOp::SUBTRACT,
        "alpha op"
    );
    assert!(blend.inner.color_write_mask.0 == 3, "write mask");
    assert!(blend.inner.enable_blend, "enable blend");
    assert!(blend.inner.enable_color_write_mask, "enable mask");

    let target = ColorTargetDescription::new()
        .with_format(TextureFormat::B8g8r8a8Unorm)
        .with_blend_state(blend);
    assert!(
        target.inner.format == raw::GPUTextureFormat::B8G8R8A8_UNORM,
        "target format"
    );
    assert!(target.inner.blend_state.enable_blend, "blend state copied");

    let raster = RasterizerState::new()
        .with_fill_mode(FillMode::Line)
        .with_cull_mode(CullMode::Back)
        .with_front_face(FrontFace::Clockwise)
        .with_depth_bias_constant_factor(1.0)
        .with_depth_bias_clamp(2.0)
        .with_depth_slope_factor(3.0)
        .with_enable_depth_bias(true)
        .with_enable_depth_clip(true);
    assert!(
        raster.inner.fill_mode == raw::GPUFillMode::LINE,
        "fill mode"
    );
    assert!(
        raster.inner.cull_mode == raw::GPUCullMode::BACK,
        "cull mode"
    );
    assert!(
        raster.inner.front_face == raw::GPUFrontFace::CLOCKWISE,
        "front face"
    );
    assert!(
        raster.inner.depth_bias_constant_factor == 1.0,
        "bias constant"
    );
    assert!(raster.inner.depth_bias_clamp == 2.0, "bias clamp");
    assert!(raster.inner.depth_bias_slope_factor == 3.0, "slope factor");
    assert!(raster.inner.enable_depth_bias, "enable bias");
    assert!(raster.inner.enable_depth_clip, "enable clip");

    let multisample = MultisampleState::new()
        .with_sample_count(SampleCount::MSAA8x)
        .with_enable_alpha_to_coverage(true);
    assert!(
        multisample.inner.sample_count == raw::GPUSampleCount::_8,
        "sample count"
    );
    assert!(
        multisample.inner.enable_alpha_to_coverage,
        "alpha to coverage"
    );

    let stencil = StencilOpState::new()
        .with_fail_op(StencilOp::Zero)
        .with_pass_op(StencilOp::Replace)
        .with_depth_fail_op(StencilOp::IncrementAndWrap)
        .compare_op(CompareOp::Greater);
    assert!(stencil.inner.fail_op == raw::GPUStencilOp::ZERO, "fail op");
    assert!(
        stencil.inner.pass_op == raw::GPUStencilOp::REPLACE,
        "pass op"
    );
    assert!(
        stencil.inner.depth_fail_op == raw::GPUStencilOp::INCREMENT_AND_WRAP,
        "depth fail op"
    );
    assert!(
        stencil.inner.compare_op == raw::GPUCompareOp::GREATER,
        "compare op"
    );

    let depth = DepthStencilState::new()
        .with_compare_op(CompareOp::Always)
        .with_back_stencil_state(stencil)
        .with_front_stencil_state(StencilOpState::new().with_compare_op(CompareOp::Never))
        .with_compare_mask(0x0f)
        .with_write_mask(0xf0)
        .with_enable_depth_test(true)
        .with_enable_depth_write(true)
        .with_enable_stencil_test(true);
    assert!(
        depth.inner.compare_op == raw::GPUCompareOp::ALWAYS,
        "depth compare"
    );
    assert!(
        depth.inner.back_stencil_state.fail_op == raw::GPUStencilOp::ZERO,
        "back stencil"
    );
    assert!(
        depth.inner.front_stencil_state.compare_op == raw::GPUCompareOp::NEVER,
        "front stencil"
    );
    assert!(depth.inner.compare_mask == 0x0f, "compare mask");
    assert!(depth.inner.write_mask == 0xf0, "write mask");
    assert!(depth.inner.enable_depth_test, "enable depth test");
    assert!(depth.inner.enable_depth_write, "enable depth write");
    assert!(depth.inner.enable_stencil_test, "enable stencil test");

    let attribute = VertexAttribute::new()
        .with_location(2)
        .with_buffer_slot(1)
        .with_format(VertexElementFormat::Float3)
        .with_offset(12);
    assert!(attribute.inner.location == 2, "attribute location");
    assert!(attribute.inner.buffer_slot == 1, "attribute slot");
    assert!(
        attribute.inner.format == raw::GPUVertexElementFormat::FLOAT3,
        "attribute format"
    );
    assert!(attribute.inner.offset == 12, "attribute offset");

    let vertex_buffer = VertexBufferDescription::new()
        .with_slot(1)
        .with_pitch(32)
        .with_input_rate(VertexInputRate::Instance)
        .with_instance_step_rate(2);
    assert!(vertex_buffer.inner.slot == 1, "vertex slot");
    assert!(vertex_buffer.inner.pitch == 32, "vertex pitch");
    assert!(
        vertex_buffer.inner.input_rate == raw::GPUVertexInputRate::INSTANCE,
        "input rate"
    );
    assert!(vertex_buffer.inner.instance_step_rate == 2, "step rate");
    return;
}

#[test]
fn target_and_blit_info_builders() {
    let color_target = ColorTargetInfo::new()
        .with_load_op(LoadOp::CLEAR)
        .with_store_op(StoreOp::RESOLVE_AND_STORE)
        .with_clear_color(Color {
            r: 255,
            g: 128,
            b: 0,
            a: 255,
        })
        .with_mip_level(1)
        .with_layer_or_depth_plane(2)
        .with_resolve_mip_level(3)
        .with_resolve_layer(4)
        .with_cycle(true)
        .with_cycle_resolve_texture(true);
    assert!(
        color_target.inner.load_op == raw::GPULoadOp::CLEAR,
        "load op"
    );
    assert!(
        color_target.inner.store_op == raw::GPUStoreOp::RESOLVE_AND_STORE,
        "store op"
    );
    assert!(color_target.inner.clear_color.r == 1.0, "clear r");
    assert!(
        (color_target.inner.clear_color.g - 128.0 / 255.0).abs() < 1e-4,
        "clear g"
    );
    assert!(color_target.inner.clear_color.b == 0.0, "clear b");
    assert!(color_target.inner.clear_color.a == 1.0, "clear a");
    assert!(color_target.inner.mip_level == 1, "mip level");
    assert!(color_target.inner.layer_or_depth_plane == 2, "layer");
    assert!(color_target.inner.resolve_mip_level == 3, "resolve mip");
    assert!(color_target.inner.resolve_layer == 4, "resolve layer");
    assert!(color_target.inner.cycle, "cycle");
    assert!(color_target.inner.cycle_resolve_texture, "cycle resolve");

    let depth_target = DepthStencilTargetInfo::new()
        .with_clear_depth(0.5)
        .with_load_op(LoadOp::CLEAR)
        .with_store_op(StoreOp::STORE)
        .with_stencil_load_op(LoadOp::LOAD)
        .with_stencil_store_op(StoreOp::DONT_CARE)
        .with_cycle(true)
        .with_clear_stencil(7)
        .with_mip_level(1)
        .with_layer(2);
    assert!(depth_target.inner.clear_depth == 0.5, "clear depth");
    assert!(
        depth_target.inner.load_op == raw::GPULoadOp::CLEAR,
        "depth load"
    );
    assert!(
        depth_target.inner.store_op == raw::GPUStoreOp::STORE,
        "depth store"
    );
    assert!(
        depth_target.inner.stencil_load_op == raw::GPULoadOp::LOAD,
        "stencil load"
    );
    assert!(
        depth_target.inner.stencil_store_op == raw::GPUStoreOp::DONT_CARE,
        "stencil store"
    );
    assert!(depth_target.inner.cycle, "depth cycle");
    assert!(depth_target.inner.clear_stencil == 7, "clear stencil");
    assert!(depth_target.inner.mip_level == 1, "depth mip");
    assert!(depth_target.inner.layer == 2, "depth layer");

    let blit = BlitInfo::new()
        .with_source_region(1, 2, 3, 4, 5)
        .with_source_mip(2)
        .with_destination_region(3, 4, 5, 6, 7)
        .with_destination_mip(1)
        .with_load_op(LoadOp::CLEAR)
        .with_clear_color(Color {
            r: 0,
            g: 255,
            b: 0,
            a: 128,
        })
        .with_filter(Filter::Linear)
        .with_flip_mode(crate::sdl3_surface::FlipMode::VERTICAL)
        .with_cycle(true);
    assert!(blit.inner.source.layer_or_depth_plane == 1, "source layer");
    assert!(blit.inner.source.x == 2, "source x");
    assert!(blit.inner.source.y == 3, "source y");
    assert!(blit.inner.source.w == 4, "source w");
    assert!(blit.inner.source.h == 5, "source h");
    assert!(blit.inner.source.mip_level == 2, "source mip");
    assert!(
        blit.inner.destination.layer_or_depth_plane == 3,
        "dest layer"
    );
    assert!(blit.inner.destination.x == 4, "dest x");
    assert!(blit.inner.destination.y == 5, "dest y");
    assert!(blit.inner.destination.w == 6, "dest w");
    assert!(blit.inner.destination.h == 7, "dest h");
    assert!(blit.inner.destination.mip_level == 1, "dest mip");
    assert!(blit.inner.load_op == raw::GPULoadOp::CLEAR, "blit load");
    assert!(blit.inner.clear_color.g == 1.0, "blit clear g");
    assert!(
        (blit.inner.clear_color.a - 128.0 / 255.0).abs() < 1e-4,
        "blit clear a"
    );
    assert!(blit.inner.filter == raw::GPUFilter::LINEAR, "blit filter");
    assert!(
        blit.inner.flip_mode == crate::sdl3_surface::FlipMode::VERTICAL,
        "blit flip"
    );
    assert!(blit.inner.cycle, "blit cycle");
    return;
}

#[test]
fn buffer_location_builders() {
    let binding = BufferBinding::new().with_offset(16);
    assert!(binding.inner.offset == 16, "binding offset");
    assert!(binding.inner.buffer.is_null(), "binding buffer default");

    let region = BufferRegion::new().with_offset(4).with_size(64);
    assert!(region.inner.offset == 4, "region offset");
    assert!(region.inner.size == 64, "region size");

    let transfer_location = TransferBufferLocation::new().with_offset(8);
    assert!(
        transfer_location.inner.offset == 8,
        "transfer location offset"
    );
    assert!(
        transfer_location.inner.transfer_buffer.is_null(),
        "transfer default"
    );

    let transfer_info = TextureTransferInfo::new()
        .with_offset(32)
        .with_pixels_per_row(128)
        .with_rows_per_layer(64);
    assert!(transfer_info.inner.offset == 32, "transfer info offset");
    assert!(transfer_info.inner.pixels_per_row == 128, "pixels per row");
    assert!(transfer_info.inner.rows_per_layer == 64, "rows per layer");

    let region = TextureRegion::new()
        .with_mip_level(1)
        .with_layer(2)
        .with_x(3)
        .with_y(4)
        .with_z(5)
        .with_width(6)
        .with_height(7)
        .with_depth(8);
    assert!(region.inner.mip_level == 1, "texture region mip");
    assert!(region.inner.layer == 2, "texture region layer");
    assert!(region.inner.x == 3, "texture region x");
    assert!(region.inner.y == 4, "texture region y");
    assert!(region.inner.z == 5, "texture region z");
    assert!(region.inner.w == 6, "texture region width");
    assert!(region.inner.h == 7, "texture region height");
    assert!(region.inner.d == 8, "texture region depth");
    return;
}
