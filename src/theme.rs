//! Color themes modeled on VS Code's built-in themes. Colors are 0xRRGGBB.

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub name: &'static str,
    pub dark: bool,
    pub title: u32,
    pub side: u32,
    pub bg: u32,
    pub fg: u32,
    /// inactive tab
    pub tab: u32,
    pub accent: u32,
    pub input: u32,
}

const fn t(name: &'static str, dark: bool, c: [u32; 7]) -> Theme {
    Theme { name, dark, title: c[0], side: c[1], bg: c[2], fg: c[3], tab: c[4], accent: c[5], input: c[6] }
}

//                                      title     side      bg        fg        tab       accent    input
pub const THEMES: [Theme; 13] = [
    t("Light Modern", false, [0xF8F8F8, 0xF8F8F8, 0xFFFFFF, 0x3B3B3B, 0xF0F0F0, 0x005FB8, 0xFFFFFF]),
    t("Dark Modern", true, [0x181818, 0x181818, 0x1F1F1F, 0xCCCCCC, 0x181818, 0x0078D4, 0x313131]),
    t("Light+", false, [0xDDDDDD, 0xF3F3F3, 0xFFFFFF, 0x333333, 0xECECEC, 0x007ACC, 0xFFFFFF]),
    t("Dark+", true, [0x3C3C3C, 0x252526, 0x1E1E1E, 0xD4D4D4, 0x2D2D2D, 0x007ACC, 0x3C3C3C]),
    t("Monokai", true, [0x1E1F1C, 0x1E1F1C, 0x272822, 0xF8F8F2, 0x34352F, 0xF92672, 0x414339]),
    t("Solarized Dark", true, [0x002C39, 0x00212B, 0x002B36, 0x93A1A1, 0x004052, 0x2AA198, 0x003847]),
    t("Solarized Light", false, [0xEEE8D5, 0xEEE8D5, 0xFDF6E3, 0x586E75, 0xE4DCC6, 0xB58900, 0xFDF6E3]),
    t("Quiet Light", false, [0xC4B7D7, 0xF2F2F2, 0xF5F5F5, 0x333333, 0xE8E8E8, 0x9769DC, 0xFFFFFF]),
    t("Abyss", true, [0x10192C, 0x060621, 0x000C18, 0x6688CC, 0x10192C, 0x596F99, 0x181F2F]),
    t("Tomorrow Night Blue", true, [0x001126, 0x001C40, 0x002451, 0xFFFFFF, 0x001C40, 0xBBDAFF, 0x001733]),
    t("Kimbie Dark", true, [0x423523, 0x362712, 0x221A0F, 0xD3AF86, 0x131510, 0xA57A4C, 0x51412C]),
    t("Red", true, [0x770000, 0x330000, 0x390000, 0xF8F8F8, 0x300A0A, 0xFF6666, 0x580000]),
    // the stt-live-rs neo-brutalism style
    t("Neo-Brutalism", false, [0xFFE14D, 0xFFE14D, 0xFFFFFF, 0x000000, 0xFFF4B8, 0xFF70A6, 0xFFFFFF]),
];

/// Index of the theme with this name, or 0 (Light Modern).
pub fn by_name(name: &str) -> usize {
    THEMES.iter().position(|t| t.name == name).unwrap_or(0)
}

/// a..b by t in 0..=1, per channel.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xff) as f32, ((b >> s) & 0xff) as f32);
        ((x + (y - x) * t).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// Win32 COLORREF value (0x00BBGGRR).
pub fn bgr(rgb: u32) -> u32 {
    ((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
}

fn light(rgb: u32) -> bool {
    let (r, g, b) = ((rgb >> 16) & 0xff, (rgb >> 8) & 0xff, rgb & 0xff);
    r * 299 + g * 587 + b * 114 > 160_000
}

/// WCAG contrast of two colours, 1 to 21.
fn contrast(a: u32, b: u32) -> f32 {
    let lum = |c: u32| {
        let ch = |s: u32| {
            let v = ((c >> s) & 0xff) as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
    };
    let (x, y) = (lum(a) + 0.05, lum(b) + 0.05);
    x.max(y) / x.min(y)
}

impl Theme {
    pub fn hover(&self) -> u32 {
        mix(self.title, self.fg, 0.14)
    }
    pub fn border(&self) -> u32 {
        // neo-brutalism draws its rules in solid black
        if self.brutal() { return 0x000000 }
        mix(self.bg, self.fg, 0.16)
    }
    pub fn dim(&self) -> u32 {
        mix(self.fg, self.bg, 0.35)
    }
    /// Square corners, thick black rules and hard shadows, whatever the corner setting says.
    pub fn brutal(&self) -> bool {
        self.name == "Neo-Brutalism"
    }
    /// Fill of a folder `level` deep (a drive is 0) when the deepest one shown is the `of`th: pale at the drive,
    /// the accent colour at the deepest, evenly between. Up to three levels share the steps of three.
    pub fn depth(&self, level: usize, of: usize) -> u32 {
        let k = level as f32 / of.max(3).saturating_sub(1) as f32;
        mix(self.input, self.accent, 0.14 + 0.76 * k.min(1.0))
    }
    /// Letters on `bg`: the theme's own if they read well there, else dark or white ones.
    pub fn ink(&self, bg: u32) -> u32 {
        if contrast(self.fg, bg) >= 4.5 {
            return self.fg;
        }
        if contrast(0x1A1A1A, bg) > contrast(0xFFFFFF, bg) { 0x1A1A1A } else { 0xFFFFFF }
    }
    /// Text color readable on the accent color.
    pub fn on_accent(&self) -> u32 {
        if light(self.accent) { 0x000000 } else { 0xFFFFFF }
    }
}

/// Sizes the exe icon and the taskbar-pin .ico carry.
pub const ICON_SIZES: [usize; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];

/// One icon image as a 32-bit DIB: header, bottom-up BGRA rows, then an all-zero AND mask.
pub fn dib(px: &[u32], n: usize) -> Vec<u8> {
    let mut b = Vec::new();
    for v in [40u32, n as u32, 2 * n as u32] {
        b.extend(v.to_le_bytes());
    }
    b.extend(1u16.to_le_bytes()); // planes
    b.extend(32u16.to_le_bytes()); // bits per pixel
    b.extend([0u8; 24]); // BI_RGB, size, resolution, colours
    for row in px.chunks(n).rev() {
        row.iter().for_each(|p| b.extend(p.to_le_bytes()));
    }
    b.extend(vec![0u8; n.div_ceil(32) * 4 * n]);
    b
}

impl Theme {
    /// The logo as an .ico file: header, one 16-byte entry per size (256 written as 0), images.
    pub fn ico(&self) -> Vec<u8> {
        let imgs: Vec<Vec<u8>> = ICON_SIZES.iter().map(|&n| dib(&self.logo(n), n)).collect();
        let mut out = Vec::new();
        for v in [0u16, 1, imgs.len() as u16] {
            out.extend(v.to_le_bytes());
        }
        let mut at = 6 + 16 * imgs.len();
        for (&n, img) in ICON_SIZES.iter().zip(&imgs) {
            out.extend([n as u8, n as u8, 0, 0]);
            out.extend(1u16.to_le_bytes());
            out.extend(32u16.to_le_bytes());
            out.extend((img.len() as u32).to_le_bytes());
            out.extend((at as u32).to_le_bytes());
            at += img.len();
        }
        imgs.iter().for_each(|i| out.extend(i));
        out
    }

    /// App logo, n×n ARGB rows top-down on a clear background: on a tile in the accent colour,
    /// a folder with two browser tabs whose front is split into three panes.
    pub fn logo(&self, n: usize) -> Vec<u32> {
        let front = self.on_accent();
        let behind = mix(self.accent, front, 0.55);
        // rounded rects (x0, y0, x1, y1, r) and colour on a 32 grid, painted in order.
        // The splits are 2 wide, one whole pixel at 16.
        let shapes: [([f32; 5], u32); 6] = [
            ([1.0, 1.0, 31.0, 31.0, 7.0], self.accent),
            ([14.0, 8.0, 23.0, 14.0, 2.0], behind),
            ([6.0, 6.0, 16.0, 14.0, 2.0], front),
            ([6.0, 10.0, 26.0, 26.0, 2.0], front),
            ([14.0, 14.0, 16.0, 26.0, 0.0], self.accent),
            ([16.0, 18.0, 26.0, 20.0, 0.0], self.accent),
        ];
        let inside = |x: f32, y: f32, p: &[f32; 5]| {
            let [x0, y0, x1, y1, r] = *p;
            let dx = (x0 + r - x).max(x - (x1 - r)).max(0.0);
            let dy = (y0 + r - y).max(y - (y1 - r)).max(0.0);
            x >= x0 && x < x1 && y >= y0 && y < y1 && dx * dx + dy * dy <= r * r
        };
        let (k, u) = (4, 32.0 / n as f32); // 4×4 samples per pixel
        let mut out = vec![0; n * n];
        for (i, px) in out.iter_mut().enumerate() {
            let (mut rgb, mut hits) = ([0.0f32; 3], 0);
            for sy in 0..k {
                for sx in 0..k {
                    let x = ((i % n) as f32 + (sx as f32 + 0.5) / k as f32) * u;
                    let y = ((i / n) as f32 + (sy as f32 + 0.5) / k as f32) * u;
                    if let Some(&(_, c)) = shapes.iter().rev().find(|(p, _)| inside(x, y, p)) {
                        hits += 1;
                        for (j, v) in rgb.iter_mut().enumerate() {
                            *v += ((c >> (16 - 8 * j)) & 0xff) as f32;
                        }
                    }
                }
            }
            if hits > 0 {
                let ch = |j: usize| ((rgb[j] / hits as f32).round() as u32) << (16 - 8 * j);
                *px = ((hits * 255 / (k * k)) as u32) << 24 | ch(0) | ch(1) | ch(2);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deeper_folders_are_stronger_and_readable() {
        for t in THEMES {
            for of in 1..10 {
                let c: Vec<u32> = (0..of).map(|i| t.depth(i, of)).collect();
                assert!(c.windows(2).all(|w| contrast(w[0], t.accent) > contrast(w[1], t.accent)), "{} {of}", t.name);
                assert!(c.iter().all(|&c| contrast(t.ink(c), c) >= 4.0), "{} {of}", t.name);
            }
        }
        assert_eq!(THEMES[0].depth(1, 2), THEMES[0].depth(1, 3), "a level keeps its colour in every pane");
    }

    #[test]
    fn names_are_unique_and_found() {
        for (i, t) in THEMES.iter().enumerate() {
            assert_eq!(by_name(t.name), i);
        }
        assert_eq!(by_name("nope"), 0);
    }

    #[test]
    fn color_math() {
        assert_eq!(bgr(0x0078D4), 0xD47800);
        assert_eq!(mix(0x000000, 0xFFFFFF, 0.5), 0x808080);
        assert_eq!(mix(0x102030, 0x102030, 0.3), 0x102030);
        assert_eq!(THEMES[9].on_accent(), 0x000000); // light blue accent
        assert_eq!(THEMES[0].on_accent(), 0xFFFFFF);
    }

    #[test]
    fn logo_is_a_split_folder_on_a_tile() {
        for t in THEMES {
            let px = t.logo(32);
            let at = |x: usize, y: usize| px[y * 32 + x];
            assert_eq!(at(0, 0), 0); // transparent corner
            assert_eq!(at(4, 16), 0xFF00_0000 | t.accent); // tile
            for (x, y) in [(10, 8), (10, 20), (20, 16), (20, 23)] {
                assert_eq!(at(x, y), 0xFF00_0000 | t.on_accent(), "{} {x},{y}", t.name); // tab and panes
            }
            assert_eq!([at(15, 20), at(20, 19)], [0xFF00_0000 | t.accent; 2]); // the splits
        }
        assert_eq!(THEMES[0].logo(16).len(), 256);
    }

    #[test]
    fn ico_entries_point_at_their_images() {
        let ico = THEMES[2].ico();
        let u32_at = |i: usize| u32::from_le_bytes(ico[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 9, 0]);
        let mut at = 6 + 16 * 9;
        for (k, &n) in ICON_SIZES.iter().enumerate() {
            let e = 6 + 16 * k;
            assert_eq!(ico[e], n as u8);
            assert_eq!(u32_at(e + 12), at);
            assert_eq!(u32_at(at + 4), n); // DIB width
            at += u32_at(e + 8);
        }
        assert_eq!(at, ico.len());
    }

    #[test]
    fn dark_flag_matches_background() {
        for t in THEMES {
            assert_eq!(t.dark, !light(t.bg), "{}", t.name);
        }
    }
}
