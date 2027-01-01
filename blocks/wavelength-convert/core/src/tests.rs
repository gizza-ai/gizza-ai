use super::*;

fn light(value: &str) -> Result<Light, String> {
    in_medium(value, "", "")
}

fn in_medium(value: &str, refractive_index: &str, wavelength_in: &str) -> Result<Light, String> {
    match convert(&Input { value, wave: "light", refractive_index, wavelength_in, ..Input::default() }, &PARAMETERS)?.values {
        Values::Light(l) => Ok(l),
        Values::Sound(_) => Err("sound".into()),
    }
}

fn sound_input<'a>(value: &'a str, sound_speed: &'a str, air_temperature: &'a str) -> Input<'a> {
    Input { value, wave: "sound", sound_speed, air_temperature, ..Input::default() }
}

fn sound(value: &str, sound_speed: &str, air_temperature: &str) -> Result<Sound, String> {
    match convert(&sound_input(value, sound_speed, air_temperature), &PARAMETERS)?.values {
        Values::Sound(s) => Ok(s),
        Values::Light(_) => Err("light".into()),
    }
}

fn notes(value: &str) -> String {
    convert(&Input { value, wave: "light", ..Input::default() }, &PARAMETERS).unwrap().notes.join("\n")
}

#[track_caller]
fn close(got: f64, expected: f64, relative: f64) {
    assert!((got / expected - 1.0).abs() <= relative, "{got} is not {expected}");
}

/// The digits printed at https://physics.nist.gov/cuu/Constants/ (CODATA 2022, exact values cut off
/// after 10 digits).
#[test]
fn nist_conversion_factors() {
    let ev = light("1 eV").unwrap();
    close(ev.frequency_hz, 2.417989242e14, 1e-9); // evhz
    close(ev.wavenumber_per_cm * 100.0, 8.065543937e5, 1e-9); // evminv
    let hz = light("1 Hz").unwrap();
    close(hz.photon_energy_ev, 4.135667696e-15, 1e-9); // hzev
    close(hz.photon_energy_j, 6.62607015e-34, 1e-11); // hzj
    close(hz.photon_energy_kj_per_mol * 1e3, 3.990312712e-10, 1e-9); // nah
    let per_metre = light("1 m^-1").unwrap();
    close(per_metre.frequency_hz, 299792458.0, 1e-11); // minvhz
    close(per_metre.photon_energy_ev, 1.239841984e-6, 1e-9); // minvev
    close(per_metre.photon_energy_j, 1.986445857e-25, 1e-9); // minvj
}

/// The Rydberg constant in three units, CODATA 2022: ryd, rydchz, rydhcev at physics.nist.gov.
#[test]
fn rydberg() {
    for value in ["10973731.568157 m^-1", "109737.31568157 cm-1", "3.2898419602500e15 Hz", "13.605693122990 eV"] {
        let l = light(value).unwrap();
        close(l.wavenumber_per_cm, 109737.31568157, 1e-11);
        close(l.frequency_hz, 3.2898419602500e15, 1e-11);
        close(l.photon_energy_ev, 13.605693122990, 1e-11);
    }
}

/// https://en.wikipedia.org/wiki/Hydrogen_line: 1420.405751768 MHz, 21.106114054160 cm in vacuum,
/// 5.8743261841116 µeV, 9.411708152678e-25 J.
#[test]
fn hydrogen_line() {
    for value in ["1420.405751768 MHz", "21.106114054160 cm", "5.8743261841116 µeV", "9.411708152678e-25 J"] {
        let l = light(value).unwrap();
        close(l.frequency_hz, 1420.405751768e6, 2e-12);
        close(l.vacuum_wavelength_m, 0.21106114054160, 2e-12);
        close(l.photon_energy_ev, 5.8743261841116e-6, 2e-12);
        assert_eq!(l.region, "microwaves and radio waves");
    }
}

/// ISO 21348:2007, 6.9: the 10.7 cm solar radio flux is at 2 801.799 MHz.
/// BIPM, unstabilised HeNe laser: 473.6127 THz is 632.9908 nm in vacuum.
#[test]
fn published_pairs() {
    assert_eq!(format!("{:.3}", light("0.107 m").unwrap().frequency_hz / 1e6), "2801.799");
    close(light("473.6127 THz").unwrap().vacuum_wavelength_nm, 632.9908, 1e-7);
    assert_eq!(format!("{:.4}", light("632.9908 nm").unwrap().frequency_hz / 1e12), "473.6127");
}

/// A maker's note on the HeNe laser: 632.991058 nm in vacuum is 632.81644 nm in air with
/// n = 1.00027593. The frequency 473.6122 THz is from Wikipedia, "Helium-neon laser".
#[test]
fn medium_changes_the_wavelength_only() {
    let n = "1.00027593";
    let from_vacuum = in_medium("632.991058 nm", n, "vacuum").unwrap();
    let from_air = in_medium("632.81644 nm", n, "medium").unwrap();
    assert_eq!(format!("{:.5}", from_vacuum.in_medium.as_ref().unwrap().wavelength_nm), "632.81644");
    assert_eq!(format!("{:.5}", from_air.vacuum_wavelength_nm), "632.99105");
    for l in [&from_vacuum, &from_air] {
        close(l.frequency_hz, 473.6122e12, 1e-6);
    }
    let vacuum = light("632.991058 nm").unwrap();
    assert_eq!((vacuum.frequency_hz, vacuum.photon_energy_ev, &vacuum.region), (from_vacuum.frequency_hz, from_vacuum.photon_energy_ev, &from_vacuum.region));
    // A frequency or an energy needs no choice.
    assert_eq!(in_medium("2 eV", "1.5", "").unwrap().photon_energy_ev, 2.0);
    // An index of 1 is the vacuum.
    for measured in ["", "vacuum", "medium"] {
        assert_eq!(in_medium("632.991058 nm", "1", measured).unwrap(), vacuum);
    }
}

/// Dry air. The first list is the table at https://en.wikipedia.org/wiki/Speed_of_sound, the second
/// at https://www.engineeringtoolbox.com/air-speed-sound-d_603.html (m/s and ft/s). The formula and 343.2 are
/// those of ISO 9613-1, as documented by pyfar.
#[test]
fn speed_of_sound_in_air() {
    for (t, v) in [(35, 351.88), (30, 349.02), (25, 346.13), (20, 343.21), (15, 340.27), (10, 337.31), (5, 334.32)] {
        close(sound("440 Hz", "", &format!("{t} °C")).unwrap().speed_m_per_s, v, 1e-4);
    }
    for (t, v) in [("-40 °C", 306.2), ("0 °C", 331.4), ("50 °C", 360.3), ("100 °C", 386.9), ("-40 °F", 1004.0 * 0.3048), ("70 °F", 1128.0 * 0.3048), ("200 F", 1258.0 * 0.3048)] {
        close(sound("440 Hz", "", t).unwrap().speed_m_per_s, v, 1.2e-3);
    }
    let kelvin = sound("440 Hz", "", "293.15 K").unwrap();
    assert_eq!((kelvin.speed_m_per_s, kelvin.speed_from.as_str()), (343.2, "dry air at 20 °C"));
}

/// 1540 m/s is the speed that ultrasound machines assume (Wikipedia, "Medical ultrasound"); at 5 MHz
/// textbooks give 0.31 mm.
#[test]
fn sound_with_a_given_speed() {
    let s = sound("5 MHz", "1540 m/s", "").unwrap();
    assert_eq!((s.wavelength_m, s.speed_from.as_str()), (0.000308, "given"));
    for speed in ["1.54 km/s", "5544 km/h", "5052.493438 ft/s", "3444.88 mph"] {
        close(sound("5 MHz", speed, "").unwrap().speed_m_per_s, 1540.0, 1e-5);
    }
    assert_eq!(sound("0.78 m", "343.2 m/s", "").unwrap().frequency_hz, 440.0);
}

/// Table 1 of ISO 21348:2007: every lower limit, and a value just below it.
#[test]
fn regions_of_iso_21348() {
    for (at, name, below) in [
        ("0.00001 nm", "gamma rays", "gamma rays (below the 10 fm where the standard begins)"),
        ("1 pm", "hard X-rays", "gamma rays"),
        ("0.1 nm", "soft X-rays (XUV)", "hard X-rays"),
        ("10 nm", "extreme ultraviolet (EUV)", "soft X-rays (XUV)"),
        ("121 nm", "ultraviolet (hydrogen Lyman-alpha)", "extreme ultraviolet (EUV)"),
        ("122 nm", "far ultraviolet (FUV)", "ultraviolet (hydrogen Lyman-alpha)"),
        ("200 nm", "ultraviolet C (UVC)", "far ultraviolet (FUV)"),
        ("280 nm", "ultraviolet B (UVB)", "ultraviolet C (UVC)"),
        ("315 nm", "ultraviolet A (UVA)", "ultraviolet B (UVB)"),
        ("380 nm", "ultraviolet A (UVA) and visible light (purple)", "ultraviolet A (UVA)"),
        ("400 nm", "visible light (purple)", "ultraviolet A (UVA) and visible light (purple)"),
        ("450 nm", "visible light (blue)", "visible light (purple)"),
        ("500 nm", "visible light (green)", "visible light (blue)"),
        ("570 nm", "visible light (yellow)", "visible light (green)"),
        ("591 nm", "visible light (orange)", "visible light (yellow)"),
        ("610 nm", "visible light (red)", "visible light (orange)"),
        ("760 nm", "near infrared (IR-A)", "visible light (red)"),
        ("1400 nm", "middle infrared (IR-B)", "near infrared (IR-A)"),
        ("3 µm", "far infrared (IR-C)", "middle infrared (IR-B)"),
        ("0.1 mm", "far infrared (IR-C) and radio waves", "far infrared (IR-C)"),
        ("1 mm", "microwaves and radio waves", "far infrared (IR-C) and radio waves"),
        ("1.33 m", "radio waves", "microwaves and radio waves"),
        ("100 m", "radio waves (above the 100 m where the standard ends)", "radio waves"),
    ] {
        let l = light(at).unwrap();
        assert_eq!(l.region, name, "{at}");
        assert_eq!(light(&format!("{:e} m", l.vacuum_wavelength_m * 0.9999)).unwrap().region, below, "below {at}");
    }
}

#[test]
fn ways_to_write_a_value() {
    for (text, nm) in [
        ("500nm", 500.0), ("500 NANOMETERS", 500.0), ("0.5 um", 500.0), ("0.5 μm", 500.0), ("0.5 microns", 500.0), ("5000 Å", 500.0), ("5000 A\u{30a}", 500.0), ("5000 \u{212b}", 500.0),
        ("5000 angstroms", 500.0), ("5e-7 m", 500.0), ("5 × 10⁻⁷ m", 500.0), ("5x10^-7 m", 500.0), ("5*10**-7 m", 500.0), ("5·10^(−7) m", 500.0), ("+500 nm", 500.0), (".5 µm", 500.0),
        ("20000 cm-1", 500.0), ("20000 cm⁻¹", 500.0), ("20000 1/cm", 500.0), ("20000/cm", 500.0), ("20000 per cm", 500.0), ("20000 inverse centimeters", 500.0),
        ("10^4 nm", 1e4), ("10⁴ nm", 1e4), ("1 in", 2.54e7), ("1 foot", 3.048e8), ("1 kilometre", 1e12), ("1 mm", 1e6), ("1 pm", 1e-3),
    ] {
        close(light(text).unwrap_or_else(|e| panic!("{text}: {e}")).vacuum_wavelength_nm, nm, 1e-11);
    }
    for (text, hz) in [("1 ghz", 1e9), ("1 Khz", 1e3), ("1 kilohertz", 1e3), ("1 megahertz", 1e6), ("1 HZ", 1.0), ("1 s^-1", 1.0), ("10¹⁴ Hz", 1e14), ("6E14Hz", 6e14)] {
        assert_eq!(light(text).unwrap().frequency_hz, hz, "{text}");
    }
    // 1 eV is 96.485 kJ/mol (the Faraday constant, 96485.33 C/mol) and 23.06 kcal/mol.
    for text in ["96.48533212 kJ/mol", "96485.33212 J/mol", "96.48533212 kJ mol⁻¹", "96.48533212 kJ·mol^-1", "96.48533212 kilojoules per mole", "23.06054783 kcal/mol", "1 ev", "0.001 keV", "1 electron volt", "1.602176634e-19 J"] {
        close(light(text).unwrap_or_else(|e| panic!("{text}: {e}")).photon_energy_ev, 1.0, 1e-9);
    }
}

/// Listed in the notes for this tool.
#[test]
fn ambiguous_input_is_rejected() {
    for (value, message) in [
        ("500", "which unit does 500 have"),
        ("5 mhz", "could be mHz or MHz"),
        ("5 MHZ", "could be mHz or MHz"),
        ("2 mev", "could be meV or MeV"),
        ("5 MM", "could be mm or Mm"),
        ("5 PM", "could be pm or Pm"),
        ("5 phz", "could be pHz or PHz"),
        ("500 NM", "NM can be nautical miles"),
        ("500 Nm", "Nm is newton metres"),
        ("500 M", "m for metres or MHz for megahertz"),
        ("100 FM", "Write MHz for the frequency of a radio station"),
        ("200 kJ", "kJ/mol or kcal/mol for one mole"),
        ("5 mJ", "energy of a laser pulse"),
        ("5x1014 Hz", "power of ten in \"5x1014 Hz\" is not clear"),
        ("5e14 rad/s", "angular unit"),
        ("1,50,0 nm", "is not clear"),
        ("1'500 nm", "is not clear"),
        ("400-700 nm", "no ranges"),
        ("400 nm, 700 nm", "no ranges"),
        ("5 1/4 in", "no ranges"),
        ("1/500 nm", "no ranges"),
        ("5k", "one of the units here"),
        ("20 fs", "is a time"),
    ] {
        let error = light(value).unwrap_err();
        assert!(error.contains(message), "{value}: {error}");
    }
    assert!(in_medium("500 nm", "1.333", "").unwrap_err().contains("in vacuum or inside the medium with n = 1.333"));
    assert!(in_medium("500 nm", "0.66", "vacuum").unwrap_err().contains("velocity factor of a cable, enter 1/0.66 = 1.5152"));
    assert!(sound("440 Hz", "343", "").unwrap_err().contains("which unit does 343 have"));
    assert!(sound("440 Hz", "", "70").unwrap_err().contains("in °C, °F or K"));
    assert!(sound("440 Hz", "343 m/s", "20 °C").unwrap_err().contains("not both"));
    assert!(convert(&Input { value: "440 Hz", ..Input::default() }, &PARAMETERS).unwrap_err().contains("light or sound"));
}

#[test]
fn chosen_reading_is_noted() {
    for (value, note) in [
        ("1,500 nm", "1,500 was read as 1500"),
        ("1.550 nm", "not as 1550"),
        ("2,5 eV", "2,5 was read as 2.5"),
        ("0,532 µm", "0,532 was read as 0.532"),
        ("1.234,5 nm", "1.234,5 was read as 1234.5"),
        ("1,234.5 nm", "1,234.5 was read as 1234.5"),
        ("1.234.567 nm", "1.234.567 was read as 1234567"),
        ("15 000 nm", "15 000 was read as one number, 15000"),
        ("5000 A", "A was read as Å"),
        ("5 mHz", "millihertz"),
        ("5 Mm", "megametres"),
        ("5 meV", "millielectronvolts"),
        ("5x10-7 m", "10^-7"),
        ("1e7 m^-1", "1/λ, not as 2π/λ"),
        ("440 Hz", "electromagnetic wave"),
    ] {
        assert!(notes(value).contains(note), "{value}: {}", notes(value));
    }
    close(light("1,234.5 nm").unwrap().vacuum_wavelength_nm, 1234.5, 1e-11);
    close(light("1.234,5 nm").unwrap().vacuum_wavelength_nm, 1234.5, 1e-11);
    close(light("15 000.5 nm").unwrap().vacuum_wavelength_nm, 15000.5, 1e-11);
    for value in ["500 nm", "0.500 µm", "589.592 nm", "1.5500 µm", "20000 cm^-1", "100 MHz", "5 millihertz"] {
        assert_eq!(notes(value), "", "{value}");
    }
    let c = convert(&Input { value: "500 nm", wave: "light", refractive_index: "1,333", wavelength_in: "vacuum", ..Input::default() }, &PARAMETERS).unwrap();
    assert!(c.notes[0].contains("1,333 was read as 1.333"), "{:?}", c.notes);
    let c = convert(&Input { value: "500 nm", wave: "light", refractive_index: "0.95", wavelength_in: "vacuum", ..Input::default() }, &PARAMETERS).unwrap();
    assert!(c.notes[0].contains("enter 1.0526"), "{:?}", c.notes);
    let c = convert(&sound_input("440 Hz", "", ""), &PARAMETERS).unwrap();
    assert!(c.notes[0].contains("dry air at 20 °C was used"), "{:?}", c.notes);
    // Fields for the other type of wave.
    let all = Input { value: "500 Hz", wave: "sound", refractive_index: "1.5", sound_speed: "343 m/s", ..Input::default() };
    assert_eq!(convert(&all, &PARAMETERS).unwrap().notes, ["refractive_index was not used, because it is only for light."]);
    let c = convert(&Input { wave: "light", value: "500 nm", wavelength_in: "vacuum", air_temperature: "20 °C", ..all }, &PARAMETERS).unwrap();
    assert!(c.notes.len() == 2 && c.notes.iter().all(|n| n.contains("only for sound")), "{:?}", c.notes);
}

#[test]
fn errors() {
    for (value, message) in [
        ("", "Missing: value"), ("0 nm", "above 0"), ("-13.6 eV", "above 0"), ("−5 nm", "above 0"), ("0.000e5 Hz", "above 0"), ("nm", "does not start with a number"),
        ("5 parsec", "is not one of the units"), ("5 日本", "is not one of the units"), ("５ nm", "does not start with a number"), ("1e100 Hz", "from -99 to 99"), ("1e99999999999 Hz", "from -99 to 99"),
        ("1e40 Hz", "outside the limits"), ("1e-99 kJ/mol", "outside the limits"), ("1e99 TeV", "outside the limits"), ("1 J", "outside the limits"), ("5x nm", "power of ten"), ("5^14 Hz", "power of ten"), ("5e nm", "is not one of the units"),
        ("300 K", "is not one of the units"), (". nm", "does not start with a number"),
    ] {
        let error = light(value).unwrap_err();
        assert!(error.contains(message), "{value}: {error}");
    }
    assert!(light(&"é".repeat(MAX_CHARS)).unwrap_err().contains("does not start"));
    assert!(light(&"é".repeat(MAX_CHARS + 1)).unwrap_err().contains("At most 100"));
    assert!(light(&format!("5 {}", "é".repeat(90))).unwrap_err().contains('…'));
    for (value, message) in [("2 eV", "sound has no photons"), ("5 cm^-1", "only converted for light"), ("1e14 Hz", "outside the limits")] {
        assert!(sound(value, "", "").unwrap_err().contains(message), "{value}");
    }
    for (speed, message) in [("9.9 m/s", "from 10 to 50000 m/s"), ("51 km/s", "from 10 to 50000"), ("-5 m/s", "from 10"), ("343 m", "not one of these"), ("0.343 m/s", "from 10")] {
        assert!(sound("440 Hz", speed, "").unwrap_err().contains(message), "{speed}");
    }
    for (t, message) in [("101 °C", "from -60 to 100"), ("-61 °C", "from -60 to 100"), ("20 m", "not one of these"), ("warm", "does not start")] {
        assert!(sound("440 Hz", "", t).unwrap_err().contains(message), "{t}");
    }
    for t in ["-60 °C", "100 °C", "-76 °F", "213.15 K"] {
        assert!(sound("440 Hz", "", t).is_ok(), "{t}");
    }
    for v in ["10 m/s", "50 km/s"] {
        assert!(sound("440 Hz", v, "").is_ok(), "{v}");
    }
    for v in ["1e-6 Hz", "1e30 Hz", "1e12 EHz"] {
        assert!(light(v).is_ok(), "{v}");
    }
    for n in ["0.9", "100"] {
        assert!(in_medium("500 nm", n, "vacuum").is_ok(), "{n}");
    }
    assert!(in_medium("500 nm", "100.1", "vacuum").unwrap_err().contains("from 0.9 to 100"));
    assert!(in_medium("500 nm", "1.5 nm", "vacuum").unwrap_err().contains("Enter only the number"));
    assert!(in_medium("500 nm", "", "medium").unwrap_err().contains("Missing: refractive_index"));
}

/// 500 nm by hand: 1239.841984 eV nm / 500 nm = 2.479683968 eV (NIST), and with the molar Planck
/// constant 3.990312712e-10 J s/mol x 299792458 m/s / 5e-7 m = 239253.13 J/mol.
#[test]
fn report() {
    let c = convert(&Input { value: "500 nm", wave: "light", refractive_index: "1.333", wavelength_in: "vacuum", ..Input::default() }, &PARAMETERS).unwrap();
    assert_eq!(
        c.report(),
        "500 nm in vacuum is 375.0938 nm in the medium, 599.5849 THz, 2.479684 eV per photon: visible light (green).\n\n\
         Wavelength in vacuum  500 nm = 5e-7 m\n\
         Wavelength in medium  375.0938 nm = 3.750938e-7 m\n\
         Frequency             599.5849 THz = 5.995849e14 Hz\n\
         Photon energy         2.479684 eV = 3.972892e-19 J\n\
         Energy per mole       239.2531 kJ/mol = 57.18287 kcal/mol\n\
         Wavenumber (1/λ)      20000 cm^-1 = 2000000 m^-1\n\
         Speed in medium       2.249006e8 m/s (n = 1.333)\n\
         Region                visible light (green)\n\n\
         Region names: ISO 21348:2007, by wavelength in vacuum.\n\
         Frequency, photon energy and region do not change in the medium. The wavenumber is that in vacuum."
    );
    let c = convert(&sound_input("440 Hz", "", "20 °C"), &PARAMETERS).unwrap();
    assert_eq!(c.report(), "440 Hz, sound at 343.2 m/s: the wavelength is 78 cm.\n\nWavelength            78 cm = 0.78 m\nFrequency             440 Hz\nSpeed of sound        343.2 m/s (dry air at 20 °C)");
}

#[test]
fn no_floating_point_noise() {
    for value in ["1420.405751768 MHz", "0.1 nm", "632.991058123456 nm", "8065.54393734921 cm^-1", "1e-9 m", "299792458 Hz"] {
        let c = convert(&Input { value, wave: "light", ..Input::default() }, &PARAMETERS).unwrap();
        assert!(c.input == value || c.input == format!("{value} in vacuum") || (value.starts_with("299") && c.input == "2.99792458e8 Hz"), "{}", c.input);
    }
    for (value, vacuum) in [("0.3 µm", 3e-7), ("1.1 mm", 1.1e-3), ("0.7 cm", 7e-3)] {
        assert_eq!(light(value).unwrap().vacuum_wavelength_m, vacuum);
    }
    assert_eq!(format::number(0.1 + 0.2, 7), "0.3");
    assert_eq!(format::number(9999999.96, 7), "1e7");
    assert_eq!(format::number(0.00012345678, 7), "0.0001234568");
    assert_eq!(format::frequency(999999999.99, 7), "1 GHz = 1e9 Hz");
    assert_eq!(format::length(1e-15 * 0.5, 7), "0.5 fm = 5e-16 m");
}
