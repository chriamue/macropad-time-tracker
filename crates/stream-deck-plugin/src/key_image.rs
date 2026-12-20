use std::io::Cursor;

use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageFormat, Rgba, RgbaImage, imageops::overlay};

const ARTWORK: &[u8] = include_bytes!("../bundle/images/warm-project-key@2x.png");

pub(crate) fn focus_image(background: &str) -> Option<String> {
    let hex = background.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }

    let [_, red, green, blue] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    let artwork = image::load_from_memory_with_format(ARTWORK, ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let mut key = RgbaImage::from_pixel(
        artwork.width(),
        artwork.height(),
        Rgba([red, green, blue, 255]),
    );
    overlay(&mut key, &artwork, 0, 0);

    let mut png = Cursor::new(Vec::new());
    key.write_to(&mut png, ImageFormat::Png).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(png.into_inner())
    ))
}
