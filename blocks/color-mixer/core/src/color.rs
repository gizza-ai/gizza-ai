//! Colors with missing components, and conversion between the spaces of CSS Color 4.
//! Matrices, transfer functions and epsilons are those of its sample code:
//! https://www.w3.org/TR/css-color-4/#color-conversion-code

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    Srgb,
    Linear,
    Oklab,
    Lab,
    Oklch,
    Lch,
    Hsl,
    Hwb,
    /// Only for input, as color(display-p3 r g b).
    P3,
}
use Space::*;

/// Components that mean the same in two spaces keep `none` when a color is converted.
#[derive(PartialEq, Clone, Copy)]
enum Role {
    Red,
    Green,
    Blue,
    Lightness,
    Colorfulness,
    Hue,
    OpponentA,
    OpponentB,
    Other,
}

impl Space {
    /// The name in color-mix(), and in the `space` parameter.
    pub fn name(self) -> &'static str {
        match self {
            Srgb => "srgb",
            Linear => "srgb-linear",
            Oklab => "oklab",
            Lab => "lab",
            Oklch => "oklch",
            Lch => "lch",
            Hsl => "hsl",
            Hwb => "hwb",
            P3 => "display-p3",
        }
    }

    /// Which component is a hue.
    pub fn hue(self) -> Option<usize> {
        match self {
            Oklch | Lch => Some(2),
            Hsl | Hwb => Some(0),
            _ => None,
        }
    }

    fn roles(self) -> [Role; 3] {
        use Role::*;
        match self {
            Srgb | Linear | P3 => [Red, Green, Blue],
            Oklab | Lab => [Lightness, OpponentA, OpponentB],
            Oklch | Lch => [Lightness, Colorfulness, Hue],
            Hsl => [Hue, Colorfulness, Lightness],
            Hwb => [Hue, Other, Other],
        }
    }

    /// The rectangular space a polar one is a view of.
    fn base(self) -> Space {
        match self {
            Hsl | Hwb => Srgb,
            Lch => Lab,
            Oklch => Oklab,
            other => other,
        }
    }
}

/// `None` is the CSS keyword `none`. HSL and HWB percentages and the Lab lightness run from
/// 0 to 100; sRGB channels and the Oklab lightness from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub space: Space,
    pub c: [Option<f64>; 3],
    pub alpha: Option<f64>,
}

type V = [f64; 3];

fn mul(m: [V; 3], v: V) -> V {
    m.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
}

fn to_linear(v: f64) -> f64 {
    let abs = v.abs();
    if abs <= 0.04045 { v / 12.92 } else { v.signum() * ((abs + 0.055) / 1.055).powf(2.4) }
}

fn from_linear(v: f64) -> f64 {
    let abs = v.abs();
    if abs > 0.0031308 { v.signum() * (1.055 * abs.powf(1.0 / 2.4) - 0.055) } else { 12.92 * v }
}

const LINEAR_TO_XYZ: [V; 3] = [
    [506752.0 / 1228815.0, 87881.0 / 245763.0, 12673.0 / 70218.0],
    [87098.0 / 409605.0, 175762.0 / 245763.0, 12673.0 / 175545.0],
    [7918.0 / 409605.0, 87881.0 / 737289.0, 1001167.0 / 1053270.0],
];
const XYZ_TO_LINEAR: [V; 3] = [
    [12831.0 / 3959.0, -329.0 / 214.0, -1974.0 / 3959.0],
    [-851781.0 / 878810.0, 1648619.0 / 878810.0, 36519.0 / 878810.0],
    [705.0 / 12673.0, -2585.0 / 12673.0, 705.0 / 667.0],
];
const P3_TO_XYZ: [V; 3] = [
    [608311.0 / 1250200.0, 189793.0 / 714400.0, 198249.0 / 1000160.0],
    [35783.0 / 156275.0, 247089.0 / 357200.0, 198249.0 / 2500400.0],
    [0.0, 32229.0 / 714400.0, 5220557.0 / 5000800.0],
];
const D65_TO_D50: [V; 3] = [
    [1.0479297925449969, 0.022946870601609652, -0.05019226628920524],
    [0.02962780877005599, 0.9904344267538799, -0.017073799063418826],
    [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371],
];
const D50_TO_D65: [V; 3] = [
    [0.955473421488075, -0.02309845494876471, 0.06325924320057072],
    [-0.0283697093338637, 1.0099953980813041, 0.021041441191917323],
    [0.012314014864481998, -0.020507649298898964, 1.330365926242124],
];
const D50: V = [0.3457 / 0.3585, 1.0, (1.0 - 0.3457 - 0.3585) / 0.3585];
const XYZ_TO_LMS: [V; 3] = [
    [0.8190224379967030, 0.3619062600528904, -0.1288737815209879],
    [0.0329836539323885, 0.9292868615863434, 0.0361446663506424],
    [0.0481771893596242, 0.2642395317527308, 0.6335478284694309],
];
const LMS_TO_OKLAB: [V; 3] = [
    [0.2104542683093140, 0.7936177747023054, -0.0040720430116193],
    [1.9779985324311684, -2.4285922420485799, 0.4505937096174110],
    [0.0259040424655478, 0.7827717124575296, -0.8086757549230774],
];
const LMS_TO_XYZ: [V; 3] = [
    [1.2268798758459243, -0.5578149944602171, 0.2813910456659647],
    [-0.0405757452148008, 1.1122868032803170, -0.0717110580655164],
    [-0.0763729366746601, -0.4214933324022432, 1.5869240198367816],
];
const OKLAB_TO_LMS: [V; 3] = [
    [1.0, 0.3963377773761749, 0.2158037573099136],
    [1.0, -0.1055613458156586, -0.0638541728258133],
    [1.0, -0.0894841775298119, -1.2914855480194092],
];
const EPSILON: f64 = 216.0 / 24389.0;
const KAPPA: f64 = 24389.0 / 27.0;

fn rect_to_xyz(space: Space, v: V) -> V {
    match space {
        Linear => mul(LINEAR_TO_XYZ, v),
        P3 => mul(P3_TO_XYZ, v.map(to_linear)),
        Lab => {
            let fy = (v[0] + 16.0) / 116.0;
            let f = [fy + v[1] / 500.0, fy, fy - v[2] / 200.0];
            let part = |f: f64| if f.powi(3) > EPSILON { f.powi(3) } else { (116.0 * f - 16.0) / KAPPA };
            mul(D50_TO_D65, [part(f[0]) * D50[0], part(f[1]) * D50[1], part(f[2]) * D50[2]])
        }
        Oklab => mul(LMS_TO_XYZ, mul(OKLAB_TO_LMS, v).map(|x| x.powi(3))),
        _ => mul(LINEAR_TO_XYZ, v.map(to_linear)),
    }
}

fn xyz_to_rect(space: Space, xyz: V) -> V {
    match space {
        Linear => mul(XYZ_TO_LINEAR, xyz),
        Lab => {
            let d50 = mul(D65_TO_D50, xyz);
            let f = |i: usize| {
                let t = d50[i] / D50[i];
                if t > EPSILON { t.cbrt() } else { (KAPPA * t + 16.0) / 116.0 }
            };
            [116.0 * f(1) - 16.0, 500.0 * (f(0) - f(1)), 200.0 * (f(1) - f(2))]
        }
        Oklab => mul(LMS_TO_OKLAB, mul(XYZ_TO_LMS, xyz).map(f64::cbrt)),
        _ => mul(XYZ_TO_LINEAR, xyz).map(from_linear),
    }
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> V {
    let (s, l) = (s / 100.0, l / 100.0);
    [0.0, 8.0, 4.0].map(|n| {
        let k = (n + h.rem_euclid(360.0) / 30.0) % 12.0;
        l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    })
}

fn polar_to_base(space: Space, v: V) -> V {
    match space {
        Hsl => hsl_to_rgb(v[0], v[1], v[2]),
        Hwb => {
            let (w, b) = (v[1] / 100.0, v[2] / 100.0);
            if w + b >= 1.0 {
                return [w / (w + b); 3];
            }
            hsl_to_rgb(v[0], 100.0, 50.0).map(|c| c * (1.0 - w - b) + w)
        }
        Lch | Oklch => {
            let h = v[2].to_radians();
            [v[0], v[1] * h.cos(), v[1] * h.sin()]
        }
        _ => v,
    }
}

/// A gray has no hue. The limits for "gray" are those of the sample code in CSS Color 4.
fn base_to_polar(space: Space, v: V) -> [Option<f64>; 3] {
    match space {
        Hsl | Hwb => {
            let [r, g, b] = v;
            let (max, min) = (r.max(g).max(b), r.min(g).min(b));
            let d = max - min;
            let mut hue = if d == 0.0 {
                0.0
            } else if max == r {
                (g - b) / d
            } else if max == g {
                (b - r) / d + 2.0
            } else {
                (r - g) / d + 4.0
            } * 60.0;
            if space == Hwb {
                let gray = min + 1.0 - max >= 1.0 - 1e-5;
                return [(!gray).then_some(hue.rem_euclid(360.0)), Some(min * 100.0), Some((1.0 - max) * 100.0)];
            }
            let l = (max + min) / 2.0;
            let mut s = if d == 0.0 || l.abs() <= 1e-5 || (1.0 - l).abs() < 1e-5 { 0.0 } else { (max - l) / l.min(1.0 - l) };
            if s < 0.0 {
                hue += 180.0;
                s = -s;
            }
            let gray = s <= 1e-5;
            [(!gray).then_some(hue.rem_euclid(360.0)), Some(if gray { 0.0 } else { s * 100.0 }), Some(l * 100.0)]
        }
        Lch | Oklch => {
            let chroma = v[1].hypot(v[2]);
            let gray = chroma <= if space == Lch { 0.0015 } else { 0.000004 };
            [Some(v[0]), Some(chroma), (!gray).then_some(v[2].atan2(v[1]).to_degrees().rem_euclid(360.0))]
        }
        _ => v.map(Some),
    }
}

impl Color {
    pub fn new(space: Space, c: V, alpha: f64) -> Color {
        Color { space, c: c.map(Some), alpha: Some(alpha) }
    }

    pub fn values(&self) -> V {
        self.c.map(|v| v.unwrap_or(0.0))
    }

    /// The same color in another space. `none` is kept where the other space has the same
    /// component, and a gray has no hue. A color already in that space is not changed.
    pub fn to(&self, space: Space) -> Color {
        if space == self.space {
            return *self;
        }
        let (from, base) = (self.space.base(), space.base());
        let mut v = polar_to_base(self.space, self.values());
        if from != base {
            v = xyz_to_rect(base, rect_to_xyz(from, v));
        }
        let mut c = base_to_polar(space, v);
        let (old, new) = (self.space.roles(), space.roles());
        let shared = |r: Role| r != Role::Other && old.contains(&r) && new.contains(&r);
        for i in 0..3 {
            if shared(new[i]) && (0..3).any(|j| old[j] == new[i] && self.c[j].is_none()) {
                c[i] = None;
            }
        }
        // The components without a counterpart are one set: all missing stays all missing.
        let mut rest = (0..3).filter(|&j| !shared(old[j])).peekable();
        if rest.peek().is_some() && rest.all(|j| self.c[j].is_none()) {
            (0..3).filter(|&i| !shared(new[i])).for_each(|i| c[i] = None);
        }
        Color { space, c, alpha: self.alpha }
    }

    /// `none` counts as 0 when a color is shown.
    pub fn without_none(&self) -> Color {
        Color { c: self.values().map(Some), alpha: Some(self.alpha.unwrap_or(0.0)), ..*self }
    }

    pub fn srgb(&self) -> V {
        self.to(Srgb).values()
    }

    /// One step of color-mix(): `t` is the share of `other`. Both must be in one space.
    /// https://www.w3.org/TR/css-color-4/#interpolation
    pub fn interpolate(&self, other: &Color, t: f64) -> Color {
        let hue = self.space.hue();
        let lerp = |a: f64, b: f64| a * (1.0 - t) + b * t;
        let filled = |a: Option<f64>, b: Option<f64>| Some((a.or(b)?, b.or(a)?));
        let alpha = filled(self.alpha, other.alpha);
        let (aa, ab) = alpha.unwrap_or((1.0, 1.0));
        let total = lerp(aa, ab);
        let mut c = [None; 3];
        for i in 0..3 {
            let Some((a, b)) = filled(self.c[i], other.c[i]) else { continue };
            c[i] = Some(if hue == Some(i) {
                let (a, b) = (a.rem_euclid(360.0), b.rem_euclid(360.0));
                // The shorter way around the circle.
                let b = if b - a > 180.0 { b - 360.0 } else if b - a < -180.0 { b + 360.0 } else { b };
                lerp(a, b).rem_euclid(360.0)
            } else if total == 0.0 {
                0.0
            } else {
                lerp(a * aa, b * ab) / total
            });
        }
        Color { space: self.space, c, alpha: alpha.map(|_| total) }
    }
}

/// Rounding noise below this is not "outside sRGB".
const GAMUT_NOISE: f64 = 0.000075;

fn in_gamut(rgb: V) -> bool {
    rgb.iter().all(|c| (-GAMUT_NOISE..=1.0 + GAMUT_NOISE).contains(c))
}

pub fn clip(rgb: V) -> V {
    rgb.map(|c| c.clamp(0.0, 1.0))
}

/// The nearest sRGB color, and whether the color had to change for it: "Binary Search Gamut
/// Mapping with Local MINDE", https://www.w3.org/TR/css-color-4/#binsearch
pub fn map_to_srgb(color: &Color) -> (V, bool) {
    let rgb = color.srgb();
    if in_gamut(rgb) {
        return (clip(rgb), false);
    }
    const JND: f64 = 0.02;
    const STEP: f64 = 0.0001;
    let origin = color.to(Oklch).values();
    if origin[0] >= 1.0 {
        return ([1.0; 3], true);
    }
    if origin[0] <= 0.0 {
        return ([0.0; 3], true);
    }
    // The clipped color, its distance from the wanted one, and whether that one is in sRGB.
    let attempt = |chroma: f64| {
        let wanted = Color::new(Oklch, [origin[0], chroma, origin[2]], 1.0);
        let rgb = wanted.srgb();
        let clipped = clip(rgb);
        let (a, b) = (wanted.to(Oklab).values(), Color::new(Srgb, clipped, 1.0).to(Oklab).values());
        let distance = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
        (clipped, distance, in_gamut(rgb))
    };
    let (mut clipped, distance, _) = attempt(origin[1]);
    if distance < JND {
        return (clipped, true);
    }
    let (mut min, mut max, mut min_in_gamut) = (0.0, origin[1], true);
    while max - min > STEP {
        let chroma = (min + max) / 2.0;
        let (c, distance, inside) = attempt(chroma);
        if min_in_gamut && inside {
            min = chroma;
            continue;
        }
        clipped = c;
        if distance >= JND {
            max = chroma;
        } else if JND - distance < STEP {
            break;
        } else {
            min_in_gamut = false;
            min = chroma;
        }
    }
    (clipped, true)
}
