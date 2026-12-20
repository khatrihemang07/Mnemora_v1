//! Image size and thumbnails. The original file is never touched: a thumbnail is a separate
//! JPEG whose longest side is at most [`THUMB_SIDE`] pixels, so lists and feeds stay light.

use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, RgbImage};

/// Longest side of a thumbnail, in pixels.
pub const THUMB_SIDE: u32 = 512;
/// JPEG quality of a thumbnail.
const QUALITY: u8 = 80;
/// The most memory a decode may use. A 50-megapixel photo decodes to about 150 MB; anything
/// much larger is shown as a plain file rather than risking the app.
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;

/// What was learned about an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Looked {
    /// Pixel width as it displays (after the photo's orientation).
    pub width: u32,
    /// Pixel height as it displays.
    pub height: u32,
}

/// The size of the image at `path` as it displays, read from its header alone. `None` when it
/// cannot be read as an image.
pub fn dimensions(path: &Path) -> Option<Looked> {
    let mut decoder = reader(path)?.into_decoder().ok()?;
    Some(displayed(&mut decoder))
}

fn reader(path: &Path) -> Option<ImageReader<std::io::BufReader<std::fs::File>>> {
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    Some(reader)
}

fn displayed(decoder: &mut impl ImageDecoder) -> Looked {
    let (w, h) = decoder.dimensions();
    let turned = matches!(
        decoder.orientation().unwrap_or(Orientation::NoTransforms),
        Orientation::Rotate90
            | Orientation::Rotate270
            | Orientation::Rotate90FlipH
            | Orientation::Rotate270FlipH
    );
    if turned {
        Looked {
            width: h,
            height: w,
        }
    } else {
        Looked {
            width: w,
            height: h,
        }
    }
}

/// Decodes the image at `src`, turns it upright, shrinks it to fit [`THUMB_SIDE`] and writes it
/// as a JPEG to `dest` (written beside it and renamed, so a crash never leaves half a file).
/// Returns the displayed size, or `None` when the image cannot be decoded (the file is then kept
/// as it is, shown as a plain file).
pub fn make(src: &Path, dest: &Path) -> Option<Looked> {
    let mut decoder = reader(src)?.into_decoder().ok()?;
    let looked = displayed(&mut decoder);
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(orientation);
    let small = if image.width().max(image.height()) > THUMB_SIDE {
        image.thumbnail(THUMB_SIDE, THUMB_SIDE)
    } else {
        image
    };
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, QUALITY)
        .encode_image(&flatten(&small))
        .ok()?;
    write_atomic(dest, &bytes).ok()?;
    Some(looked)
}

/// RGB with any transparency laid over white: a JPEG has no alpha, and a screenshot's clear
/// corners must not turn black.
fn flatten(image: &DynamicImage) -> RgbImage {
    if !image.color().has_alpha() {
        return image.to_rgb8();
    }
    let rgba = image.to_rgba8();
    let mut out = RgbImage::new(rgba.width(), rgba.height());
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = u32::from(px[3]);
        let over =
            |c: u8| u8::try_from((u32::from(c) * a + 255 * (255 - a)) / 255).unwrap_or(u8::MAX);
        out.put_pixel(x, y, image::Rgb([over(px[0]), over(px[1]), over(px[2])]));
    }
    out
}

fn write_atomic(dest: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let partial = dest.with_extension("partial");
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, dest).inspect_err(|_| {
        let _ = std::fs::remove_file(&partial);
    })
}

#[cfg(test)]
pub(crate) mod fixtures {
    use image::{ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

    /// An encoded image of the given size and format.
    pub fn image_bytes(w: u32, h: u32, format: ImageFormat) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        match format {
            ImageFormat::Png => RgbaImage::from_pixel(w, h, Rgba([200, 30, 30, 128]))
                .write_to(&mut out, format)
                .unwrap(),
            _ => RgbImage::from_pixel(w, h, Rgb([30, 120, 200]))
                .write_to(&mut out, format)
                .unwrap(),
        }
        out.into_inner()
    }
}

#[cfg(test)]
mod tests {
    use image::ImageFormat;

    use super::fixtures::image_bytes;
    use super::*;

    fn thumb_of(bytes: &[u8]) -> (Looked, image::DynamicImage, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::write(&src, bytes).unwrap();
        let dest = dir.path().join("t.thumb.jpg");
        let looked = make(&src, &dest).unwrap();
        let thumb = image::open(&dest).unwrap();
        (looked, thumb, dir)
    }

    #[test]
    fn a_big_image_shrinks_to_the_longest_side_keeping_its_shape() {
        let (looked, thumb, _dir) = thumb_of(&image_bytes(2000, 1000, ImageFormat::Jpeg));
        assert_eq!((looked.width, looked.height), (2000, 1000));
        assert_eq!((thumb.width(), thumb.height()), (512, 256));
    }

    #[test]
    fn a_small_image_is_not_enlarged_and_png_gif_and_webp_work() {
        let (_, thumb, _dir) = thumb_of(&image_bytes(100, 80, ImageFormat::Png));
        assert_eq!((thumb.width(), thumb.height()), (100, 80));
        let (looked, thumb, _dir) = thumb_of(&image_bytes(700, 300, ImageFormat::Gif));
        assert_eq!((looked.width, thumb.width()), (700, 512));
        let (looked, thumb, _dir) = thumb_of(&image_bytes(300, 700, ImageFormat::WebP));
        assert_eq!((looked.height, thumb.height()), (700, 512));
    }

    #[test]
    fn transparent_pixels_land_on_white_not_black() {
        let (_, thumb, _dir) = thumb_of(&image_bytes(10, 10, ImageFormat::Png));
        let px = thumb.to_rgb8().get_pixel(5, 5).0;
        assert!(px[1] > 100 && px[2] > 100, "{px:?}");
    }

    #[test]
    fn something_that_is_not_an_image_makes_no_thumbnail_and_has_no_size() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::write(&src, b"just words").unwrap();
        assert!(make(&src, &dir.path().join("t.jpg")).is_none());
        assert!(dimensions(&src).is_none());
        assert!(!dir.path().join("t.jpg").exists());
    }

    #[test]
    fn dimensions_come_from_the_header() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src");
        std::fs::write(&src, image_bytes(30, 20, ImageFormat::Png)).unwrap();
        assert_eq!(
            dimensions(&src),
            Some(Looked {
                width: 30,
                height: 20
            })
        );
    }
}
