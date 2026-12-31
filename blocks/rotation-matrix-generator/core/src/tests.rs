use super::*;

fn input<'a>(angle: &'a str) -> Input<'a> {
    Input { angle, ..Input::default() }
}
fn get(i: Input) -> Rotation {
    calculate(&i).unwrap_or_else(|e| panic!("{:?}: {e}", i.angle))
}
fn err(i: Input) -> String {
    match calculate(&i) {
        Ok(r) => panic!("{:?} {:?} {:?} was read as: {}", i.angle, i.axis, i.point, r.read_as),
        Err(e) => e,
    }
}
fn has_note(r: &Rotation, text: &str) {
    assert!(r.notes.iter().any(|n| n.contains(text)), "{text:?} not in {:?}", r.notes);
}
fn close(got: &[f64], want: &[f64], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < 2e-12, "{what}: {got:?} is not {want:?}");
    }
}
fn exact(r: &Rotation) -> Vec<Vec<&str>> {
    r.matrix_exact.as_ref().unwrap().iter().map(|r| r.iter().map(String::as_str).collect()).collect()
}

/// SciPy 1.18.1: Rotation.from_euler(sequence, angles, degrees=True), upper case for intrinsic and
/// lower case for extrinsic; as_matrix() by rows and as_quat(canonical=True), both to 12 decimals.
#[test]
fn scipy_euler() {
    #[rustfmt::skip]
    let cases: &[(&str, &str, &str, [f64; 9], [f64; 4])] = &[
        ("10, 20, 30", "ZYX", "intrinsic", [0.925416578398, 0.018028311236, 0.37852230637, 0.163175911167, 0.882564119259, -0.44096961053, -0.342020143326, 0.469846310393, 0.813797681349], [0.239298337745, 0.189307857412, 0.038134576475, 0.951548524644]),
        ("10, 20, 30", "ZYX", "extrinsic", [0.925416578398, -0.163175911167, 0.342020143326, 0.318795777597, 0.823172944646, -0.469846310393, -0.204874128703, 0.543838142482, 0.813797681349], [0.268535822752, 0.144878125417, 0.127679440696, 0.943714364147]),
        ("10, 20, 30", "XYZ", "intrinsic", [0.813797681349, -0.469846310393, 0.342020143326, 0.543838142482, 0.823172944646, -0.163175911167, -0.204874128703, 0.318795777597, 0.925416578398], [0.127679440696, 0.144878125417, 0.268535822752, 0.943714364147]),
        ("10, 20, 30", "XYZ", "extrinsic", [0.813797681349, -0.44096961053, 0.37852230637, 0.469846310393, 0.882564119259, 0.018028311236, -0.342020143326, 0.163175911167, 0.925416578398], [0.038134576475, 0.189307857412, 0.239298337745, 0.951548524644]),
        ("10, 20, 30", "XZY", "intrinsic", [0.813797681349, -0.342020143326, 0.469846310393, 0.37852230637, 0.925416578398, 0.018028311236, -0.44096961053, 0.163175911167, 0.882564119259], [0.038134576475, 0.239298337745, 0.189307857412, 0.951548524644]),
        ("10, 20, 30", "XZY", "extrinsic", [0.813797681349, -0.204874128703, 0.543838142482, 0.342020143326, 0.925416578398, -0.163175911167, -0.469846310393, 0.318795777597, 0.823172944646], [0.127679440696, 0.268535822752, 0.144878125417, 0.943714364147]),
        ("10, 20, 30", "YXZ", "intrinsic", [0.882564119259, -0.44096961053, 0.163175911167, 0.469846310393, 0.813797681349, -0.342020143326, 0.018028311236, 0.37852230637, 0.925416578398], [0.189307857412, 0.038134576475, 0.239298337745, 0.951548524644]),
        ("10, 20, 30", "YXZ", "extrinsic", [0.823172944646, -0.469846310393, 0.318795777597, 0.543838142482, 0.813797681349, -0.204874128703, -0.163175911167, 0.342020143326, 0.925416578398], [0.144878125417, 0.127679440696, 0.268535822752, 0.943714364147]),
        ("10, 20, 30", "YZX", "intrinsic", [0.925416578398, -0.204874128703, 0.318795777597, 0.342020143326, 0.813797681349, -0.469846310393, -0.163175911167, 0.543838142482, 0.823172944646], [0.268535822752, 0.127679440696, 0.144878125417, 0.943714364147]),
        ("10, 20, 30", "YZX", "extrinsic", [0.925416578398, -0.342020143326, 0.163175911167, 0.37852230637, 0.813797681349, -0.44096961053, 0.018028311236, 0.469846310393, 0.882564119259], [0.239298337745, 0.038134576475, 0.189307857412, 0.951548524644]),
        ("10, 20, 30", "ZXY", "intrinsic", [0.823172944646, -0.163175911167, 0.543838142482, 0.318795777597, 0.925416578398, -0.204874128703, -0.469846310393, 0.342020143326, 0.813797681349], [0.144878125417, 0.268535822752, 0.127679440696, 0.943714364147]),
        ("10, 20, 30", "ZXY", "extrinsic", [0.882564119259, 0.018028311236, 0.469846310393, 0.163175911167, 0.925416578398, -0.342020143326, -0.44096961053, 0.37852230637, 0.813797681349], [0.189307857412, 0.239298337745, 0.038134576475, 0.951548524644]),
        ("10, 20, 30", "ZXZ", "intrinsic", [0.771280576369, -0.633718360862, 0.059391174614, 0.61309202238, 0.714610177143, -0.336824088833, 0.171010071663, 0.296198132726, 0.939692620786], [0.171010071663, -0.030153689607, 0.336824088833, 0.925416578398]),
        ("10, 20, 30", "ZXZ", "extrinsic", [0.771280576369, -0.61309202238, 0.171010071663, 0.633718360862, 0.714610177143, -0.296198132726, 0.059391174614, 0.336824088833, 0.939692620786], [0.171010071663, 0.030153689607, 0.336824088833, 0.925416578398]),
        ("10, 20, 30", "ZYZ", "intrinsic", [0.714610177143, -0.61309202238, 0.336824088833, 0.633718360862, 0.771280576369, 0.059391174614, -0.296198132726, 0.171010071663, 0.939692620786], [0.030153689607, 0.171010071663, 0.336824088833, 0.925416578398]),
        ("10, 20, 30", "ZYZ", "extrinsic", [0.714610177143, -0.633718360862, 0.296198132726, 0.61309202238, 0.771280576369, 0.171010071663, -0.336824088833, 0.059391174614, 0.939692620786], [-0.030153689607, 0.171010071663, 0.336824088833, 0.925416578398]),
        ("10, 20, 30", "XYX", "intrinsic", [0.939692620786, 0.171010071663, 0.296198132726, 0.059391174614, 0.771280576369, -0.633718360862, -0.336824088833, 0.61309202238, 0.714610177143], [0.336824088833, 0.171010071663, -0.030153689607, 0.925416578398]),
        ("10, 20, 30", "XYX", "extrinsic", [0.939692620786, 0.059391174614, 0.336824088833, 0.171010071663, 0.771280576369, -0.61309202238, -0.296198132726, 0.633718360862, 0.714610177143], [0.336824088833, 0.171010071663, 0.030153689607, 0.925416578398]),
        ("10, 20, 30", "XZX", "intrinsic", [0.939692620786, -0.296198132726, 0.171010071663, 0.336824088833, 0.714610177143, -0.61309202238, 0.059391174614, 0.633718360862, 0.771280576369], [0.336824088833, 0.030153689607, 0.171010071663, 0.925416578398]),
        ("10, 20, 30", "XZX", "extrinsic", [0.939692620786, -0.336824088833, 0.059391174614, 0.296198132726, 0.714610177143, -0.633718360862, 0.171010071663, 0.61309202238, 0.771280576369], [0.336824088833, -0.030153689607, 0.171010071663, 0.925416578398]),
        ("10, 20, 30", "YXY", "intrinsic", [0.771280576369, 0.059391174614, 0.633718360862, 0.171010071663, 0.939692620786, -0.296198132726, -0.61309202238, 0.336824088833, 0.714610177143], [0.171010071663, 0.336824088833, 0.030153689607, 0.925416578398]),
        ("10, 20, 30", "YXY", "extrinsic", [0.771280576369, 0.171010071663, 0.61309202238, 0.059391174614, 0.939692620786, -0.336824088833, -0.633718360862, 0.296198132726, 0.714610177143], [0.171010071663, 0.336824088833, -0.030153689607, 0.925416578398]),
        ("10, 20, 30", "YZY", "intrinsic", [0.714610177143, -0.336824088833, 0.61309202238, 0.296198132726, 0.939692620786, 0.171010071663, -0.633718360862, 0.059391174614, 0.771280576369], [-0.030153689607, 0.336824088833, 0.171010071663, 0.925416578398]),
        ("10, 20, 30", "YZY", "extrinsic", [0.714610177143, -0.296198132726, 0.633718360862, 0.336824088833, 0.939692620786, 0.059391174614, -0.61309202238, 0.171010071663, 0.771280576369], [0.030153689607, 0.336824088833, 0.171010071663, 0.925416578398]),
        ("-100, 200.5, 47.25", "ZYX", "intrinsic", [0.162651418734, 0.713144498871, -0.681886676592, 0.922442034003, 0.135385733895, 0.361623280449, 0.350207381259, -0.687819472528, -0.635813780382], [-0.64480219161, -0.634142747247, 0.128597304588, 0.406885540493]),
        ("-100, 200.5, 47.25", "ZYX", "extrinsic", [0.162651418734, -0.922442034003, -0.350207381259, -0.623831975032, -0.371130758817, 0.687819472528, -0.764446324415, 0.106595749282, -0.635813780382], [-0.736477419534, 0.524888465017, 0.378373347271, 0.1972985552]),
        ("-100, 200.5, 47.25", "ZXZ", "intrinsic", [-0.795242461679, -0.498640574809, 0.344886944226, -0.549049638983, 0.833574404802, -0.060812873561, -0.257165163029, -0.23772103149, -0.936672189248], [-0.277423558286, 0.944125131501, -0.07905040738, 0.159420633761]),
        ("-100, 200.5, 47.25", "ZXZ", "extrinsic", [-0.795242461679, 0.549049638983, -0.257165163029, 0.498640574809, 0.833574404802, 0.23772103149, 0.344886944226, 0.060812873561, -0.936672189248], [-0.277423558286, -0.944125131501, -0.07905040738, 0.159420633761]),
        ("-100, 200.5, 47.25", "XYX", "intrinsic", [-0.936672189248, -0.257165163029, -0.23772103149, 0.344886944226, -0.795242461679, -0.498640574809, -0.060812873561, -0.549049638983, 0.833574404802], [-0.07905040738, -0.277423558286, 0.944125131501, 0.159420633761]),
        ("-100, 200.5, 47.25", "XYX", "extrinsic", [-0.936672189248, 0.344886944226, 0.060812873561, -0.257165163029, -0.795242461679, 0.549049638983, 0.23772103149, 0.498640574809, 0.833574404802], [-0.07905040738, -0.277423558286, -0.944125131501, 0.159420633761]),
    ];
    for (angle, sequence, frame, matrix, quaternion) in cases {
        let r = get(Input { sequence, frame, decimals: Some(12.0), ..input(angle) });
        let what = format!("{frame} {sequence} {angle}");
        close(&r.matrix.concat(), matrix, &what);
        close(&r.quaternion, quaternion, &what);
        for i in 0..3 {
            for j in 0..3 {
                assert_eq!(r.inverse[i][j], r.matrix[j][i]);
            }
        }
    }
}

/// SciPy 1.18.1: Rotation.from_rotvec(angle * unit axis): as_matrix(), as_quat(canonical=True) and
/// apply([1, -2, 3.5]).
#[test]
fn scipy_axis_angle() {
    #[rustfmt::skip]
    let cases: &[(&str, &str, [f64; 9], [f64; 4], [f64; 3])] = &[
        ("1, 1, 1", "120", [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0], [0.5, 0.5, 0.5, 0.5], [3.5, 1.0, -2.0]),
        ("1, 2, 3", "50", [0.668302780423, -0.563171626211, 0.486013490666, 0.665232309158, 0.744848292633, -0.051642964808, -0.332922466246, 0.357825013648, 0.872424146317], [0.112949481488, 0.225898962975, 0.338848444463, 0.906307787037], [3.495693250177, -1.005214652937, 2.004912018566]),
        ("-0.3, 0.1, 2.5", "-200", [-0.91220091435, -0.348480286515, -0.215524898261, 0.330152482224, -0.936637986737, 0.117083817336, -0.242670209011, 0.035647885088, 0.969453659515], [-0.117242710725, 0.039080903575, 0.977022589376, 0.173648177667], [-0.969577485235, 2.613221816376, 3.079121829117]),
        ("0, -4, 0", "33.3", [0.835807361368, 0.0, -0.549022817998, 0.0, 1.0, 0.0, 0.549022817998, 0.0, 0.835807361368], [0.0, -0.286524552728, 0.0, 0.958072899462], [-1.085772501625, -2.0, 3.474348582787]),
        ("0.001, 0.002, -0.005", "719", [0.999852771985, -0.015921640825, -0.006398101933, 0.015941948137, 0.999868002469, 0.003135590615, 0.006347333652, -0.003237127177, 0.999974615859], [-0.001593240114, -0.003186480228, 0.007966200569, 0.999961923064], [1.009302696868, -1.972819489648, 3.512732743514]),
    ];
    for (axis, angle, matrix, quaternion, point) in cases {
        let r = get(Input { axis, point: "1, -2, 3.5", decimals: Some(12.0), ..input(angle) });
        close(&r.matrix.concat(), matrix, axis);
        close(&r.quaternion, quaternion, axis);
        close(r.rotated_point.as_ref().unwrap(), point, axis);
    }
}

/// Wikipedia, "Rotation matrix": the 90° clockwise matrix, the -30° turn about x with √3/2 and 1/2,
/// Rz(90°) applied to (1, 0, 0), and "for passive rotations, the inverse of the example matrix".
#[test]
fn wikipedia_examples() {
    assert_eq!(get(input("-90")).matrix, [[0.0, 1.0], [-1.0, 0.0]]);
    let r = get(Input { axis: "x", ..input("-30") });
    assert_eq!(exact(&r), [["1", "0", "0"], ["0", "√3/2", "1/2"], ["0", "-1/2", "√3/2"]]);
    let r = get(Input { axis: "z", point: "(1, 0, 0)", ..input("90") });
    assert_eq!(r.rotated_point.unwrap(), [0.0, 1.0, 0.0]);
    let r = get(Input { axis: "x", convention: "passive", ..input("30") });
    assert_eq!(exact(&r), [["1", "0", "0"], ["0", "√3/2", "1/2"], ["0", "-1/2", "√3/2"]]);
}

/// MathWorks, eul2rotm: eul = [0 pi/2 0] with the default ZYX, and eul = [0 pi/2 pi/2] with 'ZYZ'.
#[test]
fn matlab_examples() {
    let r = get(Input { sequence: "ZYX", unit: "radians", ..input("[0 pi/2 0]") });
    assert_eq!(r.matrix, [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]]);
    let r = get(Input { sequence: "ZYZ", unit: "radians", ..input("[0 pi/2 pi/2]") });
    assert_eq!(r.matrix, [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
}

/// Exact sine and cosine of 15, 30, 45, 60 and 75 degrees: NIST DLMF, table 4.17.1.
#[test]
fn exact_values() {
    for (angle, cos, sin) in [
        ("15", "(√2 + √6)/4", "(√6 - √2)/4"),
        ("30", "√3/2", "1/2"),
        ("45", "√2/2", "√2/2"),
        ("60", "1/2", "√3/2"),
        ("75", "(√6 - √2)/4", "(√2 + √6)/4"),
        ("90", "0", "1"),
        ("180", "-1", "0"),
        ("270", "0", "-1"),
        ("pi/3", "1/2", "√3/2"),
        ("-315", "√2/2", "√2/2"),
    ] {
        let r = get(input(angle));
        assert_eq!((exact(&r)[0][0], exact(&r)[1][0]), (cos, sin), "{angle}");
    }
    // The published 120° turn about (1, 1, 1) moves x to y, y to z and z to x.
    let r = get(Input { axis: "(1, 1, 1)", ..input("120") });
    assert_eq!(exact(&r), [["0", "0", "1"], ["1", "0", "0"], ["0", "1", "0"]]);
    assert!(get(input("20")).matrix_exact.is_none());
    assert!(get(Input { axis: "0.267, 0.535, 0.802", ..input("30") }).matrix_exact.is_none());
}

/// The exact and the decimal path are independent.
#[test]
fn exact_equals_decimal() {
    let mut checked = 0;
    for sequence_text in SEQUENCES {
        let axes = sequence(sequence_text, true).unwrap();
        for (a, b, c) in [(1, 2, 3), (5, -4, 7), (11, 13, 22), (3, 3, 3), (6, 1, -6), (23, 9, 10)] {
            let part = |i: usize, k: i128| {
                let u = [0, 1, 2].map(|j| Surd::rational(Q::from_integer(i128::from(axes[i] == j))));
                rodrigues_exact(&u, k)
            };
            let e = multiply(&multiply(&part(0, a), &part(1, b), Surd::add, Surd::mul), &part(2, c), Surd::add, Surd::mul);
            let angle = format!("{}, {}, {}", a * 15, b * 15, c * 15);
            let r = get(Input { sequence: sequence_text, decimals: Some(12.0), ..input(&angle) });
            close(&r.matrix.concat(), &e.iter().flatten().map(Surd::value).collect::<Vec<_>>(), &angle);
            checked += 1;
        }
    }
    assert_eq!(checked, 72);
    for axis_text in ["1, 2, 3", "sqrt(2), 0, -1/3", "0.6; 0; 0.8", "-7, 0.5, 11"] {
        let u = axis(axis_text, &mut vec![]).unwrap();
        for k in 0..24 {
            let e = rodrigues_exact(u.exact.as_ref().unwrap(), k);
            let r = get(Input { axis: axis_text, decimals: Some(12.0), ..input(&(k * 15).to_string()) });
            close(&r.matrix.concat(), &e.iter().flatten().map(Surd::value).collect::<Vec<_>>(), axis_text);
        }
    }
}

#[test]
fn no_noise_and_no_negative_zero() {
    for angle in ["90", "-90", "180", "270", "450", "-360", "0", "-0", "pi/2", "3pi/2", "1000000", "1.5707963267948966 rad"] {
        for (axis, convention) in [("", "active"), ("", "passive"), ("x", "active"), ("-y", "passive"), ("z", "active")] {
            let r = get(Input { axis, convention, ..input(angle) });
            let text = report(&r);
            assert!(!text.contains("e-") && !text.contains("-0\n") && !text.contains("-0 ") && !text.contains("-0,") && !text.contains("(-0"), "{text}");
            for x in r.matrix.iter().chain(&r.inverse).flatten().chain(&r.quaternion) {
                assert!(*x != 0.0 || x.is_sign_positive(), "{angle} {axis}");
            }
        }
    }
    assert_eq!(get(Input { point: "1000000, 0", ..input("45") }).rotated_point.unwrap(), [707106.78118655, 707106.78118655]);
    assert_eq!(get(Input { point: "0.1, 0.2", ..input("90") }).rotated_point.unwrap(), [-0.2, 0.1]);
    assert_eq!(get(Input { point: "123456789012.25, 0", ..input("180") }).rotated_point.unwrap(), [-123456789012.25, 0.0]);
    assert_eq!(get(Input { point: "1e-20, 0", ..input("60") }).rotated_point.unwrap(), [5e-21, 8.660254038e-21]);
}

#[test]
fn conventions() {
    let active = get(Input { sequence: "ZYX", ..input("10, 20, 30") });
    let passive = get(Input { sequence: "ZYX", convention: "passive", ..input("10, 20, 30") });
    assert_eq!(active.inverse, passive.matrix);
    assert_eq!(active.matrix, passive.inverse);
    assert_eq!(active.quaternion.map(|x| (x * 1e6) as i64)[3], passive.quaternion.map(|x| (x * 1e6) as i64)[3]);
    assert_eq!(active.quaternion[0], -passive.quaternion[0]);
    // The other frame, as same_as says it.
    let other = get(Input { sequence: "XYZ", frame: "extrinsic", ..input("30, 20, 10") });
    assert_eq!(active.matrix, other.matrix);
    assert_eq!(active.same_as.as_deref(), Some("extrinsic XYZ with the angles 30°, 20°, 10°"));
    assert_eq!(active.read_as, "intrinsic Euler angles ZYX: 10° about z, then 20° about the new y, then 30° about the new x");
    assert_eq!(active.formula, "R = Rz(10°) · Ry(20°) · Rx(30°)");
    assert_eq!(other.formula, "R = Rz(10°) · Ry(20°) · Rx(30°)");
    // Turns that cancel have no axis.
    let r = get(Input { sequence: "ZXZ", ..input("33, 0, -33") });
    assert_eq!((r.axis, r.angle_degrees, r.quaternion), (None, 0.0, [0.0, 0.0, 0.0, 1.0]));
    let r = get(Input { axis: "z", ..input("270") });
    assert_eq!((r.axis, r.angle_degrees), (Some([0.0, 0.0, -1.0]), 90.0));
    let r = get(Input { axis: "z", decimals: Some(2.0), ..input("180.5") });
    assert_eq!((r.axis, r.angle_degrees), (Some([0.0, 0.0, -1.0]), 179.5));
}

#[test]
fn spellings_of_angles() {
    for (text, matrix) in [
        ("90°", [[0.0, -1.0], [1.0, 0.0]]),
        ("90 deg", [[0.0, -1.0], [1.0, 0.0]]),
        ("+90 Degrees", [[0.0, -1.0], [1.0, 0.0]]),
        ("−270", [[0.0, -1.0], [1.0, 0.0]]),
        ("π/2", [[0.0, -1.0], [1.0, 0.0]]),
        ("0.5 pi rad", [[0.0, -1.0], [1.0, 0.0]]),
        ("PI/2 radians", [[0.0, -1.0], [1.0, 0.0]]),
        ("5*pi/2", [[0.0, -1.0], [1.0, 0.0]]),
        ("180/2", [[0.0, -1.0], [1.0, 0.0]]),
        ("9e1", [[0.0, -1.0], [1.0, 0.0]]),
        ("(90)", [[0.0, -1.0], [1.0, 0.0]]),
        ("2 pi", [[1.0, 0.0], [0.0, 1.0]]),
    ] {
        assert_eq!(get(input(text)).matrix, matrix, "{text}");
    }
    let want = get(Input { sequence: "XYZ", ..input("10, 20, 30") }).matrix;
    for text in ["10 20 30", "[10; 20; 30]", "10° 20° 30°", "10 deg, 20 deg, 30 deg", "10 deg 20 deg 30 deg", "10\n20\t30", "10,20,30", "pi/18, pi/9, pi/6"] {
        for name in ["XYZ", "X-Y-Z"] {
            assert_eq!(get(Input { sequence: name, ..input(text) }).matrix, want, "{text}");
        }
    }
    let want = get(Input { axis: "1, 1, 0", ..input("45") }).matrix;
    for axis in ["(1, 1, 0)", "[1 1 0]", "0.5; 0.5; 0", "√2/2, sqrt(2)/2, 0", "1/sqrt(2), 1/sqrt(2), 0"] {
        assert_eq!(get(Input { axis, ..input("45") }).matrix, want, "{axis}");
    }
    let want = get(Input { axis: "0, 0, -2", ..input("45") }).matrix;
    for axis in ["-z", "- Z", "-z-axis", "-Z axis", "−z", "(-z)"] {
        assert_eq!(get(Input { axis, ..input("45") }).matrix, want, "{axis}");
    }
    has_note(&get(Input { axis: "3, 0, 4", ..input("45") }), "The axis has the length 5, not 1, so it was scaled to the unit vector (0.6, 0, 0.8).");
    assert!(get(Input { axis: "0.6, 0, 0.8", ..input("45") }).notes.is_empty());
}

/// Input that a person could mean in two ways; see the notes file. Each is refused or has a note.
#[test]
fn ambiguous_input() {
    // 1. Thousands separator or decimal comma.
    assert!(err(input("1,500")).contains("could be 1500 or the decimal 1.500"));
    has_note(&get(input("1,5")), "\"1,5\" was read as the decimal 1.5.");
    has_note(&get(input("1.500")), "\"1.500\" was read as 1.5, not as 1500");
    assert!(get(input("1.50")).notes.is_empty() && get(input("0.500")).notes.is_empty());
    assert!(err(input("1,234.5")).contains("without thousands separators"));
    assert!(err(Input { sequence: "ZYX", ..input("1,000,000") }).contains("extra zeros"));
    // 2. Decimal commas in a list.
    assert!(err(Input { axis: "0,5, 0,5, 0", ..input("90") }).contains("separate them with semicolons"));
    has_note(&get(Input { axis: "0,5; 0,5; 0", ..input("90") }), "\"0,5\" was read as the decimal 0.5.");
    has_note(&get(Input { sequence: "ZYX", ..input("1,5, 2") }), "read as three angles: 1 and 5 and 2.");
    has_note(&get(Input { point: "1,500", ..input("90") }), "read as the point (1, 500)");
    has_note(&get(Input { point: "1 1/2", ..input("90") }), "read as the point (1, 1/2)");
    // 3. Radians or degrees.
    has_note(&get(input("1.5708")), "1.5708 was read as degrees. If you mean π/2 radians");
    has_note(&get(input("-3.14")), "If you mean -π radians, set the unit to radians or type -pi.");
    has_note(&get(Input { unit: "radians", ..input("90") }), "90 was read as radians, which is about 5156.620156°.");
    has_note(&get(Input { unit: "radians", ..input("0.785") }), "0.785 is close to π/4 but not equal to it");
    has_note(&get(input("pi/4")), "read as radians, although the unit is degrees");
    assert!(get(Input { unit: "radians", ..input("pi/4") }).notes.is_empty());
    // 4. One unit for three angles, or for the last one.
    let r = get(Input { sequence: "ZYX", ..input("0.1, 0.2, 0.3 rad") });
    has_note(&r, "used for all angles, so they are in radians");
    assert_eq!(r.matrix, get(Input { sequence: "ZYX", unit: "radians", ..input("0.1, 0.2, 0.3") }).matrix);
    assert!(err(Input { sequence: "ZYX", ..input("pi/2, 45, 0") }).contains("mix units"));
    assert!(err(Input { sequence: "ZYX", ..input("1 rad, 45, 0") }).contains("mix units"));
    assert!(get(Input { sequence: "ZYX", ..input("90 deg, pi/2, 0") }).notes.len() == 1);
    // 5. The order of Euler angles, and SciPy's lower case.
    assert!(err(input("10, 20, 30")).contains("Set \"sequence\""));
    assert!(err(Input { sequence: "xyz", ..input("10, 20, 30") }).contains("lower case means extrinsic"));
    assert_eq!(get(Input { sequence: "xyz", frame: "extrinsic", ..input("10, 20, 30") }).matrix, get(Input { sequence: "XYZ", frame: "extrinsic", ..input("10, 20, 30") }).matrix);
    assert!(err(input("yaw=10, pitch=20, roll=30")).contains("set the sequence to ZYX"));
    // 6. An axis and three angles; two angles.
    assert!(err(Input { axis: "z", ..input("10, 20, 30") }).contains("but \"axis\" is given too"));
    assert!(err(input("30, 45")).contains("has 2 values"));
    // 7. Fractions.
    assert!(err(input("1/2pi")).contains("could mean two things"));
    assert!(err(input("1/2*pi")).contains("could mean two things"));
    assert!(err(input("1 1/2")).contains("as 3/2"));
    // 8. Two axes, or an axis between them.
    assert!(err(Input { axis: "xy", ..input("90") }).contains("is not an axis"));
    // 9. Directions in words and minutes.
    assert!(err(input("90 cw")).contains("such as -90"));
    assert!(err(input("30° 15'")).contains("30.25"));
}

#[test]
fn errors() {
    assert!(err(input("")).contains("Enter \"angle\""));
    assert!(err(Input { axis: "0 0 0", ..input("90") }).contains("no direction"));
    assert!(err(Input { axis: "1, 0", ..input("90") }).contains("needs 3 numbers"));
    assert!(err(Input { axis: "z", point: "1, 0", ..input("90") }).contains("add 0 as the z value"));
    assert!(err(Input { point: "1, 0, 0", ..input("90") }).contains("also enter an axis"));
    assert!(err(Input { point: "1e13, 0", ..input("90") }).contains("at most 1000000000000"));
    assert!(err(Input { sequence: "XXY", ..input("1, 2, 3") }).contains("Neighbouring letters must differ"));
    assert!(err(input("1000001")).contains("too large"));
    assert!(err(input("1000.1 rad")).contains("too large"));
    assert!(err(input("1e30 pi")).contains("too large"));
    assert!(err(input("1/0")).contains("division by zero"));
    assert!(err(input("pi*pi")).contains("only be a factor"));
    assert!(err(input("0.25 turn")).contains("1 turn = 360"));
    for bad in ["é", "90é", "٣", "x", "1..2", "1e", "--5", "sqrt(2", "sqrt()", "1e99999999999", "nan", "inf", "½", "/", "*", ",", ";", ",,", "()", "🇳🇿", "1/", "rad", "°", "π°°", "a\u{300}", "İ deg"] {
        err(input(bad));
        if bad != "x" {
            err(Input { axis: bad, ..input("90") });
        }
        err(Input { point: bad, ..input("90") });
        err(Input { sequence: bad, ..input("1, 2, 3") });
    }
    assert!(err(input(&"9".repeat(61))).contains("at most 60 characters"));
    assert!(err(input(&"9".repeat(501))).contains("at most 500 characters"));
    for decimals in [1.0, 13.0, 2.5, f64::NAN, -1.0] {
        assert!(err(Input { decimals: Some(decimals), ..input("90") }).contains("whole number from 2 to 12"));
    }
    assert!(err(Input { unit: "grad", ..input("90") }).contains("degrees or radians"));
    has_note(&get(input("0.000000001")), "shown as 0 with 10 decimals");
}

/// The numbers are cos 45° and SciPy's from_rotvec([0, 0, pi/4]).as_quat().
#[test]
fn page_report() {
    let r = get(Input { axis: "z", point: "(1, 0, 0)", ..input("45") });
    assert_eq!(
        report(&r),
        "Rotation matrix R (3 × 3)
  0.7071067812  -0.7071067812  0
  0.7071067812   0.7071067812  0
  0              0             1

Exact
  √2/2  -√2/2  0
  √2/2   √2/2  0
     0      0  1

Read as: 3D rotation by 45° about the z-axis (counterclockwise, seen
  with the axis pointing at you)
Convention: active (the point turns and the axes stay); right-handed
  axes, column vectors, p' = R · p, positive angles are counterclockwise
Formula: R = cos θ · I + (1 - cos θ) · u uᵀ + sin θ · [u]ₓ, where u is
  the unit axis (Rodrigues)

Rotated point
  (1, 0, 0) → (0.7071067812, 0.7071067812, 0)

Inverse = transpose of R
   0.7071067812  0.7071067812  0
  -0.7071067812  0.7071067812  0
   0             0             1

Unit quaternion
  x = 0
  y = 0
  z = 0.3826834324
  w = 0.9238795325  (w is the real part)

Axis and angle of R
  45° (0.7853981634 rad) about (0, 0, 1)"
    );
}
