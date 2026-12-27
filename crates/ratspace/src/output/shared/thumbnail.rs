//! Keep small, distant windows drawable within Pixman's 16.16 coordinate range.
use super::FORMAT;
use crate::output::scene::OutputElement;
use smithay::{
    backend::renderer::{
        Bind, Frame, Offscreen, Renderer,
        element::{
            Element, Kind, RenderElement,
            texture::{TextureBuffer, TextureRenderElement},
            utils::RescaleRenderElement,
        },
        pixman::{PixmanError, PixmanRenderer, PixmanTexture},
    },
    utils::{Rectangle, Transform},
};

pub(super) fn prepare(
    renderer: &mut PixmanRenderer,
    elements: &mut [OutputElement<PixmanRenderer>],
    scale: f64,
    output: (i32, i32),
) -> Result<(), PixmanError> {
    let screen = Rectangle::from_size(output.into());
    for element in elements {
        let OutputElement::Window(window) = element else {
            continue;
        };
        let dst = window.geometry(scale.into());
        if dst.is_empty() || !dst.overlaps(screen) {
            continue;
        }
        let src = window.src();
        let size = window
            .transform()
            .transform_size(src.to_i32_up::<i32>().size);
        // Smithay translates by -dst.loc before applying the inverse scale.
        // Compare in integer pixels before Pixman rounds the scale to fixed point.
        let fits = |offset: i32, pixels: i32, extent: i32| {
            i64::from(offset).abs() * i64::from(pixels) < i64::from(i16::MAX) * i64::from(extent)
        };
        if fits(dst.loc.x, size.w, dst.size.w) && fits(dst.loc.y, size.h, dst.size.h) {
            continue;
        }

        // Scale at the origin first, then composite the small texture in place.
        // This is normally only needed near the start or end of a Space transition.
        let local = Rectangle::from_size(dst.size);
        let mut image = renderer.create_buffer(FORMAT, (dst.size.w, dst.size.h).into())?;
        {
            let mut target = renderer.bind(&mut image)?;
            let mut frame = renderer.render(&mut target, dst.size, Transform::Normal)?;
            window.draw(&mut frame, src, local, &[local], &[])?;
            let _ = frame.finish()?;
        }
        let texture = TextureBuffer::from_texture(
            renderer,
            PixmanTexture::from(image),
            1,
            Transform::Normal,
            None,
        );
        let tile = TextureRenderElement::from_texture_buffer(
            dst.loc.to_f64(),
            &texture,
            None,
            None,
            None,
            Kind::Unspecified,
        );
        let physical = tile.geometry(scale.into()).size;
        *element = OutputElement::Thumbnail(RescaleRenderElement::from_element(
            tile,
            dst.loc,
            dst.size.to_f64() / physical.to_f64(),
        ));
    }
    Ok(())
}
