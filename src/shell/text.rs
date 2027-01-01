use std::sync::OnceLock;
use fontdue::{Font, FontSettings};

static FONT: OnceLock<Font> = OnceLock::new();

fn font() -> &'static Font {
    FONT.get_or_init(|| {
        let bytes: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/GoogleSansFlex_24pt-Medium.ttf"));
        Font::from_bytes(bytes, FontSettings::default()).expect("Failed to parse embedded font")
    })
}

pub fn draw_text(pixels: &mut [u8], width: i32, height: i32, left: i32, right: i32, text: &str, size: f32) {
    let font = font();
    let Some(line) = font.horizontal_line_metrics(size) else { return };
    let baseline = ((height as f32 + line.ascent + line.descent) / 2.0).round() as i32;
    let mut pen = left as f32;
    for ch in text.chars() {
        let (metrics, coverage) = font.rasterize(ch, size);
        if pen + metrics.advance_width > right as f32 {
            break;
        }
        let glyph_x = pen.round() as i32 + metrics.xmin;
        let glyph_y = baseline - metrics.ymin - metrics.height as i32;
        for row in 0..metrics.height {
            for col in 0..metrics.width {
                let x = glyph_x + col as i32;
                let y = glyph_y + row as i32;
                if x < 0 || y < 0 || x >= width || y >= height {
                    continue;
                }
                let alpha = coverage[row * metrics.width + col] as u32;
                let index = ((y * width + x) * 4) as usize;
                for channel in 0..3 {
                    let old = pixels[index + channel] as u32;
                    pixels[index + channel] = ((old * (255 - alpha) + 230 * alpha) / 255) as u8;
                }
                pixels[index + 3] = pixels[index + 3].max(alpha as u8);
            }
        }
        pen += metrics.advance_width;
    }
}
