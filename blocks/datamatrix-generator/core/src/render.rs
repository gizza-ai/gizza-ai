//! Module grid → SVG or PNG.
use std::fmt::Write;

pub type Rgb = [u8; 3];

pub fn parse_color(s: &str, name: &str) -> Result<Rgb, String> {
    let t = s.trim();
    let hex = t.strip_prefix('#').unwrap_or(t);
    let digits: Option<Vec<u8>> = hex.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect();
    match digits.as_deref() {
        Some([r, g, b]) => Ok([r * 17, g * 17, b * 17]),
        Some([a, b, c, d, e, f]) => Ok([a * 16 + b, c * 16 + d, e * 16 + f]),
        _ => {
            let shown: String = t.chars().take(30).collect();
            Err(format!("{name}: {shown:?} is not a colour; write it as #rgb or #rrggbb, such as #000000."))
        }
    }
}

/// Relative luminance as in WCAG 2.
pub fn luminance(c: Rgb) -> f64 {
    let f = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

pub struct Grid<'a> {
    pub modules: &'a [bool],
    pub cols: usize,
    pub quiet: usize,
    pub scale: usize,
    pub dark: Rgb,
    /// `None` is a transparent background.
    pub light: Option<Rgb>,
}

impl Grid<'_> {
    /// Width and height in modules, with the quiet zone.
    pub fn size(&self) -> (usize, usize) {
        (self.cols + 2 * self.quiet, self.modules.len() / self.cols + 2 * self.quiet)
    }

    pub fn svg(&self) -> String {
        let (w, h) = self.size();
        let hex = |c: Rgb| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
        let mut s = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {w} {h}\" shape-rendering=\"crispEdges\">",
            w * self.scale,
            h * self.scale
        );
        if let Some(light) = self.light {
            let _ = write!(s, "<rect width=\"{w}\" height=\"{h}\" fill=\"{}\"/>", hex(light));
        }
        let _ = write!(s, "<path fill=\"{}\" d=\"", hex(self.dark));
        for (y, row) in self.modules.chunks(self.cols).enumerate() {
            let mut x = 0;
            while x < row.len() {
                let run = row[x..].iter().take_while(|m| **m).count();
                if run > 0 {
                    let _ = write!(s, "M{} {}h{run}v1h-{run}z", x + self.quiet, y + self.quiet);
                }
                x += run.max(1);
            }
        }
        s.push_str("\"/></svg>\n");
        s
    }

    /// One bit per pixel with a palette of two colours.
    pub fn png(&self) -> Result<Vec<u8>, String> {
        let (w, h) = self.size();
        let (pw, ph) = (w * self.scale, h * self.scale);
        let stride = pw.div_ceil(8);
        let mut raw = Vec::with_capacity(stride * ph);
        for y in 0..h {
            let mut line = vec![0u8; stride];
            let row = y.checked_sub(self.quiet).and_then(|r| self.modules.chunks(self.cols).nth(r));
            for (x, _) in row.unwrap_or(&[]).iter().enumerate().filter(|(_, m)| **m) {
                for px in (x + self.quiet) * self.scale..(x + self.quiet + 1) * self.scale {
                    line[px / 8] |= 0x80 >> (px % 8);
                }
            }
            for _ in 0..self.scale {
                raw.extend_from_slice(&line);
            }
        }
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, pw as u32, ph as u32);
        enc.set_color(png::ColorType::Indexed);
        enc.set_depth(png::BitDepth::One);
        enc.set_palette([self.light.unwrap_or([255; 3]), self.dark].concat());
        if self.light.is_none() {
            enc.set_trns(vec![0u8]);
        }
        let fail = |e: png::EncodingError| format!("could not write the PNG: {e}");
        let mut writer = enc.write_header().map_err(fail)?;
        writer.write_image_data(&raw).map_err(fail)?;
        writer.finish().map_err(fail)?;
        Ok(out)
    }
}
