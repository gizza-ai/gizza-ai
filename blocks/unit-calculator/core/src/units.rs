//! The units: symbols, names, SI prefixes, and definitions written as expressions in other units.
//! Definitions and exact factors follow NIST SP 811 appendix B and the SI Brochure.

/// Exponents of m, kg, s, A, K, mol, cd, bit and rad, in twelfths, so that square and cube roots
/// of units are possible. The radian is tracked although the SI counts it as 1.
pub type Dims = [i32; 9];
pub const WHOLE: i32 = 12;
pub const NO_DIMS: Dims = [0; 9];
pub const BASE: [&str; 9] = ["m", "kg", "s", "A", "K", "mol", "cd", "bit", "rad"];
pub const LENGTH: usize = 0;
pub const MASS: usize = 1;
pub const TIME: usize = 2;
pub const TEMP: usize = 4;
pub const LIGHT: usize = 6;
pub const ANGLE: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Scale {
    C,
    F,
}

pub enum Body {
    /// Index of the base quantity, and how many of this unit make one base unit.
    Base(usize, i64),
    /// An expression in other units.
    Is(&'static str),
    /// A temperature scale with an offset; as a difference it is this many kelvin.
    Scale(Scale, &'static str),
}

pub struct Def {
    /// Case matters. The first one is used in results.
    pub symbols: &'static [&'static str],
    /// Case does not matter, and a plural s is understood. The first one is used in results.
    pub names: &'static [&'static str],
    /// The prefixes that make sense, separated by spaces.
    pub prefixes: &'static str,
    pub body: Body,
    /// Said whenever the unit is used, because the word has a second meaning.
    pub note: &'static str,
    /// Results may be shown in the parts of the definition: mph * h = mi.
    pub parts: bool,
}

const SI: &str = "Q R Y Z E P T G M k h da d c m µ n p f a z y r q";
/// For units where the rare prefixes would only catch typing errors.
const SOME: &str = "T G M k h d c m µ n p f";
const DATA: &str = "k M G T P E Ki Mi Gi Ti Pi Ei";
const BIG: &str = "k M G T";
const NONE: &str = "";
const SURVEY: &str = "the US survey foot, 1200/3937 m, was replaced by the international foot, 0.3048 m, at the end of 2022";

const fn def(symbols: &'static [&'static str], names: &'static [&'static str], prefixes: &'static str, body: &'static str) -> Def {
    Def { symbols, names, prefixes, body: Body::Is(body), note: "", parts: false }
}

const fn base(symbols: &'static [&'static str], names: &'static [&'static str], prefixes: &'static str, index: usize, per: i64) -> Def {
    Def { symbols, names, prefixes, body: Body::Base(index, per), note: "", parts: false }
}

impl Def {
    const fn note(mut self, note: &'static str) -> Def {
        self.note = note;
        self
    }

    const fn parts(mut self) -> Def {
        self.parts = true;
        self
    }
}

pub static UNITS: &[Def] = &[
    // SI base units, the bit, and angles.
    base(&["m"], &["metre", "meter"], SI, 0, 1),
    base(&["g"], &["gram", "gramme"], SI, 1, 1000),
    base(&["s", "sec", "secs"], &["second"], SI, 2, 1),
    base(&["A", "amp", "amps"], &["ampere"], SI, 3, 1),
    base(&["K", "°K", "degK"], &["kelvin", "degree kelvin", "degrees kelvin", "deg k"], SI, 4, 1),
    base(&["mol"], &["mole"], SI, 5, 1),
    base(&["cd"], &["candela"], SI, 6, 1),
    base(&["bit", "b"], &["bit"], DATA, 7, 1),
    base(&["rad"], &["radian"], "m µ n", 8, 1),
    def(&["sr"], &["steradian"], "m µ", "1 rad^2"),
    def(&["deg", "°"], &["degree", "degree of arc", "degrees of arc"], NONE, "pi/180 rad"),
    def(&["arcmin"], &["arcminute", "minute of arc", "minutes of arc"], NONE, "1/60 deg"),
    def(&["arcsec"], &["arcsecond", "second of arc", "seconds of arc"], "m µ", "1/3600 deg"),
    def(&["gon", "grad"], &["gradian"], NONE, "9/10 deg"),
    def(&["turn", "rev"], &["revolution"], NONE, "360 deg"),
    // SI derived units.
    def(&["Hz"], &["hertz"], SI, "1/(1 s)"),
    def(&["N"], &["newton"], SI, "1 kg*m/s^2"),
    def(&["Pa"], &["pascal"], SI, "1 N/m^2"),
    def(&["J"], &["joule"], SI, "1 N*m"),
    def(&["W"], &["watt"], SI, "1 J/s"),
    def(&["C"], &["coulomb"], SI, "1 A*s"),
    def(&["V"], &["volt"], SI, "1 W/A"),
    def(&["F"], &["farad"], SI, "1 C/V"),
    def(&["Ω", "ohm", "ohms"], &["ohm"], SI, "1 V/A"),
    def(&["S", "mho"], &["siemens"], SI, "1 A/V"),
    def(&["Wb"], &["weber"], SI, "1 V*s"),
    def(&["T"], &["tesla"], SI, "1 Wb/m^2"),
    def(&["H"], &["henry", "henries"], SI, "1 Wb/A"),
    def(&["lm"], &["lumen"], SI, "1 cd*sr"),
    def(&["lx"], &["lux"], SI, "1 lm/m^2"),
    def(&["Bq"], &["becquerel"], SI, "1/(1 s)"),
    def(&["Gy"], &["gray"], SI, "1 J/kg"),
    def(&["Sv"], &["sievert"], SI, "1 J/kg"),
    def(&["kat"], &["katal"], SI, "1 mol/s"),
    def(&["Nm"], &["newton metre", "newton meter"], SOME, "1 N*m").parts(),
    def(&["VA"], &["volt ampere", "volt amp"], SOME, "1 V*A"),
    def(&["var"], &[], SOME, "1 V*A"),
    // Used with the SI.
    def(&["min", "mins"], &["minute"], NONE, "60 s"),
    def(&["h", "hr", "hrs"], &["hour"], NONE, "3600 s"),
    def(&["d"], &["day"], NONE, "24 h"),
    def(&["wk", "wks"], &["week"], NONE, "7 d"),
    def(&["fortnight"], &["fortnight"], NONE, "14 d"),
    def(&["month", "mo"], &["month"], NONE, "487/16 d").note("a month is taken as 30.4375 days, 1/12 of a year of 365.25 days"),
    def(&["yr", "yrs"], &["year", "julian year"], "k M G", "365.25 d").note("a year is taken as 365.25 days (Julian year)"),
    def(&["L", "l"], &["litre", "liter"], SI, "1 dm^3"),
    def(&["ha"], &["hectare"], NONE, "10000 m^2"),
    def(&["are"], &["are"], NONE, "100 m^2"),
    def(&["t"], &["tonne", "metric ton"], "M G T", "1000 kg"),
    def(&["Wh"], &["watt hour"], SOME, "1 W*h").parts(),
    def(&["Ah"], &["ampere hour", "amp hour"], SOME, "1 A*h").parts(),
    def(&["eV"], &["electronvolt", "electron volt"], SI, "1.602176634e-19 J"),
    def(&["Da", "u", "amu"], &["dalton", "atomic mass unit"], "k M", "1.66053906892e-27 kg").note("the dalton is a measured value (CODATA 2022)"),
    def(&["au"], &["astronomical unit"], NONE, "149597870700 m"),
    def(&["ly"], &["light year", "lightyear"], BIG, "9460730472580800 m"),
    def(&["pc"], &["parsec"], BIG, "648000/pi au"),
    def(&["bar"], &["bar"], "M k d m µ", "100000 Pa"),
    // Length.
    def(&["in"], &["inch", "inches"], "µ", "25.4 mm"),
    def(&["ft"], &["foot", "feet"], NONE, "304.8 mm"),
    def(&["US survey ft"], &["us survey foot", "us survey feet", "survey foot", "survey feet", "survey ft"], NONE, "(1200/3937) m").note(SURVEY),
    def(&["US survey mi"], &["us survey mile", "survey mile", "survey mi"], NONE, "5280 US survey ft").note(SURVEY),
    def(&["yd", "yds"], &["yard"], NONE, "914.4 mm"),
    def(&["mi"], &["mile", "statute mile"], NONE, "1609.344 m"),
    def(&["nmi", "Nmi"], &["nautical mile"], NONE, "1852 m"),
    def(&["mil"], &["mil", "thou"], NONE, "0.0254 mm").note("mil is the length of 0.001 inch; for the volume write mL"),
    def(&["micron"], &["micron"], NONE, "0.001 mm"),
    def(&["Å"], &["angstrom", "ångström", "ångstrom"], NONE, "0.1 nm"),
    def(&["fathom"], &["fathom"], NONE, "6 ft"),
    def(&["rod"], &["rod"], NONE, "16.5 ft"),
    def(&["chain"], &["chain"], NONE, "66 ft"),
    def(&["furlong"], &["furlong"], NONE, "660 ft"),
    def(&["point"], &["point"], NONE, "1/72 in"),
    def(&["pica"], &["pica"], NONE, "1/6 in"),
    // Mass.
    def(&["lb", "lbs", "lbm"], &["pound", "pound mass", "pounds mass"], NONE, "0.45359237 kg"),
    def(&["oz"], &["ounce"], NONE, "1/16 lb"),
    def(&["ozt", "oz t"], &["troy ounce", "ounce troy", "ounces troy", "troy oz", "oz troy"], NONE, "31.1034768 g"),
    def(&["dwt"], &["pennyweight"], NONE, "1.55517384 g"),
    def(&["gr"], &["grain"], NONE, "64.79891 mg").note("gr is the grain; for the gram write g"),
    def(&["ct"], &["carat"], NONE, "200 mg"),
    def(&["st"], &["stone"], NONE, "14 lb"),
    def(&["slug"], &["slug"], NONE, "1 lbf*s^2/ft"),
    def(&["short ton"], &["short ton", "us ton"], NONE, "2000 lb"),
    def(&["long ton"], &["long ton", "imperial ton", "uk ton"], NONE, "2240 lb"),
    def(&["short cwt"], &["short hundredweight", "us hundredweight", "us cwt"], NONE, "100 lb"),
    def(&["long cwt"], &["long hundredweight", "imperial hundredweight", "uk hundredweight", "uk cwt", "imperial cwt"], NONE, "112 lb"),
    // Area.
    def(&["acre", "ac"], &["acre"], NONE, "43560 ft^2"),
    def(&["barn"], &["barn"], "M k m µ n p f", "1e-28 m^2"),
    def(&["sqm"], &[], NONE, "1 m^2"),
    def(&["sqkm"], &[], NONE, "1 km^2"),
    def(&["sqcm"], &[], NONE, "1 cm^2"),
    def(&["sqin"], &[], NONE, "1 in^2"),
    def(&["sqft"], &[], NONE, "1 ft^2"),
    def(&["sqyd"], &[], NONE, "1 yd^2"),
    def(&["sqmi"], &[], NONE, "1 mi^2"),
    // Volume.
    def(&["cc", "ccm"], &[], NONE, "1 cm^3"),
    def(&["cuin"], &[], NONE, "1 in^3"),
    def(&["cuft"], &[], NONE, "1 ft^3"),
    def(&["US gal"], &["us gallon", "us liquid gallon", "us gal"], NONE, "231 in^3"),
    def(&["US qt"], &["us quart", "us liquid quart", "us qt"], NONE, "1/4 US gal"),
    def(&["US pt"], &["us pint", "us liquid pint", "us pt"], NONE, "1/8 US gal"),
    def(&["US gill"], &["us gill"], NONE, "1/32 US gal"),
    def(&["US fl oz"], &["us fluid ounce", "us fl oz", "us floz"], NONE, "1/128 US gal"),
    def(&["US bu"], &["us bushel", "us bu"], NONE, "2150.42 in^3"),
    def(&["US pk"], &["us peck", "us pk"], NONE, "1/4 US bu"),
    def(&["imp gal"], &["imperial gallon", "uk gallon", "imperial gal", "imp gallon", "uk gal"], NONE, "4.54609 L"),
    def(&["imp qt"], &["imperial quart", "uk quart", "imperial qt", "imp quart", "uk qt"], NONE, "1/4 imp gal"),
    def(&["imp pt"], &["imperial pint", "uk pint", "imperial pt", "imp pint", "uk pt"], NONE, "1/8 imp gal"),
    def(&["imp gill"], &["imperial gill", "uk gill"], NONE, "1/32 imp gal"),
    def(&["imp fl oz"], &["imperial fluid ounce", "uk fluid ounce", "imperial fl oz", "uk fl oz", "uk floz", "imp fluid ounce"], NONE, "1/160 imp gal"),
    def(&["imp bu"], &["imperial bushel", "uk bushel", "imp bushel"], NONE, "8 imp gal"),
    def(&["imp pk"], &["imperial peck", "uk peck", "imp peck"], NONE, "2 imp gal"),
    def(&["US cup"], &["us cup"], NONE, "1/16 US gal"),
    def(&["US tbsp"], &["us tablespoon", "us tbsp"], NONE, "1/256 US gal"),
    def(&["US tsp"], &["us teaspoon", "us tsp"], NONE, "1/768 US gal"),
    def(&["metric cup"], &["metric cup"], NONE, "250 mL"),
    def(&["metric tbsp"], &["metric tablespoon", "metric tbsp"], NONE, "15 mL"),
    def(&["metric tsp"], &["metric teaspoon", "metric tsp"], NONE, "5 mL"),
    def(&["bbl"], &["barrel", "oil barrel", "barrel of oil", "barrels of oil"], "k M", "42 US gal").note("a barrel is the oil barrel of 42 US gallons"),
    // Speed and flow.
    def(&["mph"], &["mile per hour", "miles per hour"], NONE, "1 mi/h").parts(),
    def(&["km/h", "kph", "kmh", "kmph"], &[], NONE, "1 km/h").parts(),
    def(&["kn", "knots", "kts"], &["knot"], NONE, "1 nmi/h").parts(),
    def(&["fps"], &[], NONE, "1 ft/s").parts(),
    def(&["US gpm"], &["us gpm"], NONE, "1 US gal/min").parts(),
    def(&["imp gpm"], &["imperial gpm", "uk gpm"], NONE, "1 imp gal/min").parts(),
    def(&["cfm"], &[], NONE, "1 ft^3/min").parts(),
    def(&["US mpg"], &["us mpg"], NONE, "1 mi/US gal").parts(),
    def(&["imp mpg"], &["imperial mpg", "uk mpg"], NONE, "1 mi/imp gal").parts(),
    def(&["rpm"], &[], "k", "1 turn/min").parts(),
    def(&["rps"], &[], NONE, "1 turn/s").parts(),
    def(&["c"], &["speed of light"], NONE, "299792458 m/s").note("c is the speed of light"),
    def(&["gn", "g0"], &["standard gravity"], NONE, "9.80665 m/s^2"),
    // Force.
    def(&["lbf"], &["pound force", "pounds force"], NONE, "1 lb*gn"),
    def(&["ozf"], &["ounce force", "ounces force"], NONE, "1 oz*gn"),
    def(&["kgf", "kp"], &["kilogram force", "kilograms force", "kilopond"], NONE, "1 kg*gn"),
    def(&["gf"], &["gram force", "grams force"], NONE, "1 g*gn"),
    def(&["tonf"], &["short ton force"], NONE, "2000 lbf").note("tonf is the force of a short ton, 2000 lbf"),
    def(&["kip"], &["kip"], NONE, "1000 lbf"),
    def(&["pdl"], &["poundal"], NONE, "1 lb*ft/s^2"),
    def(&["dyn"], &["dyne"], "M k m", "0.00001 N"),
    // Pressure.
    def(&["psi"], &["pound per square inch", "pounds per square inch"], "k M", "1 lbf/in^2"),
    def(&["ksi"], &[], NONE, "1000 psi"),
    def(&["psf"], &["pound per square foot", "pounds per square foot"], NONE, "1 lbf/ft^2"),
    def(&["atm"], &["atmosphere", "standard atmosphere"], NONE, "101325 Pa"),
    def(&["Torr", "torr"], &["torr"], "m µ", "1/760 atm"),
    def(&["mmHg"], &["mm hg", "mm of mercury", "millimetre of mercury", "millimetres of mercury", "millimeter of mercury", "millimeters of mercury"], NONE, "133.322387415 Pa"),
    def(&["cmHg"], &["cm hg", "cm of mercury"], NONE, "1333.22387415 Pa"),
    def(&["inHg"], &["in hg", "inch of mercury", "inches of mercury"], NONE, "25.4 mmHg"),
    def(&["mmH2O"], &["mm h2o", "mm of water"], NONE, "9.80665 Pa"),
    def(&["cmH2O"], &["cm h2o", "cm of water"], NONE, "98.0665 Pa"),
    def(&["inH2O"], &["in h2o", "inch of water", "inches of water"], NONE, "25.4 mmH2O"),
    def(&["ftH2O"], &["ft h2o", "foot of water", "feet of water"], NONE, "304.8 mmH2O"),
    // Energy and power.
    def(&["cal"], &["calorie", "small calorie"], "k M G", "4.184 J").note("1 cal is taken as 4.184 J (thermochemical); the calorie on food labels is the kcal"),
    def(&["Cal"], &["food calorie", "large calorie"], NONE, "4184 J").note("Cal is the food calorie, 1 kcal"),
    def(&["Btu", "BTU"], &["british thermal unit"], "k", "1055.05585262 J").note("Btu is the International Table Btu, 1055.05585262 J"),
    def(&["MMBtu", "MMBTU"], &[], NONE, "1000000 Btu").note("MMBtu is one million Btu"),
    def(&["therm"], &["therm"], NONE, "105480400 J").note("therm is the US therm of 105480400 J; the therm of the EC is 105506000 J"),
    def(&["erg"], &["erg"], "M k", "1e-7 J"),
    def(&["ton TNT"], &["ton tnt", "tons tnt", "ton of tnt", "tons of tnt"], NONE, "4.184e9 J"),
    def(&["ft lbf"], &["ft-lb", "ft-lbs", "ft-lbf", "foot pound", "foot pound force", "pound foot", "lb-ft", "lbf-ft", "lbs-ft", "pound force foot"], NONE, "1 ft*lbf").note("a foot-pound is taken as ft*lbf, with the pound as a force").parts(),
    def(&["in lbf"], &["in-lb", "in-lbs", "in-lbf", "inch pound", "pound inch", "lb-in", "lbf-in", "lbs-in"], NONE, "1 in*lbf").note("an inch-pound is taken as in*lbf, with the pound as a force").parts(),
    def(&["hp", "bhp"], &["horsepower", "mechanical horsepower", "imperial horsepower"], "k", "550 ft*lbf/s").note("hp is the mechanical horsepower of 550 ft*lbf/s; for the metric one write PS"),
    def(&["PS"], &["metric horsepower"], NONE, "75 kgf*m/s"),
    def(&["TR"], &["ton of refrigeration", "tons of refrigeration", "refrigeration ton"], NONE, "12000 Btu/h"),
    // CGS and radiation.
    def(&["P"], &["poise"], "c m", "0.1 Pa*s"),
    def(&["St"], &["stokes", "stoke"], "c m", "1 cm^2/s"),
    def(&["G"], &["gauss"], "m µ", "0.0001 T"),
    def(&["Mx"], &["maxwell"], "k M", "1e-8 Wb"),
    def(&["Oe"], &["oersted"], "k", "250/pi A/m"),
    def(&["Ci"], &["curie"], "M k m µ n p", "3.7e10 Bq"),
    def(&["rem"], &["rem"], "m µ", "0.01 Sv"),
    def(&["fc"], &["footcandle", "foot candle"], NONE, "1 lm/ft^2"),
    // Data rates.
    def(&["bps"], &["bit per second", "bits per second"], DATA, "1 bit/s").parts(),
    def(&["B"], &["byte"], DATA, "8 bit"),
    def(&["Bps"], &["byte per second", "bytes per second"], DATA, "1 B/s").parts(),
    // Plain ratios.
    def(&["%"], &["percent", "per cent"], NONE, "1/(100)"),
    def(&["‰"], &["per mille", "permille"], NONE, "1/(1000)"),
    def(&["ppm"], &["part per million", "parts per million"], NONE, "1/(1000000)"),
    def(&["ppb"], &["part per billion", "parts per billion"], NONE, "1/(1000000000)"),
    // Temperature.
    Def { symbols: &["°C", "degC"], names: &["degree celsius", "degrees celsius", "celsius", "centigrade", "deg c", "degrees c", "degree c", "degrees centigrade"], prefixes: NONE, body: Body::Scale(Scale::C, "1 K"), note: "", parts: false },
    Def { symbols: &["°F", "degF"], names: &["degree fahrenheit", "degrees fahrenheit", "fahrenheit", "deg f", "degrees f", "degree f"], prefixes: NONE, body: Body::Scale(Scale::F, "5/9 K"), note: "", parts: false },
    def(&["°R", "degR"], &["degree rankine", "degrees rankine", "rankine", "deg r"], NONE, "5/9 K"),
    def(&["delta_degC", "ΔdegC", "Δ°C"], &["delta celsius", "delta deg c"], NONE, "1 K"),
    def(&["delta_degF", "ΔdegF", "Δ°F"], &["delta fahrenheit", "delta deg f"], NONE, "5/9 K"),
];

/// Symbol, name, power of the base, base.
pub static PREFIXES: &[(&str, &str, i32, i64)] = &[
    ("Q", "quetta", 30, 10), ("R", "ronna", 27, 10), ("Y", "yotta", 24, 10), ("Z", "zetta", 21, 10), ("E", "exa", 18, 10), ("P", "peta", 15, 10),
    ("T", "tera", 12, 10), ("G", "giga", 9, 10), ("M", "mega", 6, 10), ("k", "kilo", 3, 10), ("h", "hecto", 2, 10), ("da", "deca", 1, 10),
    ("d", "deci", -1, 10), ("c", "centi", -2, 10), ("m", "milli", -3, 10), ("µ", "micro", -6, 10), ("n", "nano", -9, 10), ("p", "pico", -12, 10),
    ("f", "femto", -15, 10), ("a", "atto", -18, 10), ("z", "zepto", -21, 10), ("y", "yocto", -24, 10), ("r", "ronto", -27, 10), ("q", "quecto", -30, 10),
    ("Ki", "kibi", 1, 1024), ("Mi", "mebi", 2, 1024), ("Gi", "gibi", 3, 1024), ("Ti", "tebi", 4, 1024), ("Pi", "pebi", 5, 1024), ("Ei", "exbi", 6, 1024),
];

/// Words whose size depends on the `measures` setting: US and imperial symbol.
const BY_MEASURES: &[(&[&str], &str, &str)] = &[
    (&["gal", "gallon", "gallons", "gals"], "US gal", "imp gal"),
    (&["qt", "quart", "quarts", "qts"], "US qt", "imp qt"),
    (&["pt", "pint", "pints", "pts"], "US pt", "imp pt"),
    (&["gill", "gills"], "US gill", "imp gill"),
    (&["fl oz", "floz", "fl-oz", "fluid ounce", "fluid ounces"], "US fl oz", "imp fl oz"),
    (&["bu", "bushel", "bushels"], "US bu", "imp bu"),
    (&["pk", "peck", "pecks"], "US pk", "imp pk"),
    (&["gpm"], "US gpm", "imp gpm"),
    (&["mpg", "miles per gallon"], "US mpg", "imp mpg"),
    (&["cup", "cups"], "US cup", ""),
    (&["tbsp", "tablespoon", "tablespoons"], "US tbsp", ""),
    (&["tsp", "teaspoon", "teaspoons"], "US tsp", ""),
];

/// Words that are refused, because the readings differ too much. Case matters for one letter.
const UNCLEAR: &[(&[&str], &str)] = &[
    (&["ton", "tons"], "“ton” has three meanings: write “short ton” (US, 2000 lb), “long ton” (UK, 2240 lb) or “tonne” (metric, 1000 kg)"),
    (&["cwt", "hundredweight", "hundredweights"], "“hundredweight” has two meanings: write “short cwt” (US, 100 lb) or “long cwt” (UK, 112 lb)"),
    (&["kt"], "“kt” could be knots or kilotonnes: write “kn” or “1000 t”"),
    (&["a"], "“a” could be a year or an are: write “yr” or “are”; the ampere is “A”"),
    (&["R"], "“R” could be degrees Rankine, the gas constant or roentgen: for the temperature write “degR”"),
    (&["M"], "“M” alone is no unit here: write “m” for metre, “mi” for mile, “min” for minute, or “mol/L” for molar"),
    (&["y"], "write “yr” for year or “yd” for yard"),
    (&["db", "dB", "dba", "dbm", "mach"], "logarithmic scales and Mach numbers are not supported"),
    (&["psig", "psia"], "write “psi”: gauge and absolute pressure are not distinguished, so add 14.6959 psi to a gauge pressure yourself"),
    (&["usd", "eur", "gbp", "dollar", "dollars", "euro", "euros"], "currencies are not supported; use currency-converter"),
];

/// Usual spellings that would otherwise mean something else, or nothing.
const SPELLINGS: &[(&str, &str, &str)] = &[
    ("C", "C", "“C” was read as coulomb; for degrees Celsius write degC"),
    ("F", "F", "“F” was read as farad; for degrees Fahrenheit write degF"),
    ("Calorie", "Cal", "“Calorie” with a capital C was read as the food calorie, 1 kcal; for the small calorie write cal"),
    ("Calories", "Cal", "“Calories” with a capital C was read as food calories, 1 kcal each; for the small calorie write cal"),
    ("KN", "kN", "“KN” was read as kilonewtons; for knots write kn"),
    ("PA", "Pa", "“PA” was read as pascals"),
    ("KB", "kB", "“KB” was read as kB, 1000 bytes; for 1024 bytes write KiB"),
    ("ML", "ML", "“ML” was read as megalitres; the millilitre is mL"),
    ("Mg", "Mg", "“Mg” was read as megagrams, which are tonnes; the milligram is mg"),
    ("kms", "km", "“kms” was read as km"),
    ("cms", "cm", "“cms” was read as cm"),
    ("kgs", "kg", "“kgs” was read as kg"),
    ("am", "am", "“am” was read as attometres; times of day are not supported"),
    ("pm", "pm", "“pm” was read as picometres; times of day are not supported"),
    ("pH", "pH", "“pH” was read as picohenries; the pH value is not supported"),
    ("Gs", "Gs", "“Gs” was read as gigaseconds; for gauss write G"),
    ("G", "G", "“G” was read as gauss; for standard gravity write gn"),
    ("NM", "nmi", "“NM” was read as nautical miles; the nanometre is nm and the newton metre is N*m"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Unit {
    pub def: usize,
    pub prefix: Option<usize>,
}

impl Unit {
    pub fn def(&self) -> &'static Def {
        &UNITS[self.def]
    }

    pub fn symbol(&self) -> String {
        let symbol = self.def().symbols[0];
        match self.prefix {
            Some(p) => format!("{}{symbol}", PREFIXES[p].0),
            None => symbol.into(),
        }
    }

    pub fn name(&self) -> String {
        let name = self.def().names.first().copied().unwrap_or("");
        match self.prefix {
            Some(p) if !name.is_empty() => format!("{}{name}", PREFIXES[p].1),
            _ => name.into(),
        }
    }

    pub fn scale(&self) -> Option<Scale> {
        match self.def().body {
            Body::Scale(scale, _) => Some(scale),
            _ => None,
        }
    }

    /// Whether the symbol without prefix is this one.
    pub fn is(&self, symbol: &str) -> bool {
        self.def().symbols[0] == symbol
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Measures {
    #[default]
    Us,
    Imperial,
}

fn allows(def: &Def, prefix: usize) -> bool {
    def.prefixes.split(' ').any(|p| p == PREFIXES[prefix].0)
}

fn by_symbol(word: &str) -> Option<Unit> {
    let at = |s: &str| UNITS.iter().position(|d| d.symbols.contains(&s));
    if let Some(def) = at(word) {
        return Some(Unit { def, prefix: None });
    }
    PREFIXES.iter().enumerate().find_map(|(p, prefix)| {
        // u is the usual way to type µ.
        let rest = word.strip_prefix(prefix.0).or_else(|| if prefix.0 == "µ" { word.strip_prefix('u') } else { None })?;
        let def = UNITS.iter().position(|d| allows(d, p) && d.symbols.contains(&rest))?;
        Some(Unit { def, prefix: Some(p) })
    })
}

/// `word` is in lower case.
fn by_name(word: &str) -> Option<Unit> {
    let at = |s: &str| {
        let single = s.strip_suffix('s').unwrap_or(s);
        UNITS.iter().position(|d| d.names.iter().any(|n| *n == s || *n == single))
    };
    if let Some(def) = at(word) {
        return Some(Unit { def, prefix: None });
    }
    PREFIXES.iter().enumerate().find_map(|(p, prefix)| {
        let def = at(word.strip_prefix(prefix.1)?)?;
        allows(&UNITS[def], p).then_some(Unit { def, prefix: Some(p) })
    })
}

/// Symbols that differ from `word` only in upper and lower case, with the usual prefixes.
fn by_any_case(word: &str) -> Vec<Unit> {
    let same = |s: &str| s.to_lowercase() == word.to_lowercase();
    let plain: Vec<Unit> = (0..UNITS.len()).filter(|&i| UNITS[i].symbols.iter().any(|s| same(s))).map(|def| Unit { def, prefix: None }).collect();
    if !plain.is_empty() {
        return plain;
    }
    let mut found = Vec::new();
    for (p, prefix) in PREFIXES.iter().enumerate().filter(|(_, x)| ["T", "G", "M", "k", "c", "m", "µ", "n", "Ki", "Mi", "Gi", "Ti"].contains(&x.0)) {
        for (def, d) in UNITS.iter().enumerate().filter(|(_, d)| allows(d, p) && d.symbols[0] != "G") {
            let hit = d.symbols.iter().any(|s| same(&format!("{}{s}", prefix.0)) || (prefix.0 == "µ" && same(&format!("u{s}"))));
            if hit {
                found.push(Unit { def, prefix: Some(p) });
            }
        }
    }
    found
}

pub struct Found {
    pub unit: Unit,
    pub note: Option<String>,
}

fn exact(symbol: &str) -> Option<Unit> {
    by_symbol(symbol)
}

/// Words of one unit, joined by single spaces or hyphens. None if there is no such unit;
/// an error if the word is known but unclear.
pub fn find(word: &str, measures: Measures) -> Result<Option<Found>, String> {
    let lower = word.to_lowercase();
    let unclear = |(words, message): &(&[&str], &str)| {
        let hit = words.iter().any(|w| if w.chars().count() < 3 { *w == word } else { *w == lower });
        hit.then(|| message.to_string())
    };
    if let Some(message) = UNCLEAR.iter().find_map(unclear) {
        return Err(message);
    }
    if let Some((_, symbol, note)) = SPELLINGS.iter().find(|(w, ..)| *w == word) {
        return Ok(exact(symbol).map(|unit| Found { unit, note: (!note.is_empty()).then(|| note.to_string()) }));
    }
    if let Some((_, us, imperial)) = BY_MEASURES.iter().find(|(words, ..)| words.contains(&lower.as_str())) {
        let (symbol, other) = if measures == Measures::Us { (us, imperial) } else { (imperial, us) };
        if symbol.is_empty() {
            return Err(format!("“{word}” has no imperial size in use today: write “{us}” or “metric {}”", us.trim_start_matches("US ")));
        }
        let metric = format!("metric {}", us.trim_start_matches("US "));
        let other = if other.is_empty() { &metric } else { *other };
        return Ok(exact(symbol).map(|unit| Found { unit, note: Some(format!("“{word}” was read as {symbol}; for the other size write “{other}”")) }));
    }
    if let Some(unit) = by_symbol(word).or_else(|| by_name(&lower)) {
        // Bits and bytes differ only in the case of one letter.
        let bits = unit.is("bit") && word.ends_with('b');
        let spelled = word.contains("lbf") || lower.contains("force");
        if spelled && unit.def().parts {
            return Ok(Some(Found { unit: Unit { ..unit }, note: Some(String::new()) }));
        }
        let note = bits.then(|| format!("“{word}” was read as bits; for bytes write a capital B"));
        return Ok(Some(Found { unit, note }));
    }
    match by_any_case(word).as_slice() {
        [] => Ok(None),
        [unit] => Ok(Some(Found { unit: *unit, note: Some(format!("“{word}” was read as {} ({})", unit.symbol(), unit.name())) })),
        several => {
            let list: Vec<String> = several.iter().map(|u| format!("{} ({})", u.symbol(), u.name())).collect();
            Err(format!("upper and lower case matter: “{word}” could be {}", list.join(" or ")))
        }
    }
}

/// Whether a phrase of several words is one unit, so that the words belong together.
pub fn is_phrase(words: &str) -> bool {
    let lower = words.to_lowercase();
    BY_MEASURES.iter().any(|(list, ..)| list.contains(&lower.as_str())) || {
        let single = lower.strip_suffix('s').unwrap_or(&lower);
        UNITS.iter().any(|d| d.names.iter().any(|n| *n == lower || *n == single) || d.symbols.contains(&words))
    }
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let substituted = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = substituted.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// The name of a unit that is probably meant by a misspelled one.
pub fn near(word: &str) -> Option<String> {
    let lower = word.to_lowercase();
    let single = lower.strip_suffix('s').unwrap_or(&lower);
    let length = single.chars().count();
    if !(4..=24).contains(&length) {
        return None;
    }
    let allowed = if length < 7 { 1 } else { 2 };
    let names = UNITS.iter().flat_map(|d| d.names.iter()).chain(BY_MEASURES.iter().flat_map(|(w, ..)| w.iter()));
    let plain = names.clone().map(|n| (distance(single, n), n.to_string()));
    let prefixed = PREFIXES.iter().filter_map(|p| Some((p, single.strip_prefix(p.1)?))).flat_map(|(p, rest)| {
        UNITS.iter().flat_map(|d| d.names.iter()).map(move |n| (distance(rest, n), format!("{}{n}", p.1)))
    });
    plain.chain(prefixed).filter(|(d, n)| *d <= allowed && n.chars().count() >= 4).min_by_key(|(d, _)| *d).map(|(_, n)| n)
}
