//! The ADD Vector brand mark (`assets/app-icon/`, see its README). The About box shows the app icon
//! with its VECTOR label; the app bar, where the label would be unreadable, shows the plain ADD mark.
//! The PNGs carry the icon's rounded corners; each is decoded once, and the `Picture` and the About
//! box upload and mipmap it themselves.

use std::sync::{Arc, OnceLock};

use egui::{Color32, ColorImage};

/// 128 px: sharp at 44 pt on a 2× display.
const ICON_PNG: &[u8] = include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/com.addindividualsolutions.add-vector.png");

/// The plain mark (no label) for the app bar, drawn under 32 pt.
const SMALL_PNG: &[u8] = include_bytes!("../../../assets/app-icon/add-vector-small-128.png");

/// The key a `Picture` stores the app bar's mark texture under.
pub(crate) const BRAND_KEY: u64 = 0x5643_4252_414e_4421;

/// A PNG's pixels (one transparent pixel if it couldn't be decoded, which a test rules out).
fn decode(png: &[u8]) -> ColorImage {
    match craft_image_codecs::decode_as(craft_image_codecs::Format::Png, png) {
        Ok(img) => ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img.to_rgba8()),
        Err(_) => ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// The labelled app icon, decoded on first use (About box).
pub(crate) fn image() -> Arc<ColorImage> {
    static IMAGE: OnceLock<Arc<ColorImage>> = OnceLock::new();
    IMAGE.get_or_init(|| Arc::new(decode(ICON_PNG))).clone()
}

/// The plain mark, decoded on first use (app bar).
pub(crate) fn bar_image() -> Arc<ColorImage> {
    static IMAGE: OnceLock<Arc<ColorImage>> = OnceLock::new();
    IMAGE.get_or_init(|| Arc::new(decode(SMALL_PNG))).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A broken or replaced asset falls back to one transparent pixel, and the bar and About lose
    /// their mark.
    #[test]
    fn the_icon_is_not_the_transparent_fallback() {
        for img in [image(), bar_image()] {
            let [w, h] = img.size;
            assert!(w > 1 && h > 1, "{:?}", img.size);
            let centre = img.pixels[(h / 2) * w + w / 2].a();
            assert_eq!(centre, 255, "the centre is opaque");
            assert!(img.pixels[0].a() < centre, "the rounded corner is more transparent than the centre");
        }
    }
}
