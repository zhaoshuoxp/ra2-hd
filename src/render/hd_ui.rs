//! RA2 HD fork, phase 2 (W1.2): the menus' HD presentation.
//!
//! The retail shell composes into a 16-bit DirectDraw surface, and upstream
//! reproduces that: `shell_surface_present` quantizes every menu, loading
//! and splash frame through the RGB565 codebook, and `BatchRenderer::
//! draw_chrome` stretches the 1x menu art with nearest sampling. RA2 HD
//! draws its menus in full colour with smooth scaling, and its HD UI art
//! (W1.3) bands through RGB565. While the renderer's `hd_menus` is set:
//!
//! - `ShellSurfacePresenter` copies the composition to the screen as it is
//!   ([`copy_full_color`]), and its effects presentation (the credits' edge
//!   fade) keeps the 8-bit channels (`full_color` in
//!   `shell_surface_present.wgsl`);
//! - `BatchRenderer::draw_chrome` takes its smooth path, the one upstream
//!   has for Smooth Online Menus, for every menu page.
//!
//! The app sets both `hd_menus` once a frame (`app::frame`, `render_frame`):
//! on with HD art. Captures keep the original presentation byte for byte
//! unless they ask with `VERA20K_HD_ART=1`. Presentation only: nothing here reaches the simulation, a
//! save or the network.

/// Copy the composed `source` to `destination` (the swapchain or a smaller
/// zoomed frame, from the top-left corner) without the RGB565 codebook.
/// Both have the surface's format, as the quantized path's copy already
/// requires.
pub(crate) fn copy_full_color(
    encoder: &mut wgpu::CommandEncoder,
    source: &wgpu::Texture,
    destination: &wgpu::Texture,
) {
    debug_assert_eq!(source.format(), destination.format());
    encoder.copy_texture_to_texture(
        wgpu::TexelCopyTextureInfo {
            texture: source,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyTextureInfo {
            texture: destination,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::Extent3d {
            width: destination.width().min(source.width()),
            height: destination.height().min(source.height()),
            depth_or_array_layers: 1,
        },
    );
}

#[cfg(all(test, tests_render_a_r))]
mod tests {
    /// The presentation shader, with the fork's `full_color` branch, still
    /// parses and validates in both its native and WebGL2 forms.
    #[test]
    fn the_full_color_shell_shader_validates() {
        for webgl in [false, true] {
            let source = crate::render::shell_surface_present::shader_source(webgl);
            assert!(source.contains("effects.full_color"), "webgl {webgl}");
            let module = naga::front::wgsl::parse_str(&source)
                .unwrap_or_else(|error| panic!("webgl {webgl}: {error}"));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|error| panic!("webgl {webgl}: {error:?}"));
        }
    }
}
