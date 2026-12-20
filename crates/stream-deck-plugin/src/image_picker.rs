use std::{path::Path, process::Command};

use image::{ImageReader, imageops::FilterType};

use crate::key_image::{KEY_SIZE, encode_png};

const CHOOSE_IMAGE: &str = r#"
try
    return POSIX path of (choose file with prompt "Choose a Focus Timer background" of type {"public.png", "public.jpeg"})
on error number -128
    return ""
end try
"#;

pub(crate) fn choose_background() -> Result<Option<String>, &'static str> {
    let selection = Command::new("/usr/bin/osascript")
        .args(["-e", CHOOSE_IMAGE])
        .output()
        .map_err(|_| "Could not open the macOS image picker.")?;
    if !selection.status.success() {
        return Err("The macOS image picker could not complete the selection.");
    }
    let path = std::str::from_utf8(&selection.stdout)
        .map_err(|_| "Could not read the selected file path.")?;
    let path = path.strip_suffix('\n').unwrap_or(path);
    if path.is_empty() {
        return Ok(None);
    }
    load_background(Path::new(path)).map(Some)
}

fn load_background(path: &Path) -> Result<String, &'static str> {
    let image = ImageReader::open(path)
        .map_err(|_| "The plugin could not open the selected file.")?
        .with_guessed_format()
        .map_err(|_| "Could not identify the selected image.")?
        .decode()
        .map_err(|_| "Could not decode the selected PNG or JPEG.")?
        .resize_to_fill(KEY_SIZE, KEY_SIZE, FilterType::Triangle)
        .into_rgba8();
    encode_png(&image).map_err(|_| "Could not prepare the background image.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key_image::focus_image;

    #[test]
    fn reads_and_resizes_a_png_from_disk() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("bundle/images/warm-project-timer@2x.png");
        let background = load_background(&path).unwrap();
        assert!(focus_image(None, Some(&background)).is_some());
    }
}
