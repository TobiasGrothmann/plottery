use super::*;
use crate::V2;

/// Looking up a pixel never reaches outside the image, for any pixel coordinate and every edge mode.
/// The image needs at least one pixel, as every loaded image has.
#[kani::proof]
#[kani::unwind(8)]
fn pixel_lookup_stays_inside_the_image() {
    let out_of_bounds = match kani::any::<u8>() % 4 {
        0 => OutOfBounds::Black,
        1 => OutOfBounds::White,
        2 => OutOfBounds::Clamp,
        _ => OutOfBounds::Wrap,
    };
    // a single pixel and a small image with different sides
    for (width, height) in [(1, 1), (2, 3)] {
        let image = Image {
            pixels: RgbImage::new(width, height),
            bounds: Rect::new(V2::zero(), V2::xy(1.0)),
            out_of_bounds,
        };
        let _ = image.pixel_clamped_or_wrapped(kani::any(), kani::any());
    }
}
