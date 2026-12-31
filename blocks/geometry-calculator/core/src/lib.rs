//! geometry-calculator core — pure geometry, shared by the chat skill block and
//! the standalone web page. No wafer/wasm-bindgen deps.
//!
//! Given a shape name and its dimensions, computes the relevant measures:
//! - 2D shapes return `area` and `perimeter`.
//! - 3D shapes return `surface_area` and `volume`.
//!
//! Every dimension is interpreted in the same (unitless) length unit the caller
//! supplies; results are areas in unit², volumes in unit³. All math is `f64`.

use serde::Serialize;

/// One named numeric measure of the shape (e.g. "area", "volume").
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Measure {
    /// Measure name: "area", "perimeter", "surface_area", or "volume".
    pub name: String,
    /// The computed value, rounded to 6 decimal places, or to 6 significant
    /// figures when it is below 0.1.
    pub value: f64,
    /// The unit suffix relative to the input length unit: "" (length),
    /// "²" (area), or "³" (volume).
    pub unit: String,
}

/// Structured geometry result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Geometry {
    /// The canonical shape name (e.g. "circle", "rectangular_prism").
    pub shape: String,
    /// Whether the shape is "2D" or "3D".
    pub dimensionality: String,
    /// The input dimensions echoed back, in the order they were consumed.
    pub dimensions: Vec<DimensionEcho>,
    /// The computed measures (area/perimeter for 2D, surface_area/volume for 3D).
    pub measures: Vec<Measure>,
    /// Human-readable one-line summary.
    pub summary: String,
}

/// An input dimension echoed in the result for transparency.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DimensionEcho {
    /// Dimension label (e.g. "radius", "width", "height").
    pub name: String,
    /// The supplied value.
    pub value: f64,
}

const PI: f64 = std::f64::consts::PI;

/// Most sides a regular polygon may have. Every whole number up to here is held
/// exactly by an `f64`.
const MAX_SIDES: f64 = 1e15;

/// How far measured lengths may disagree before they are called contradictory.
/// Generous, because people enter heights rounded to two figures.
const FIT_TOLERANCE: f64 = 0.05;
/// How far rounding may have moved each leg when both are off.
const LEG_ROUNDING: f64 = 0.03;

/// Round to 6 decimals to keep output tidy and deterministic across platforms.
/// Below 0.1 that would leave too few digits (or none), so small values keep 6
/// significant figures instead.
fn round_value(x: f64) -> f64 {
    if x.abs() < 0.1 {
        return format!("{x:.5e}").parse().unwrap_or(x);
    }
    let scaled = x * 1_000_000.0;
    if scaled.is_finite() {
        scaled.round() / 1_000_000.0
    } else {
        x
    }
}

fn echo(name: &str, value: f64) -> DimensionEcho {
    DimensionEcho {
        name: name.to_string(),
        value,
    }
}

/// Build a measure. Every measure of a real shape is a positive number, so a
/// value that overflowed or underflowed is an error, not a result.
fn measure(name: &str, value: f64, unit: &str) -> Result<Measure, String> {
    if !value.is_normal() {
        let size = if value.is_finite() { "small" } else { "large" };
        return Err(format!(
            "the {} is too {size} to calculate with these dimensions",
            name.replace('_', " ")
        ));
    }
    Ok(Measure {
        name: name.to_string(),
        value: round_value(value),
        unit: unit.to_string(),
    })
}

/// Validate that a dimension is finite and strictly positive.
fn require_positive(label: &str, v: f64) -> Result<(), String> {
    if !v.is_finite() {
        return Err(format!("{label} must be a finite number"));
    }
    if v <= 0.0 {
        return Err(format!("{label} must be greater than zero (got {v})"));
    }
    Ok(())
}

/// `a·b·c`, multiplied in an order whose first step neither overflows nor
/// underflows when the full product is representable.
fn product3(a: f64, b: f64, c: f64) -> f64 {
    for (x, y, z) in [(a, b, c), (a, c, b), (b, c, a)] {
        if (x * y).is_normal() {
            return x * y * z;
        }
    }
    a * b * c
}

/// Hypotenuse for a slant height, safe where the squares leave `f64` range.
fn slant_height(run: f64, h: f64) -> f64 {
    let squared = run * run + h * h;
    if squared.is_normal() {
        squared.sqrt()
    } else {
        run.hypot(h)
    }
}

/// Exact ellipse perimeter, `4a·E(e)`, by the arithmetic-geometric mean.
fn ellipse_perimeter(r1: f64, r2: f64) -> f64 {
    let major = r1.max(r2);
    let ratio = r1.min(r2) / major;
    if ratio < 1e-10 {
        // Flat ellipse: the correction to 4a is of order ratio², below f64.
        return 4.0 * major;
    }
    let (mut a, mut g) = (1.0_f64, ratio);
    let mut weight = 0.5;
    let mut sum = weight * (1.0 - ratio * ratio);
    // Converges quadratically; the bound only guards against a last-bit cycle.
    for _ in 0..40 {
        let c = (a - g) / 2.0;
        if c.abs() < 1e-17 {
            break;
        }
        (a, g) = ((a + g) / 2.0, (a * g).sqrt());
        weight *= 2.0;
        sum += weight * c * c;
    }
    major * (2.0 * PI * (1.0 - sum) / a)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= FIT_TOLERANCE * a.max(b)
}

/// A slanted side joins two parallel lines `height` apart, so it cannot be
/// shorter than `height`, apart from rounding.
fn reaches(side: f64, height: f64) -> bool {
    side >= height || close(side, height)
}

fn require_reaches(label: &str, side: f64, height: f64) -> Result<(), String> {
    if reaches(side, height) {
        return Ok(());
    }
    Err(format!(
        "{label}={side} is shorter than height={height}, which is impossible: \
         a slanted side is at least as long as the height"
    ))
}

/// Can legs `a` and `b` join two parallel sides that are `height` apart and
/// differ in length by `offset`? A triangle is the case where one parallel side
/// is zero, so `offset` is its base.
/// `longest` is the longer parallel side, which may be rounded as well.
fn legs_fit(offset: f64, longest: f64, height: f64, a: f64, b: f64) -> bool {
    let run = |leg: f64| (leg - height).max(0.0).sqrt() * (leg + height).sqrt();
    // From one leg, the other must span the rest of the offset; a leg may also
    // lean outwards.
    let follows = |known: f64, other: f64| {
        close(height.hypot(offset - run(known)), other)
            || close(height.hypot(offset + run(known)), other)
    };
    // One rounded digit in a nearly upright leg moves its foot a long way, so
    // also try every length that both legs may have had before rounding.
    let range = |leg: f64| (run(leg * (1.0 - LEG_ROUNDING)), run(leg * (1.0 + LEG_ROUNDING)));
    let ((a_min, a_max), (b_min, b_max)) = (range(a), range(b));
    let slack = FIT_TOLERANCE * longest;
    let between = |low: f64, high: f64| offset + slack >= low && offset - slack <= high;
    let rounded = between(a_min + b_min, a_max + b_max)
        || between((a_min - b_max).max(b_min - a_max), (a_max - b_min).max(b_max - a_min));
    reaches(a, height) && reaches(b, height) && (follows(a, b) || follows(b, a) || rounded)
}

/// Check that three sides, a base and a height describe the same triangle.
fn check_triangle(base: f64, h: f64, a: f64, b: f64, c: f64) -> Result<(), String> {
    let with_base_first = [(a, b, c), (b, a, c), (c, a, b)];
    if !with_base_first.iter().any(|t| close(t.0, base)) {
        return Err(format!(
            "base={base} is not one of the sides given (side_a={a}, side_b={b}, \
             side_c={c}); the base must be one of the triangle's three sides"
        ));
    }
    if !with_base_first
        .iter()
        .any(|t| close(t.0, base) && legs_fit(base, base, h, t.1, t.2))
    {
        return Err(format!(
            "height={h} on base={base} does not match a triangle with side_a={a}, \
             side_b={b}, side_c={c}; check the figures, or leave the sides out to \
             get the area only"
        ));
    }
    Ok(())
}

/// Validate and echo the optional sides that were supplied. When only some of
/// them were, returns a note naming the ones the perimeter still needs.
fn optional_sides(
    d: &Dimensions,
    names: &[&str],
    dims: &mut Vec<DimensionEcho>,
) -> Result<Option<String>, String> {
    let mut missing = Vec::new();
    for name in names {
        match d.opt(name) {
            Some(v) => {
                require_positive(name, v)?;
                dims.push(echo(name, v));
            }
            None => missing.push(*name),
        }
    }
    if missing.is_empty() || missing.len() == names.len() {
        return Ok(None);
    }
    Ok(Some(format!(
        "perimeter not calculated: it also needs {}",
        missing.join(" and ")
    )))
}

/// Compute geometry for a shape from its dimensions.
///
/// `shape` is matched case-insensitively and tolerates spaces, hyphens and
/// underscores (e.g. "Rectangular Prism" == "rectangular_prism"). The dimension
/// parameters relevant to the chosen shape are read; the rest are ignored. A
/// missing-or-non-positive required dimension is an error, and so are lengths
/// that cannot belong to one shape and results outside the range of `f64`.
///
/// Recognised shapes and the dimensions they use:
/// - `square` — `side`
/// - `rectangle` — `width`, `height`
/// - `triangle` — `base`, `height` (area); `side_a`/`side_b`/`side_c` (perimeter, optional)
/// - `circle` — `radius`
/// - `ellipse` — `radius_a`, `radius_b` (the two semi-axes, either order)
/// - `trapezoid` — `base`, `top` (parallel sides), `height`; `side_a`/`side_b` (legs, optional)
/// - `parallelogram` — `base`, `side_a` (slant side), `height`
/// - `regular_polygon` — `sides` (count), `side` (edge length)
/// - `cube` — `side`
/// - `rectangular_prism` (box) — `width`, `height`, `length`
/// - `sphere` — `radius`
/// - `cylinder` — `radius`, `height`
/// - `cone` — `radius`, `height`
/// - `pyramid` — square base: `base`, `height`
pub fn compute(shape: &str, d: &Dimensions) -> Result<Geometry, String> {
    let canon = normalize_shape(shape);
    match canon.as_str() {
        "square" => {
            let s = d.get("side")?;
            require_positive("side", s)?;
            geom_2d("square", vec![echo("side", s)], s * s, 4.0 * s)
        }
        "rectangle" => {
            let w = d.get("width")?;
            let h = d.get("height")?;
            require_positive("width", w)?;
            require_positive("height", h)?;
            geom_2d(
                "rectangle",
                vec![echo("width", w), echo("height", h)],
                w * h,
                2.0 * (w + h),
            )
        }
        "triangle" => {
            for name in ["base", "height"] {
                if d.opt(name).is_none() {
                    return Err(format!(
                        "missing required dimension '{name}' for this shape: a triangle \
                         needs base and height for its area; side_a, side_b and side_c \
                         only add the perimeter"
                    ));
                }
            }
            let base = d.get("base")?;
            let h = d.get("height")?;
            require_positive("base", base)?;
            require_positive("height", h)?;
            let area = 0.5 * base * h;
            let mut dims = vec![echo("base", base), echo("height", h)];
            let mut measures = vec![measure("area", area, "²")?];
            let note = optional_sides(d, &["side_a", "side_b", "side_c"], &mut dims)?;
            if let (Some(a), Some(b), Some(c)) =
                (d.opt("side_a"), d.opt("side_b"), d.opt("side_c"))
            {
                if !triangle_inequality(a, b, c) {
                    return Err(format!(
                        "side_a={a}, side_b={b}, side_c={c} violate the triangle inequality"
                    ));
                }
                check_triangle(base, h, a, b, c)?;
                measures.push(measure("perimeter", a + b + c, "")?);
            }
            Ok(geometry("triangle", "2D", dims, measures, note))
        }
        "circle" => {
            let r = d.get("radius")?;
            require_positive("radius", r)?;
            geom_2d(
                "circle",
                vec![echo("radius", r)],
                PI * r * r,
                2.0 * PI * r,
            )
        }
        "ellipse" => {
            let a = d.get("radius_a")?;
            let b = d.get("radius_b")?;
            require_positive("radius_a", a)?;
            require_positive("radius_b", b)?;
            let area = PI * a * b;
            let perim = ellipse_perimeter(a, b);
            geom_2d(
                "ellipse",
                vec![echo("radius_a", a), echo("radius_b", b)],
                area,
                perim,
            )
        }
        "trapezoid" => {
            let base = d.get("base")?;
            let top = d.get("top")?;
            let h = d.get("height")?;
            require_positive("base", base)?;
            require_positive("top", top)?;
            require_positive("height", h)?;
            let area = 0.5 * (base + top) * h;
            let mut dims = vec![echo("base", base), echo("top", top), echo("height", h)];
            let mut measures = vec![measure("area", area, "²")?];
            let note = optional_sides(d, &["side_a", "side_b"], &mut dims)?;
            for name in ["side_a", "side_b"] {
                if let Some(leg) = d.opt(name) {
                    require_reaches(name, leg, h)?;
                }
            }
            if let (Some(la), Some(lb)) = (d.opt("side_a"), d.opt("side_b")) {
                if !legs_fit((base - top).abs(), base.max(top), h, la, lb) {
                    return Err(format!(
                        "legs side_a={la} and side_b={lb} cannot join parallel sides \
                         base={base} and top={top} at height={h}; check the figures, \
                         or leave the legs out to get the area only"
                    ));
                }
                measures.push(measure("perimeter", base + top + la + lb, "")?);
            }
            Ok(geometry("trapezoid", "2D", dims, measures, note))
        }
        "parallelogram" => {
            let base = d.get("base")?;
            let side = d.get("side_a")?;
            let h = d.get("height")?;
            require_positive("base", base)?;
            require_positive("side_a", side)?;
            require_positive("height", h)?;
            require_reaches("side_a", side, h)?;
            geom_2d(
                "parallelogram",
                vec![echo("base", base), echo("side_a", side), echo("height", h)],
                base * h,
                2.0 * (base + side),
            )
        }
        "regular_polygon" => {
            let n = d.get("sides")?;
            let s = d.get("side")?;
            if !n.is_finite() || n < 3.0 || n.fract() != 0.0 {
                return Err(format!("sides must be a whole number >= 3 (got {n})"));
            }
            if n > MAX_SIDES {
                return Err(format!("sides must be at most {MAX_SIDES} (got {n})"));
            }
            require_positive("side", s)?;
            let divisor = 4.0 * (PI / n).tan();
            let squared = n * s * s;
            let area = if squared.is_normal() {
                squared / divisor
            } else {
                n * s * (s / divisor)
            };
            geom_2d(
                "regular_polygon",
                vec![echo("sides", n), echo("side", s)],
                area,
                n * s,
            )
        }
        "cube" => {
            let s = d.get("side")?;
            require_positive("side", s)?;
            geom_3d("cube", vec![echo("side", s)], 6.0 * s * s, product3(s, s, s))
        }
        "rectangular_prism" => {
            let w = d.get("width")?;
            let h = d.get("height")?;
            let l = d.get("length")?;
            require_positive("width", w)?;
            require_positive("height", h)?;
            require_positive("length", l)?;
            let sa = 2.0 * (w * h + w * l + h * l);
            geom_3d(
                "rectangular_prism",
                vec![echo("width", w), echo("height", h), echo("length", l)],
                sa,
                product3(w, h, l),
            )
        }
        "sphere" => {
            let r = d.get("radius")?;
            require_positive("radius", r)?;
            geom_3d(
                "sphere",
                vec![echo("radius", r)],
                4.0 * PI * r * r,
                product3((4.0 / 3.0) * PI * r, r, r),
            )
        }
        "cylinder" => {
            let r = d.get("radius")?;
            let h = d.get("height")?;
            require_positive("radius", r)?;
            require_positive("height", h)?;
            geom_3d(
                "cylinder",
                vec![echo("radius", r), echo("height", h)],
                2.0 * PI * r * (r + h),
                product3(PI * r, r, h),
            )
        }
        "cone" => {
            let r = d.get("radius")?;
            let h = d.get("height")?;
            require_positive("radius", r)?;
            require_positive("height", h)?;
            let slant = slant_height(r, h);
            geom_3d(
                "cone",
                vec![echo("radius", r), echo("height", h)],
                PI * r * (r + slant),
                product3((1.0 / 3.0) * PI * r, r, h),
            )
        }
        "pyramid" => {
            // Square-based right pyramid.
            let base = d.get("base")?;
            let h = d.get("height")?;
            require_positive("base", base)?;
            require_positive("height", h)?;
            let slant = slant_height(base / 2.0, h);
            let sa = base * base + 2.0 * base * slant;
            geom_3d(
                "pyramid",
                vec![echo("base", base), echo("height", h)],
                sa,
                product3((1.0 / 3.0) * base, base, h),
            )
        }
        other => Err(format!(
            "unknown shape '{other}'. Supported: square, rectangle, triangle, \
             circle, ellipse, trapezoid, parallelogram, regular_polygon, cube, \
             rectangular_prism, sphere, cylinder, cone, pyramid"
        )),
    }
}

/// Same as [`compute`] but returns the result as a pretty-printed JSON string
/// (for the web page). Errors are returned as the error string.
pub fn compute_json(shape: &str, d: &Dimensions) -> Result<String, String> {
    let g = compute(shape, d)?;
    serde_json::to_string_pretty(&g).map_err(|e| format!("serialization failed: {e}"))
}

fn geom_2d(
    shape: &str,
    dims: Vec<DimensionEcho>,
    area: f64,
    perimeter: f64,
) -> Result<Geometry, String> {
    let measures = vec![
        measure("area", area, "²")?,
        measure("perimeter", perimeter, "")?,
    ];
    Ok(geometry(shape, "2D", dims, measures, None))
}

fn geom_3d(
    shape: &str,
    dims: Vec<DimensionEcho>,
    surface_area: f64,
    volume: f64,
) -> Result<Geometry, String> {
    let measures = vec![
        measure("surface_area", surface_area, "²")?,
        measure("volume", volume, "³")?,
    ];
    Ok(geometry(shape, "3D", dims, measures, None))
}

fn geometry(
    shape: &str,
    dim: &str,
    dimensions: Vec<DimensionEcho>,
    measures: Vec<Measure>,
    note: Option<String>,
) -> Geometry {
    // The exponent needs a unit to sit on: "16²" would read as 256.
    let parts: Vec<String> = measures
        .iter()
        .map(|m| format!("{} = {} units{}", m.name, plain_number(m.value), m.unit))
        .collect();
    let mut summary = format!("{shape} ({dim}): {}", parts.join(", "));
    if let Some(note) = note {
        summary.push_str("; ");
        summary.push_str(&note);
    }
    Geometry {
        shape: shape.into(),
        dimensionality: dim.into(),
        dimensions,
        measures,
        summary,
    }
}

/// A number for the summary: plain digits, or an exponent where plain digits
/// would mostly be zeros (the same limits JavaScript uses).
fn plain_number(x: f64) -> String {
    if (1e-6..1e21).contains(&x) {
        x.to_string()
    } else {
        format!("{x:e}")
    }
}

fn triangle_inequality(a: f64, b: f64, c: f64) -> bool {
    a + b > c && a + c > b && b + c > a
}

/// Normalize a shape name: lowercase, collapse spaces/hyphens to underscores,
/// and map common aliases to the canonical name.
fn normalize_shape(s: &str) -> String {
    let lower: String = s
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c == ' ' || c == '-' { '_' } else { c })
        .collect();
    match lower.as_str() {
        "box" | "cuboid" | "rectangular_box" => "rectangular_prism".into(),
        "oval" => "ellipse".into(),
        "polygon" | "n_gon" | "ngon" => "regular_polygon".into(),
        other => other.into(),
    }
}

/// The full set of optional dimension inputs. Each field is `None` when unset.
/// `compute` reads only the fields relevant to the chosen shape.
#[derive(Debug, Clone, Default)]
pub struct Dimensions {
    pub side: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub length: Option<f64>,
    pub radius: Option<f64>,
    pub radius_a: Option<f64>,
    pub radius_b: Option<f64>,
    pub base: Option<f64>,
    pub top: Option<f64>,
    pub sides: Option<f64>,
    pub side_a: Option<f64>,
    pub side_b: Option<f64>,
    pub side_c: Option<f64>,
}

impl Dimensions {
    fn opt(&self, name: &str) -> Option<f64> {
        match name {
            "side" => self.side,
            "width" => self.width,
            "height" => self.height,
            "length" => self.length,
            "radius" => self.radius,
            "radius_a" => self.radius_a,
            "radius_b" => self.radius_b,
            "base" => self.base,
            "top" => self.top,
            "sides" => self.sides,
            "side_a" => self.side_a,
            "side_b" => self.side_b,
            "side_c" => self.side_c,
            _ => None,
        }
    }

    /// Fetch a required dimension, erroring if it was not supplied.
    fn get(&self, name: &str) -> Result<f64, String> {
        self.opt(name)
            .ok_or_else(|| format!("missing required dimension '{name}' for this shape"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d() -> Dimensions {
        Dimensions::default()
    }

    fn val(g: &Geometry, name: &str) -> f64 {
        g.measures.iter().find(|m| m.name == name).unwrap().value
    }

    #[test]
    fn circle_area_and_perimeter() {
        let mut dim = d();
        dim.radius = Some(2.0);
        let g = compute("circle", &dim).unwrap();
        assert_eq!(g.dimensionality, "2D");
        assert!((val(&g, "area") - 12.566371).abs() < 1e-5, "{}", val(&g, "area"));
        assert!((val(&g, "perimeter") - 12.566371).abs() < 1e-5);
    }

    #[test]
    fn rectangle_area_and_perimeter() {
        let mut dim = d();
        dim.width = Some(3.0);
        dim.height = Some(4.0);
        let g = compute("rectangle", &dim).unwrap();
        assert_eq!(val(&g, "area"), 12.0);
        assert_eq!(val(&g, "perimeter"), 14.0);
    }

    #[test]
    fn square_via_side() {
        let mut dim = d();
        dim.side = Some(5.0);
        let g = compute("square", &dim).unwrap();
        assert_eq!(val(&g, "area"), 25.0);
        assert_eq!(val(&g, "perimeter"), 20.0);
    }

    #[test]
    fn triangle_area_without_sides_has_no_perimeter() {
        let mut dim = d();
        dim.base = Some(6.0);
        dim.height = Some(4.0);
        let g = compute("triangle", &dim).unwrap();
        assert_eq!(val(&g, "area"), 12.0);
        assert!(g.measures.iter().all(|m| m.name != "perimeter"));
    }

    #[test]
    fn triangle_with_sides_has_perimeter() {
        let mut dim = d();
        dim.base = Some(3.0);
        dim.height = Some(4.0);
        dim.side_a = Some(3.0);
        dim.side_b = Some(4.0);
        dim.side_c = Some(5.0);
        let g = compute("triangle", &dim).unwrap();
        assert_eq!(val(&g, "area"), 6.0);
        assert_eq!(val(&g, "perimeter"), 12.0);
    }

    #[test]
    fn triangle_inequality_rejected() {
        let mut dim = d();
        dim.base = Some(1.0);
        dim.height = Some(1.0);
        dim.side_a = Some(1.0);
        dim.side_b = Some(1.0);
        dim.side_c = Some(10.0);
        let err = compute("triangle", &dim).unwrap_err();
        assert!(err.contains("triangle inequality"), "{err}");
    }

    #[test]
    fn sphere_surface_and_volume() {
        let mut dim = d();
        dim.radius = Some(3.0);
        let g = compute("sphere", &dim).unwrap();
        assert_eq!(g.dimensionality, "3D");
        assert!((val(&g, "surface_area") - 113.097336).abs() < 1e-4);
        assert!((val(&g, "volume") - 113.097336).abs() < 1e-4);
    }

    #[test]
    fn cube_surface_and_volume() {
        let mut dim = d();
        dim.side = Some(2.0);
        let g = compute("cube", &dim).unwrap();
        assert_eq!(val(&g, "surface_area"), 24.0);
        assert_eq!(val(&g, "volume"), 8.0);
    }

    #[test]
    fn rectangular_prism_box_alias() {
        let mut dim = d();
        dim.width = Some(2.0);
        dim.height = Some(3.0);
        dim.length = Some(4.0);
        let g = compute("box", &dim).unwrap();
        assert_eq!(g.shape, "rectangular_prism");
        assert_eq!(val(&g, "volume"), 24.0);
        assert_eq!(val(&g, "surface_area"), 52.0);
    }

    #[test]
    fn cylinder_volume() {
        let mut dim = d();
        dim.radius = Some(2.0);
        dim.height = Some(5.0);
        let g = compute("cylinder", &dim).unwrap();
        assert!((val(&g, "volume") - 62.831853).abs() < 1e-4);
    }

    #[test]
    fn cone_volume() {
        let mut dim = d();
        dim.radius = Some(3.0);
        dim.height = Some(4.0);
        let g = compute("cone", &dim).unwrap();
        // (1/3) pi r^2 h = 12 pi
        assert!((val(&g, "volume") - 37.699112).abs() < 1e-4);
    }

    #[test]
    fn regular_polygon_hexagon() {
        let mut dim = d();
        dim.sides = Some(6.0);
        dim.side = Some(2.0);
        let g = compute("regular_polygon", &dim).unwrap();
        assert_eq!(val(&g, "perimeter"), 12.0);
        // area of regular hexagon side 2 = (3*sqrt(3)/2)*4 ≈ 10.392305
        assert!((val(&g, "area") - 10.392305).abs() < 1e-4, "{}", val(&g, "area"));
    }

    #[test]
    fn ellipse_area() {
        let mut dim = d();
        dim.radius_a = Some(4.0);
        dim.radius_b = Some(2.0);
        let g = compute("ellipse", &dim).unwrap();
        assert!((val(&g, "area") - 25.132741).abs() < 1e-4);
    }

    #[test]
    fn pyramid_volume() {
        let mut dim = d();
        dim.base = Some(3.0);
        dim.height = Some(4.0);
        let g = compute("pyramid", &dim).unwrap();
        assert_eq!(val(&g, "volume"), 12.0);
    }

    #[test]
    fn missing_dimension_errors() {
        let dim = d();
        let err = compute("circle", &dim).unwrap_err();
        assert!(err.contains("missing required dimension 'radius'"), "{err}");
    }

    #[test]
    fn negative_dimension_errors() {
        let mut dim = d();
        dim.radius = Some(-1.0);
        let err = compute("circle", &dim).unwrap_err();
        assert!(err.contains("greater than zero"), "{err}");
    }

    #[test]
    fn unknown_shape_errors() {
        let mut dim = d();
        dim.side = Some(1.0);
        let err = compute("dodecahedron", &dim).unwrap_err();
        assert!(err.contains("unknown shape"), "{err}");
    }

    #[test]
    fn shape_name_is_case_and_separator_insensitive() {
        let mut dim = d();
        dim.width = Some(2.0);
        dim.height = Some(3.0);
        dim.length = Some(4.0);
        let g = compute("Rectangular Prism", &dim).unwrap();
        assert_eq!(g.shape, "rectangular_prism");
        let g2 = compute("rectangular-prism", &dim).unwrap();
        assert_eq!(g2.shape, "rectangular_prism");
    }

    #[test]
    fn json_round_trips() {
        let mut dim = d();
        dim.radius = Some(1.0);
        let json = compute_json("circle", &dim).unwrap();
        assert!(json.contains("\"shape\": \"circle\""));
        assert!(json.contains("\"area\""));
    }

    /// Set dimensions by name, as a caller would.
    fn dims(pairs: &[(&str, f64)]) -> Dimensions {
        let mut dim = d();
        for (name, v) in pairs {
            let field = match *name {
                "side" => &mut dim.side,
                "width" => &mut dim.width,
                "height" => &mut dim.height,
                "length" => &mut dim.length,
                "radius" => &mut dim.radius,
                "radius_a" => &mut dim.radius_a,
                "radius_b" => &mut dim.radius_b,
                "base" => &mut dim.base,
                "top" => &mut dim.top,
                "sides" => &mut dim.sides,
                "side_a" => &mut dim.side_a,
                "side_b" => &mut dim.side_b,
                "side_c" => &mut dim.side_c,
                other => panic!("no dimension {other}"),
            };
            *field = Some(*v);
        }
        dim
    }

    fn run(shape: &str, pairs: &[(&str, f64)]) -> Result<Geometry, String> {
        compute(shape, &dims(pairs))
    }

    /// Expected values computed in Python from the textbook formulas.
    #[test]
    fn small_results_keep_significant_figures() {
        for (shape, pairs, name, expected) in [
            ("sphere", vec![("radius", 0.01)], "volume", 4.18879e-6),
            ("sphere", vec![("radius", 0.005)], "volume", 5.23599e-7),
            ("cube", vec![("side", 0.005)], "volume", 1.25e-7),
            ("rectangle", vec![("width", 0.0005), ("height", 0.0005)], "area", 2.5e-7),
            ("cylinder", vec![("radius", 0.002), ("height", 0.05)], "volume", 6.28319e-7),
            ("cylinder", vec![("radius", 0.002), ("height", 0.05)], "surface_area", 6.53451e-4),
            ("circle", vec![("radius", 1e-9)], "area", 3.14159e-18),
            ("circle", vec![("radius", 1e-9)], "perimeter", 6.28319e-9),
            ("ellipse", vec![("radius_a", 1e-3), ("radius_b", 2e-4)], "perimeter", 4.20201e-3),
        ] {
            assert_eq!(val(&run(shape, &pairs).unwrap(), name), expected, "{shape} {name}");
        }
    }

    #[test]
    fn results_from_a_tenth_up_still_round_to_six_decimals() {
        // pi/4 = 0.78539816…, 4 pi = 12.56637061…
        assert_eq!(val(&run("circle", &[("radius", 0.5)]).unwrap(), "area"), 0.785398);
        assert_eq!(val(&run("circle", &[("radius", 2.0)]).unwrap(), "area"), 12.566371);
    }

    #[test]
    fn summary_attaches_exponents_to_a_unit() {
        let summary = |shape: &str, pairs: &[(&str, f64)]| run(shape, pairs).unwrap().summary;
        assert_eq!(
            summary("square", &[("side", 4.0)]),
            "square (2D): area = 16 units², perimeter = 16 units"
        );
        assert_eq!(
            summary("cube", &[("side", 3.0)]),
            "cube (3D): surface_area = 54 units², volume = 27 units³"
        );
        assert_eq!(
            summary("triangle", &[("base", 6.0), ("height", 4.0)]),
            "triangle (2D): area = 12 units²"
        );
        assert!(summary("sphere", &[("radius", 0.01)]).ends_with("volume = 0.00000418879 units³"));
        assert!(summary("cube", &[("side", 0.005)]).ends_with("volume = 1.25e-7 units³"));
        assert!(summary("square", &[("side", 1e30)]).ends_with("perimeter = 4e30 units"));
    }

    #[test]
    fn impossible_slants_are_rejected() {
        let err = run("parallelogram", &[("base", 8.0), ("height", 5.0), ("side_a", 3.0)]);
        assert!(err.unwrap_err().contains("shorter than height"));
        let trapezoid = [("base", 10.0), ("top", 6.0), ("height", 4.0)];
        let legs = |a: f64, b: f64| {
            run("trapezoid", &[&trapezoid[..], &[("side_a", a), ("side_b", b)]].concat())
        };
        assert!(legs(1.0, 1.0).unwrap_err().contains("shorter than height"));
        // Long enough, but two upright legs cannot span the 10 - 6 difference.
        assert!(legs(4.0, 4.0).unwrap_err().contains("cannot join"));
        // Isosceles: legs sqrt(4² + 2²) = 4.472136, perimeter 24.944272.
        assert_eq!(val(&legs(4.472136, 4.472136).unwrap(), "perimeter"), 24.944272);
        // Right trapezoid: legs 4 and sqrt(4² + 4²), entered rounded as 5.66.
        assert_eq!(val(&legs(4.0, 5.66).unwrap(), "perimeter"), 25.66);
        // Both legs leaning the same way: runs of 3 and 7, legs 5 and sqrt(65).
        assert_eq!(val(&legs(5.0, 8.06).unwrap(), "perimeter"), 29.06);
        // A rectangle is a parallelogram whose slant equals its height.
        let g = run("parallelogram", &[("base", 8.0), ("height", 5.0), ("side_a", 5.0)]);
        assert_eq!(val(&g.unwrap(), "perimeter"), 26.0);
    }

    #[test]
    fn triangle_sides_must_match_base_and_height() {
        let tri = |base: f64, h: f64, [a, b, c]: [f64; 3]| {
            run(
                "triangle",
                &[("base", base), ("height", h), ("side_a", a), ("side_b", b), ("side_c", c)],
            )
        };
        let err = tri(10.0, 4.0, [3.0, 4.0, 5.0]).unwrap_err();
        assert!(err.contains("not one of the sides"), "{err}");
        let err = tri(5.0, 4.0, [3.0, 4.0, 5.0]).unwrap_err();
        assert!(err.contains("does not match"), "{err}");
        // By Heron a 3-4-5 triangle has area 6, so its heights are 4, 3 and 2.4.
        for (base, h) in [(3.0, 4.0), (4.0, 3.0), (5.0, 2.4)] {
            assert_eq!(val(&tri(base, h, [3.0, 4.0, 5.0]).unwrap(), "area"), 6.0);
        }
        // Obtuse Heronian triangle: sides 4, 13, 15 have area 24, height 12 on 4.
        assert_eq!(val(&tri(4.0, 12.0, [13.0, 4.0, 15.0]).unwrap(), "area"), 24.0);
        // Equilateral, side 2: the height sqrt(3) entered rounded as 1.7.
        assert_eq!(val(&tri(2.0, 1.7, [2.0; 3]).unwrap(), "perimeter"), 6.0);
    }

    #[test]
    fn partial_sides_are_echoed_and_explained() {
        let g = run(
            "triangle",
            &[("base", 6.0), ("height", 4.0), ("side_a", 3.0), ("side_b", 4.0)],
        )
        .unwrap();
        assert_eq!(
            g.summary,
            "triangle (2D): area = 12 units²; perimeter not calculated: it also needs side_c"
        );
        assert_eq!(g.dimensions.len(), 4);
        assert_eq!(g.measures.len(), 1);
        let g = run(
            "trapezoid",
            &[("base", 10.0), ("top", 6.0), ("height", 4.0), ("side_b", 5.0)],
        )
        .unwrap();
        assert_eq!(val(&g, "area"), 32.0);
        assert!(g.summary.ends_with("it also needs side_a"), "{}", g.summary);
    }

    #[test]
    fn three_sides_alone_say_what_the_area_needs() {
        let err = run("triangle", &[("side_a", 3.0), ("side_b", 4.0), ("side_c", 5.0)]);
        assert!(err.unwrap_err().contains("needs base and height for its area"));
    }

    /// Expected values from numerical integration of the arc length in Python
    /// (midpoint rule, 2,000,000 steps per quadrant).
    #[test]
    fn ellipse_perimeter_is_exact_at_any_eccentricity() {
        for (a, b, expected) in [
            (10.0, 1.0, 40.639742),
            (1.0, 10.0, 40.639742),
            (100.0, 0.01, 400.00002),
            (5.0, 3.0, 25.526999),
            (4.0, 2.0, 19.376896),
            // A circle: 2 pi r.
            (2.0, 2.0, 12.566371),
            // Flat limit: 4a.
            (1.0, 1e-200, 4.0),
        ] {
            let g = run("ellipse", &[("radius_a", a), ("radius_b", b)]).unwrap();
            assert_eq!(val(&g, "perimeter"), expected, "a={a} b={b}");
        }
    }

    #[test]
    fn results_outside_number_range_are_errors() {
        for (shape, pairs, word) in [
            ("square", vec![("side", 1e155)], "too large"),
            ("circle", vec![("radius", 1e200)], "too large"),
            ("cube", vec![("side", 1e120)], "too large"),
            ("circle", vec![("radius", 1e-200)], "too small"),
            ("cube", vec![("side", 1e-120)], "too small"),
        ] {
            let err = run(shape, &pairs).unwrap_err();
            assert!(err.contains(word), "{shape}: {err}");
        }
        // Finite results survive extreme but valid input: 1e152² = 1e304, and
        // pi·(1e-160)²·1e160 = pi·1e-160.
        let g = run("square", &[("side", 1e152)]).unwrap();
        assert!((val(&g, "area") / 1e304 - 1.0).abs() < 1e-12);
        let g = run("cylinder", &[("radius", 1e-160), ("height", 1e160)]).unwrap();
        assert_eq!(val(&g, "volume"), 3.14159e-160);
    }

    #[test]
    fn polygon_side_count_is_capped() {
        let polygon = |n: f64| run("regular_polygon", &[("sides", n), ("side", 2.0)]);
        assert!(polygon(1e18).unwrap_err().contains("at most 1000000000000000"));
        // With so many sides it is a circle of circumference n·s = 2e15, whose
        // area is (2e15)² / (4 pi) = 3.18309886e29.
        let area = val(&polygon(1e15).unwrap(), "area");
        assert!((area / 3.18309886e29 - 1.0).abs() < 1e-8, "{area}");
    }

    #[test]
    fn ordering_of_radii_and_parallel_sides_does_not_matter() {
        // Trapezoid area (10 + 6) / 2 · 4 = 32.
        for (base, top) in [(10.0, 6.0), (6.0, 10.0)] {
            let g = run("trapezoid", &[("base", base), ("top", top), ("height", 4.0)]);
            assert_eq!(val(&g.unwrap(), "area"), 32.0);
        }
    }

    #[test]
    fn rounded_measurements_of_real_shapes_are_accepted() {
        let tri = |base, height, a, b, c| {
            run("triangle", &[("base", base), ("height", height), ("side_a", a), ("side_b", b), ("side_c", c)])
        };
        // Right angles rounded so that a side is just shorter than the height.
        assert!(tri(10.0, 8.7, 10.0, 8.66, 13.23).is_ok());
        assert!(tri(7.07, 7.1, 7.07, 7.07, 10.0).is_ok());
        assert!(tri(1.0, 0.9, 1.0, 1.0, 1.0).is_ok());
        assert!(tri(3.0, 4.0, 3.0, 4.0, 6.0).is_err());
        assert!(tri(10.0, 5.0, 10.0, 10.0, 10.0).is_err());
        let trap = [("base", 54.0), ("top", 28.0), ("height", 11.0), ("side_a", 18.0), ("side_b", 17.0)];
        assert!(run("trapezoid", &trap).is_ok());

        // Every shape on a grid, measured to two figures, if that moves none by
        // more than 2%.
        let two = |x: f64| format!("{x:.1e}").parse::<f64>().unwrap();
        let mut tried = 0;
        for step in 0..9_000 {
            let base = 11.0 + (step % 30) as f64 * 2.9;
            let foot = base * ((step / 30 % 20) as f64 * 0.1 - 0.5);
            let h = 7.0 + (step / 600) as f64 * 5.3;
            let (left, right) = (h.hypot(foot), h.hypot(base - foot));
            if [base, base + 20.0, h, left, right].iter().any(|x| (two(*x) / x - 1.0).abs() > 0.02) {
                continue;
            }
            tried += 1;
            let shape = [("base", two(base)), ("height", two(h)), ("side_a", two(base)), ("side_b", two(left)), ("side_c", two(right))];
            if two(left) + two(right) > two(base) && (two(left) - two(right)).abs() < two(base) {
                assert!(run("triangle", &shape).is_ok(), "{shape:?}");
            }
            let shape = [("base", two(base + 20.0)), ("top", two(20.0)), ("height", two(h)), ("side_a", two(left)), ("side_b", two(right))];
            assert!(run("trapezoid", &shape).is_ok(), "{shape:?}");
        }
        assert!(tried > 1_000, "{tried}");
    }
}
