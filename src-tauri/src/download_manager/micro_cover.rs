use base64::Engine;
use image::imageops::FilterType;

const MICRO_SIZE: u32 = 16;
const BMP_HEADER_SIZE: usize = 54;
const PIXEL_DATA_SIZE: usize = (MICRO_SIZE * MICRO_SIZE * 3) as usize;
const BMP_FILE_SIZE: usize = BMP_HEADER_SIZE + PIXEL_DATA_SIZE;

/// Generates an uncompressed 16x16 24-bit RGB BMP data URI (~822 raw bytes).
/// Decodes in microseconds with zero JPEG/PNG overhead and scales cleanly with
/// `image-rendering: pixelated`.
pub fn build_micro_cover_data_uri(image_bytes: &[u8]) -> Option<String> {
    let img = image::load_from_memory(image_bytes).ok()?;
    let small = img
        .resize_exact(MICRO_SIZE, MICRO_SIZE, FilterType::Triangle)
        .to_rgb8();

    let mut bmp = Vec::with_capacity(BMP_FILE_SIZE);
    // BITMAPFILEHEADER (14 bytes)
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(BMP_FILE_SIZE as u32).to_le_bytes());
    bmp.extend_from_slice(&0u16.to_le_bytes());
    bmp.extend_from_slice(&0u16.to_le_bytes());
    bmp.extend_from_slice(&(BMP_HEADER_SIZE as u32).to_le_bytes());
    // BITMAPINFOHEADER (40 bytes)
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&(MICRO_SIZE as i32).to_le_bytes());
    bmp.extend_from_slice(&(MICRO_SIZE as i32).to_le_bytes()); // positive = bottom-up
    bmp.extend_from_slice(&1u16.to_le_bytes()); // planes
    bmp.extend_from_slice(&24u16.to_le_bytes()); // bits per pixel
    bmp.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB (uncompressed)
    bmp.extend_from_slice(&(PIXEL_DATA_SIZE as u32).to_le_bytes());
    bmp.extend_from_slice(&2835i32.to_le_bytes()); // X pixels per meter
    bmp.extend_from_slice(&2835i32.to_le_bytes()); // Y pixels per meter
    bmp.extend_from_slice(&0u32.to_le_bytes()); // colors used
    bmp.extend_from_slice(&0u32.to_le_bytes()); // important colors

    // Bottom-up rows; each 16px * 3 bytes = 48 bytes (already 4-byte aligned).
    for y in (0..MICRO_SIZE).rev() {
        for x in 0..MICRO_SIZE {
            let p = small.get_pixel(x, y);
            bmp.push(p[2]); // B
            bmp.push(p[1]); // G
            bmp.push(p[0]); // R
        }
    }

    let encoded = base64::engine::general_purpose::STANDARD.encode(&bmp);
    Some(format!("data:image/bmp;base64,{encoded}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_build_micro_cover_data_uri() {
        let img = image::RgbImage::from_pixel(4, 4, image::Rgb([12, 34, 56]));
        let mut png_bytes = Vec::new();
        img.write_to(&mut Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .expect("encode test PNG");

        let uri = build_micro_cover_data_uri(&png_bytes).expect("micro cover generated");
        let b64 = uri
            .strip_prefix("data:image/bmp;base64,")
            .expect("bmp data URI prefix");
        let bmp = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .expect("valid base64");

        assert_eq!(bmp.len(), BMP_FILE_SIZE);
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(&bmp[54..57], &[56, 34, 12]); // BGR order
        assert_eq!(&bmp[bmp.len() - 3..], &[56, 34, 12]);
    }
}
