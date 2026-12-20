use std::io::Cursor;

use base64::{Engine, engine::general_purpose::STANDARD};
use image::{
    DynamicImage, ImageDecoder, ImageFormat, Rgba, RgbaImage,
    codecs::png::PngDecoder,
    imageops::{FilterType, overlay},
};

const ARTWORK: &[u8] = include_bytes!("../bundle/images/warm-project-key@2x.png");
const CLOCK: &[u8] = include_bytes!("../bundle/images/clock-overlay.png");
const CLOCK_SIZE: u32 = 36;
const CLOCK_INSET: u32 = 10;
pub(crate) const KEY_SIZE: u32 = 144;
const PNG_DATA_URL: &str = "data:image/png;base64,";

pub(crate) fn focus_image(color: Option<&str>, image: Option<&str>) -> Option<String> {
    let background = image.and_then(decode_background);
    let color = color.and_then(parse_color);
    if color.is_none() && background.is_none() {
        return None;
    }

    let mut key =
        RgbaImage::from_pixel(KEY_SIZE, KEY_SIZE, color.unwrap_or(Rgba([69, 57, 48, 255])));
    if let Some(background) = background {
        overlay(&mut key, &background, 0, 0);
        let clock = image::load_from_memory_with_format(CLOCK, ImageFormat::Png)
            .ok()?
            .resize(CLOCK_SIZE, CLOCK_SIZE, FilterType::Lanczos3)
            .into_rgba8();
        overlay(
            &mut key,
            &clock,
            i64::from(KEY_SIZE - clock.width() - CLOCK_INSET),
            i64::from(CLOCK_INSET),
        );
    } else {
        let artwork = image::load_from_memory_with_format(ARTWORK, ImageFormat::Png)
            .ok()?
            .into_rgba8();
        overlay(&mut key, &artwork, 0, 0);
    }

    encode_png(&key).ok()
}

pub(crate) fn encode_png(image: &RgbaImage) -> image::ImageResult<String> {
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, ImageFormat::Png)?;
    Ok(format!(
        "{PNG_DATA_URL}{}",
        STANDARD.encode(png.into_inner())
    ))
}

fn parse_color(color: &str) -> Option<Rgba<u8>> {
    let hex = color.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }

    let [_, red, green, blue] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some(Rgba([red, green, blue, 255]))
}

fn decode_background(data: &str) -> Option<RgbaImage> {
    let encoded = data.strip_prefix(PNG_DATA_URL)?;
    if encoded.len() > 120_000 {
        return None;
    }
    let bytes = STANDARD.decode(encoded).ok()?;
    let decoder = PngDecoder::new(Cursor::new(bytes)).ok()?;
    if decoder.dimensions() != (KEY_SIZE, KEY_SIZE) {
        return None;
    }
    Some(DynamicImage::from_decoder(decoder).ok()?.into_rgba8())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_background_keeps_the_clock_in_the_upper_right() {
        let photo = Rgba([40, 100, 160, 255]);
        let background = RgbaImage::from_pixel(KEY_SIZE, KEY_SIZE, photo);
        let image = encode_png(&background).unwrap();

        let key = decode_background(&focus_image(Some("#453930"), Some(&image)).unwrap()).unwrap();

        assert_ne!(*key.get_pixel(116, 28), photo);
        assert!(key.enumerate_pixels().all(|(x, y, pixel)| {
            ((98..134).contains(&x) && (10..46).contains(&y)) || *pixel == photo
        }));
    }

    #[test]
    fn invalid_image_falls_back_to_the_color_and_folder() {
        let color = Some("#453930");
        assert_eq!(
            focus_image(color, Some("invalid")),
            focus_image(color, None)
        );
    }
}
