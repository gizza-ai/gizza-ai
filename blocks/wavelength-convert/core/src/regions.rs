//! Names for parts of the spectrum, all from table 1 of ISO 21348:2007. Its categories overlap,
//! so a wavelength can have two names.

pub const SOURCE: &str = "ISO 21348:2007";

/// Vacuum wavelengths in nm, lower limit included, upper limit not.
const REGIONS: [(f64, f64, &str); 20] = [
    (1e-5, 1e-3, "gamma rays"),
    (1e-3, 0.1, "hard X-rays"),
    (0.1, 10.0, "soft X-rays (XUV)"),
    (10.0, 121.0, "extreme ultraviolet (EUV)"),
    (121.0, 122.0, "ultraviolet (hydrogen Lyman-alpha)"),
    (122.0, 200.0, "far ultraviolet (FUV)"),
    (200.0, 280.0, "ultraviolet C (UVC)"),
    (280.0, 315.0, "ultraviolet B (UVB)"),
    (315.0, 400.0, "ultraviolet A (UVA)"),
    (380.0, 450.0, "visible light (purple)"),
    (450.0, 500.0, "visible light (blue)"),
    (500.0, 570.0, "visible light (green)"),
    (570.0, 591.0, "visible light (yellow)"),
    (591.0, 610.0, "visible light (orange)"),
    (610.0, 760.0, "visible light (red)"),
    (760.0, 1400.0, "near infrared (IR-A)"),
    (1400.0, 3000.0, "middle infrared (IR-B)"),
    (3000.0, 1e6, "far infrared (IR-C)"),
    // 1 to 15 mm in general, and the lettered bands W to P up to 1.33 m.
    (1e6, 1.33e9, "microwaves"),
    (1e5, 1e11, "radio waves"),
];

pub fn name(nm: f64) -> String {
    if nm < 1e-5 {
        return "gamma rays (below the 10 fm where the standard begins)".into();
    }
    if nm >= 1e11 {
        return "radio waves (above the 100 m where the standard ends)".into();
    }
    let names: Vec<&str> = REGIONS.iter().filter(|(from, to, _)| (*from..*to).contains(&nm)).map(|r| r.2).collect();
    names.join(" and ")
}
