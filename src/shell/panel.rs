
use ab_glyph::{point, Font, FontRef, ScaleFont, VariableFont};

use resvg::{tiny_skia, usvg};



pub const WIDTH: i32 = 456;

pub const HEIGHT: i32 = 573;



const FONT: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/GoogleSansFlex.ttf"));



macro_rules! icon {

    ($name:literal) => {

        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/", $name, ".svg")).as_slice()

    };

}



#[derive(Clone, Copy)]

struct Style {

    size: f32,

    weight: f32,

    width: f32,

    round: f32,

    color: u32,

    opacity: f32,

}



struct Canvas {

    buf: Vec<u8>,

    w: i32,

    h: i32,

    s: f32,

}



impl Canvas {

    fn blend(&mut self, x: i32, y: i32, source: [f32; 4]) {

        if x < 0 || y < 0 || x >= self.w || y >= self.h {

            return;

        }

        let index = ((y * self.w + x) * 4) as usize;

        for channel in 0..4 {

            let old = self.buf[index + channel] as f32;

            self.buf[index + channel] = (source[channel] + old * (1.0 - source[3] / 255.0)).round().min(255.0) as u8;

        }

    }



    fn paint(&mut self, x: i32, y: i32, color: u32, alpha: f32) {

        let r = ((color >> 16) & 255) as f32;

        let g = ((color >> 8) & 255) as f32;

        let b = (color & 255) as f32;

        self.blend(x, y, [r * alpha, g * alpha, b * alpha, 255.0 * alpha]);

    }



    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: u32, opacity: f32) {
        self.rect_sides(x, y, w, h, radius, radius, color, opacity);
    }

    fn rect_sides(&mut self, x: f32, y: f32, w: f32, h: f32, left: f32, right: f32, color: u32, opacity: f32) {

        let (x, y, w, h) = (x * self.s, y * self.s, w * self.s, h * self.s);

        for py in y.floor() as i32..(y + h).ceil() as i32 {

            for px in x.floor() as i32..(x + w).ceil() as i32 {

                let cx = px as f32 + 0.5;

                let cy = py as f32 + 0.5;
                let r = if cx < x + w / 2.0 { left } else { right } * self.s;

                let dx = (x + r - cx).max(cx - x - w + r).max(0.0);

                let dy = (y + r - cy).max(cy - y - h + r).max(0.0);

                let coverage = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);

                self.paint(px, py, color, coverage * opacity);

            }

        }

    }



    fn text(&mut self, x: f32, middle: f32, style: Style, value: &str) {

        let Ok(mut font) = FontRef::try_from_slice(FONT) else { return };

        font.set_variation(b"wght", style.weight);

        font.set_variation(b"wdth", style.width);

        font.set_variation(b"ROND", style.round);

        font.set_variation(b"opsz", style.size);

        let Some(em) = font.units_per_em() else { return };

        let scale = style.size * self.s * font.height_unscaled() / em;

        let scaled = font.as_scaled(scale);

        let baseline = (middle * self.s + (scaled.ascent() + scaled.descent()) / 2.0).round();

        let mut pen = x * self.s;

        for ch in value.chars() {

            let id = font.glyph_id(ch);

            if let Some(outline) = font.outline_glyph(id.with_scale_and_position(scale, point(pen, baseline))) {

                let bounds = outline.px_bounds();

                outline.draw(|col, row, coverage| {

                    self.paint(bounds.min.x as i32 + col as i32, bounds.min.y as i32 + row as i32, style.color, coverage.min(1.0) * style.opacity);

                });

            }

            pen += scaled.h_advance(id);

        }

    }



    fn icon(&mut self, data: &[u8], x: f32, y: f32, size: f32) {

        let Ok(tree) = usvg::Tree::from_data(data, &usvg::Options::default(), &usvg::Resolvers::default()) else { return };

        let side = (size * self.s).round() as u32;

        let Some(mut pixmap) = tiny_skia::Pixmap::new(side, side) else { return };

        let transform = tiny_skia::Transform::from_scale(side as f32 / tree.size().width(), side as f32 / tree.size().height());

        resvg::render(&tree, transform, &mut pixmap.as_mut());

        let (left, top) = ((x * self.s).round() as i32, (y * self.s).round() as i32);

        for (index, pixel) in pixmap.data().chunks_exact(4).enumerate() {

            let col = index as i32 % side as i32;

            let row = index as i32 / side as i32;

            self.blend(left + col, top + row, [pixel[0] as f32, pixel[1] as f32, pixel[2] as f32, pixel[3] as f32]);

        }

    }

}



pub fn render(date: &str, time: &str, width: i32, height: i32, scale: f32) -> Vec<u8> {

    let mut c = Canvas { buf: vec![0u8; (width * height * 4) as usize], w: width, h: height, s: scale };

    let plain = Style { size: 18.0, weight: 400.0, width: 100.0, round: 0.0, color: 0x1c1b1b, opacity: 1.0 };

    c.rect(0.0, 0.0, WIDTH as f32, HEIGHT as f32, 23.0, 0xf1edec, 1.0);

    c.text(45.0, 49.0, plain, date);

    c.text(45.0, 87.0, Style { size: 28.8, weight: 638.0, width: 135.0, round: 100.0, ..plain }, time);

    c.rect_sides(42.0, 183.0, 182.0, 41.0, 16.0, 8.0, 0x5f5e5e, 1.0);

    c.rect(228.0, 178.0, 4.0, 52.0, 2.0, 0x5f5e5e, 1.0);

    c.rect_sides(237.0, 183.0, 180.0, 41.0, 8.0, 16.0, 0xe5e2e1, 1.0);

    c.rect(408.0, 201.0, 5.0, 5.0, 2.5, 0x5f5e5e, 1.0);

    let tiles = [

        (42.0, 242.0, "Internet", "Connected", Some(icon!("wifi")), icon!("chevron_on"), 0),

        (232.0, 242.0, "Power saver", "Off", Some(icon!("saver")), icon!("chevron"), 1),

        (42.0, 320.0, "Bluetooth", "Off", Some(icon!("bluetooth")), icon!("chevron"), 1),

        (232.0, 320.0, "Night light", "Unavailable", Some(icon!("night")), icon!("chevron_off"), 2),

        (42.0, 398.0, "DND", "Off", None, icon!("chevron"), 1),

        (232.0, 398.0, "Night light", "Unavailable", Some(icon!("night")), icon!("chevron_off"), 2),

    ];

    for (x, y, title, state, symbol, chevron, kind) in tiles {

        let (fill, fill_opacity, title_color, state_color, opacity) = match kind {

            0 => (0x5f5e5e, 1.0, 0xffffff, 0xc7c7c7, 1.0),

            1 => (0xebe7e7, 1.0, 0x444748, 0x4b4b4b, 1.0),

            _ => (0xf7f3f2, 0.32, 0x444748, 0x444748, 0.38),

        };

        c.rect(x, y, 185.0, 73.0, 25.0, fill, fill_opacity);

        let label = Style { size: 16.0, weight: 500.0, color: title_color, opacity, ..plain };

        c.text(x + 50.0, y + 25.0, label, title);

        c.text(x + 50.0, y + 48.0, Style { weight: 400.0, color: state_color, ..label }, state);

        if let Some(symbol) = symbol {

            c.icon(symbol, x + 16.0, y + 24.0, 24.0);

        }

        c.icon(chevron, x + 155.0, y + 25.0, 23.0);

    }

    c.rect(272.0, 496.0, 40.0, 40.0, 20.0, 0xebe7e7, 1.0);

    c.icon(icon!("settings"), 283.0, 507.0, 18.0);

    c.rect(318.0, 496.0, 100.0, 40.0, 20.0, 0xebe7e7, 1.0);

    c.text(335.0, 516.0, Style { size: 16.0, weight: 300.0, color: 0x656464, ..plain }, "Power");

    c.icon(icon!("power"), 390.0, 508.0, 16.0);

    c.buf

}




pub fn render_kbar(width: i32, height: i32, flat: bool, logo_x: i32, chips: &[i32], time: &str) -> Vec<u8> {

    let mut c = Canvas { buf: vec![0u8; (width * height * 4) as usize], w: width, h: height, s: 1.0 };

    let (w, h) = (width as f32, height as f32);

    if flat {

        c.rect(0.0, 0.0, w, h, 0.5, 0xc6c6c6, 1.0);

        c.rect(0.0, 0.0, w, 1.0, 0.5, 0xb8b8b8, 1.0);

    } else {

        c.rect(0.0, 0.0, w, h, 23.0, 0xb8b8b8, 1.0);

        c.rect(1.0, 1.0, w - 2.0, h - 2.0, 22.0, 0xc6c6c6, 1.0);

    }

    c.icon(icon!("logo"), logo_x as f32 + 5.5, 12.0, 21.0);

    for chip in chips {

        c.rect(*chip as f32, 7.0, 32.0, 32.0, 10.0, 0x5f5e5e, 1.0);

    }

    let clock = Style { size: 15.0, weight: 500.0, width: 100.0, round: 100.0, color: 0x1c1b1b, opacity: 1.0 };

    c.text(w - 146.0, 23.0, clock, time);

    c.icon(icon!("tray_wifi"), w - 55.5, 15.0, 13.0);

    c.icon(icon!("tray_bell"), w - 30.5, 16.0, 13.0);

    if let Ok(tree) = usvg::Tree::from_data(icon!("tray_up"), &usvg::Options::default(), &usvg::Resolvers::default()) {

        if let Some(mut pixmap) = tiny_skia::Pixmap::new(22, 16) {

            let k = 16.0 / tree.size().width();

            resvg::render(&tree, tiny_skia::Transform::from_row(0.0, -k, k, 0.0, 0.0, 16.0), &mut pixmap.as_mut());

            for (index, pixel) in pixmap.data().chunks_exact(4).enumerate() {

                c.blend(width - 87 + index as i32 % 22, 15 + index as i32 / 22, [pixel[0] as f32, pixel[1] as f32, pixel[2] as f32, pixel[3] as f32]);

            }

        }

    }

    c.buf

}




pub fn launcher_size(count: i32) -> (i32, i32) {

    (488, 48 + (count + 3) / 4 * 100)

}



fn text_width(size: f32, value: &str) -> f32 {

    let Ok(font) = FontRef::try_from_slice(FONT) else { return 0.0 };

    let Some(em) = font.units_per_em() else { return 0.0 };

    let scaled = font.as_scaled(size * font.height_unscaled() / em);

    value.chars().map(|ch| scaled.h_advance(font.glyph_id(ch))).sum()

}



pub fn render_launcher(apps: &[(String, u32)]) -> Vec<u8> {

    let (width, height) = launcher_size(apps.len() as i32);

    let mut c = Canvas { buf: vec![0u8; (width * height * 4) as usize], w: width, h: height, s: 1.0 };

    c.rect(0.0, 0.0, width as f32, height as f32, 14.0, 0xf1edec, 1.0);

    let label = Style { size: 14.0, weight: 500.0, width: 100.0, round: 100.0, color: 0x1c1b1b, opacity: 1.0 };

    let initial = Style { size: 24.0, weight: 500.0, color: 0x444748, ..label };

    for (index, (name, _)) in apps.iter().enumerate() {

        let x = 24.0 + (index % 4) as f32 * 110.0;

        let y = 24.0 + (index / 4) as f32 * 100.0;

        c.rect(x + 27.0, y + 8.0, 56.0, 56.0, 8.0, 0xe5e2e1, 1.0);

        let first: String = name.chars().take(1).collect();

        c.text(x + 55.0 - text_width(24.0, &first) / 2.0, y + 36.0, initial, &first);

        let mut short = name.clone();

        if short.chars().count() > 13 {

            short = short.chars().take(12).collect::<String>() + "…";

        }

        c.text(x + 55.0 - text_width(14.0, &short) / 2.0, y + 80.0, label, &short);

    }

    c.buf

}




pub fn render_cursor() -> Vec<u8> {

    let mut c = Canvas { buf: vec![0u8; 24 * 24 * 4], w: 24, h: 24, s: 1.0 };

    c.icon(icon!("cursor"), 0.0, 0.0, 24.0);

    c.buf

}

