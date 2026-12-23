//! Expected values come from outside this crate; each test names its source.
use super::*;

fn d(vin: &str) -> Decoded {
    decode(vin, 2026).unwrap()
}

/// 49 CFR 565.15 Table VI works 1G4AH59H?5G118341 through to check digit 4.
/// The other two are from Wikipedia, "Vehicle identification number": the worked
/// example 1M8GDM9A_KP042788 (X) and the all-ones VIN.
#[test]
fn check_digit_published_examples() {
    for (vin, digit) in
        [("1G4AH59H45G118341", '4'), ("1M8GDM9AXKP042788", 'X'), ("11111111111111111", '1')]
    {
        let r = d(vin);
        assert_eq!((r.expected_check_digit, r.check_digit_valid), (digit, true), "{vin}");
    }
    assert!(!d("1G4AH59H55G118341").check_digit_valid);
}

/// Wikipedia, same article: genuine European/Korean VINs that do not pass.
#[test]
fn check_digit_not_used_outside_north_america() {
    for vin in ["WP0ZZZ99ZTS392124", "KLATF08Y1VB363636"] {
        let r = d(vin);
        assert!(!r.check_digit_valid, "{vin}");
        assert!(r.check_digit_note.contains("does not make the VIN wrong"), "{vin}");
        assert_eq!(r.model_year, None, "{vin}");
        assert_eq!(r.model_year_status, YearStatus::Unconfirmed);
    }
}

/// 49 CFR 565.15 Table III, every letter.
#[test]
fn letter_values_table_iii() {
    let table = "A1 B2 C3 D4 E5 F6 G7 H8 J1 K2 L3 M4 N5 P7 R9 S2 T3 U4 V5 W6 X7 Y8 Z9";
    for pair in table.split(' ') {
        let mut c = pair.chars();
        let (letter, value) = (c.next().unwrap(), c.next().unwrap());
        assert_eq!(char_value(letter), value.to_digit(10), "{letter}");
    }
    assert!("IOQ".chars().all(|c| char_value(c).is_none()));
}

/// 49 CFR 565.15 Table VII, every row from 2005 to 2039, read in 2039.
#[test]
fn year_codes_table_vii() {
    let table = "2005 5 2006 6 2007 7 2008 8 2009 9 2010 A 2011 B 2012 C 2013 D 2014 E 2015 F \
        2016 G 2017 H 2018 J 2019 K 2020 L 2021 M 2022 N 2023 P 2024 R 2025 S 2026 T 2027 V \
        2028 W 2029 X 2030 Y 2031 1 2032 2 2033 3 2034 4 2035 5 2036 6 2037 7 2038 8 2039 9";
    let words: Vec<&str> = table.split_whitespace().collect();
    assert_eq!(words.len(), 70);
    for row in words.chunks(2) {
        let year: u16 = row[0].parse().unwrap();
        let mut vin: Vec<char> = "1HGCM82633A004352".chars().collect();
        vin[9] = row[1].chars().next().unwrap();
        let got = model_year(&vin, None, Some("United States"), Check::Passes, 2039).candidates;
        assert!(got.contains(&year), "{year}: {got:?}");
    }
}

/// NHTSA vPIC DecodeVINValuesBatch, run 2026-12-22. vPIC reported the check digit
/// as correct for each. Columns: model year, make, manufacturer, vehicle type. For the
/// first row vPIC names American Honda, which filed the code; the builder is from Wikibooks.
#[test]
fn matches_nhtsa_vpic() {
    let rows = [
        ("1HGCM82633A004352", 2003, "Honda", "Honda Development & Manufacturing of America, LLC (formerly Honda of America Mfg., Ohio)", "car"),
        ("5YJSA1CN8DFP01234", 2013, "Tesla", "Tesla, Inc.", "car"),
        ("1FTEW1EP3FFA00001", 2015, "Ford", "Ford Motor Company", "truck"),
        ("1FTFW1ET5DFA00001", 2013, "Ford", "Ford Motor Company", "truck"),
        ("WBA3A5C52DF000001", 2013, "BMW", "BMW AG", "car"),
        ("2T3DFREV4FW000001", 2015, "Toyota", "Toyota Motor Manufacturing Canada", "mpv"),
        ("JH4KA7567PC000001", 1993, "Acura", "Honda Motor Co., Ltd.", "car"),
        ("5TDZA23C66S000001", 2006, "Toyota", "Toyota Motor Manufacturing, Indiana, Inc.", "mpv"),
        ("1HD1KB4117Y000001", 2007, "Harley-Davidson", "Harley-Davidson Motor Company, Inc.", "motorcycle"),
        ("1GCEC14X83Z000001", 2003, "Chevrolet", "General Motors LLC", "truck"),
        ("3VWFE21C04M000001", 2004, "Volkswagen", "Volkswagen de Mexico SA de CV", "car"),
        ("4T1BE46KX7U000001", 2007, "Toyota", "Toyota Motor Manufacturing, Kentucky, Inc.", "car"),
        ("1C4RJFAG8FC000001", 2015, "Jeep", "FCA US LLC", "mpv"),
        ("7SAYGDEEXPF000001", 2023, "Tesla", "Tesla, Inc.", "mpv"),
        ("1FMCU0F70DUA00001", 2013, "Ford", "Ford Motor Company", "mpv"),
        ("KM8J3CA42HU000001", 2017, "Hyundai", "Hyundai Motor Co", "mpv"),
        ("SAJWA0ES3DPS00001", 2013, "Jaguar", "Jaguar Land Rover Limited", "car"),
        ("YV1RS592862000001", 2006, "Volvo", "Volvo Car Corporation", "car"),
    ];
    for (vin, year, make, maker, kind) in rows {
        let r = d(vin);
        assert!(r.check_digit_valid, "{vin}");
        assert_eq!(r.model_year, Some(year), "{vin}: {}", r.model_year_note);
        assert!(r.makes.contains(&make), "{vin}: {:?}", r.makes);
        assert_eq!(r.manufacturer, Some(maker), "{vin}");
        assert_eq!(r.vehicle_type, vehicle_type(kind), "{vin}");
    }
}

/// Same vPIC run: a 2016 Kenworth (class 8), a 2011 F-550 chassis and a 1989 bus.
/// 49 CFR 565.15 exempts them from the position-7 rule, so both years must be offered.
#[test]
fn heavy_vehicles_are_ambiguous() {
    for (vin, year) in
        [("1XKYDP9XXGJ000001", 2016), ("1FDUF5HT4BEA00001", 2011), ("1M8GDM9AXKP042788", 1989)]
    {
        let r = d(vin);
        assert_eq!((r.model_year, r.model_year_status), (None, YearStatus::Ambiguous), "{vin}");
        assert_eq!(r.model_year_candidates.len(), 2, "{vin}");
        assert!(r.model_year_candidates.contains(&year), "{vin}");
    }
}

/// Cells read from the ISO 3780 WMI Country Code Distribution chart (2021-04-13),
/// chosen at range edges.
#[test]
fn countries_from_iso_chart() {
    let cells = "AH=South Africa;AJ=Ivory Coast;A1=Cyprus;A6=;BC=Ethiopia;BD=;B4=Libya;CM=Zambia;\
        E5=Russia;HA=China;J0=Japan;KH=Israel;KL=South Korea;KR=South Korea;KU=;K3=South Korea;K4=;\
        K5=Kyrgyzstan;L6=China;ME=India;MF=Indonesia;MR=Thailand;MT=;MX=Kazakhstan;M0=India;\
        N5=Iran;N6=;N8=Turkey;PL=Malaysia;P4=;P5=India;RK=Taiwan;RL=Vietnam;RW=Russia;R7=Hong Kong;R8=;\
        SM=United Kingdom;SN=Germany;SZ=Poland;S4=Iceland;S5=;TH=Switzerland;TP=Czech Republic;\
        TV=Hungary;TW=Portugal;T2=Portugal;T3=Serbia;UD=;UM=Denmark;UU=Romania;U5=Slovakia;VE=Austria;\
        VR=France;VS=Spain;VX=France;V8=Estonia;WV=Germany;XC=Bulgaria;XD=Russia;XL=Netherlands;\
        YE=Belgium;YK=Finland;YS=Sweden;Y2=Norway;Y8=Ukraine;Y9=;ZU=Italy;ZV=;Z3=Lithuania;1G=United States;\
        2T=Canada;25=Canada;26=;3X=Mexico;3Y=;39=Puerto Rico;4T=United States;5Y=United States;\
        6X=Australia;6Y=New Zealand;61=New Zealand;62=;7S=United States;8E=Argentina;8T=Peru;8U=;84=Costa Rica;\
        9E=Brazil;9G=Colombia;9V=Uruguay;9W=;93=Brazil";
    for cell in cells.split(';') {
        let (code, country) = cell.trim().split_once('=').unwrap();
        let place = country::find(&format!("{code}A")).unwrap();
        let got = place.country.filter(|_| !place.superseded).unwrap_or("");
        assert_eq!(got, country, "{code}");
    }
    assert!(["G", "0"].iter().all(|c| country::find(&format!("{c}AA")).is_none()));
}

/// Python: int(datetime(y, m, d, h, mi, s, tzinfo=utc).timestamp()).
#[test]
fn year_from_unix_boundaries() {
    for (secs, year) in [
        (0, 1970),
        (1_830_297_599, 2027), // 2027-12-31 23:59:59
        (1_830_297_600, 2028), // 2028-01-01
        (1_835_395_200, 2028), // 2028-02-29
        (1_861_833_600, 2028), // 2028-12-31
        (1_861_920_000, 2029), // 2029-01-01
        (4_133_894_400, 2100), // 2100-12-31, not a leap year
        (4_133_980_800, 2101), // 2101-01-01
    ] {
        assert_eq!(year_from_unix(secs), year, "{secs}");
    }
    assert_eq!(year_from_unix(u64::MAX), 9999);
}

/// 49 CFR 565.15(a): a 9 at position 3 means positions 12-14 complete the maker's
/// code. vPIC lists 1B9133 as Buell Motorcycle Co.
#[test]
fn low_volume_maker() {
    let r = d("1B9AA11A0WA133001");
    assert_eq!(r.manufacturer, Some("Buell Motorcycle Co."));
    assert_eq!(r.serial_number, "001");
    let r = d("1B9AA11A0WA000001");
    assert_eq!(r.manufacturer, None);
    assert!(r.notes[0].contains("1B9 + 000"));
}

#[test]
fn future_years_are_ruled_out() {
    // 'V' is 1997 or 2027: 2027 models are on sale in 2026. 'W' is 1998 or 2028.
    let mut vin: Vec<char> = "1HGCM82633A004352".chars().collect();
    vin[9] = 'V';
    assert_eq!(model_year(&vin, None, Some("United States"), Check::Passes, 2026).candidates, [1997, 2027]);
    vin[9] = 'W';
    assert_eq!(model_year(&vin, None, Some("United States"), Check::Passes, 2026).candidates, [1998]);
    assert_eq!(model_year(&vin, None, Some("United States"), Check::Passes, 2027).candidates, [1998, 2028]);
    // A clock that is unset or far behind must not rule out years that exist.
    vin[9] = 'S';
    assert_eq!(model_year(&vin, None, Some("United States"), Check::Passes, 1970).candidates, [1995, 2025]);
}

#[test]
fn input_cleanup() {
    for s in [
        "1hgcm82633a004352",
        " 1HG CM826 33A 004352\n",
        "1HG-CM82633-A-004352",
        "*1HGCM82633A004352*",
        "VIN: 1HGCM82633A004352",
        "vin#1HGCM82633A004352",
        "\u{feff}1HGCM82633A\u{a0}004352\u{200b}",
        "1HG\u{2013}CM82633A004352",
        "VIN number 1HGCM82633A004352",
        "VIN Number: 1HGCM82633A004352",
        "VIN no. 1HGCM82633A004352",
        "vin nr: 1HGCM82633A004352",
        "VIN #: 1HGCM82633A004352",
        "Vehicle Identification Number (VIN): 1HGCM82633A004352",
    ] {
        assert_eq!(d(s).vin, "1HGCM82633A004352", "{s:?}");
    }
}

#[test]
fn input_errors() {
    let e = |s: &str| decode(s, 2026).unwrap_err();
    for s in ["", "  - ", "VIN:"] {
        assert!(e(s).starts_with("Enter a 17-character VIN"), "{s:?}");
    }
    assert!(e("1HGCM82633A00435").contains("this has 16"));
    assert!(e("1HGCM82633A0043521").contains("this has 18"));
    assert!(e("1HGCM82633A0é4352").contains("Character 13 is 'é'"));
    assert!(e("1HGCM82633A\u{0}04352").contains("Character 12"));
    assert!(e("1HGCM82633AOO4352").contains("'O' at position 12, 'O' at position 13"));
    assert!(e("1HGCM82633AOO4352").contains("try 1HGCM82633A004352 (its check digit is correct)"));
    assert!(e("1HGCM82633A004352, 5YJSA1CN8DFP01234").contains("one VIN at a time"));
    for s in ["chassis 1HGCM82633A004352", "1HGCM82633A004352 (Honda)", "My VIN is 1hgcm-82633-a004352"] {
        assert!(e(s).contains("other text besides the VIN. Enter only the 17 characters 1HGCM82633A004352."), "{s}: {}", e(s));
    }
    // Three characters short: the label must not be counted as part of the VIN.
    assert!(e("VIN1HGCM82633A004").contains("this has 14"));
    assert!(e(&"1".repeat(MAX_INPUT_CHARS + 1)).contains("longer than 100"));
    assert!(e(&"é".repeat(MAX_INPUT_CHARS)).contains("Character 1 "));
    assert!(e(&"A".repeat(200_000)).contains("longer than 100"));
}

#[test]
fn no_year_code() {
    let r = d("WVWZZZ1JZ0W000001");
    assert_eq!(r.model_year_status, YearStatus::None);
    assert!(r.model_year_candidates.is_empty());
    assert!(report(&r).contains("Model year: not known"));
}

#[test]
fn table_is_well_formed() {
    let mut last = "";
    for line in WMI_TABLE.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 4, "{line}");
        assert!(f.iter().all(|x| !x.trim().is_empty()), "{line}");
        assert!(f[0].chars().all(|c| char_value(c).is_some()), "{line}");
        assert!(f[0].len() == 3 || f[0].len() == 6 && f[0].as_bytes()[2] == b'9', "{line}");
        assert!(f[1] == "-" || vehicle_type(f[1]).is_some(), "{line}");
        assert!(f[0] > last, "not sorted: {line}");
        last = f[0];
    }
    let count = WMI_TABLE.lines().filter(|l| !l.starts_with('#')).count();
    assert!((2000..2200).contains(&count), "the page and descriptor say about 2,100: {count}");
}

/// Wikipedia: the check digit is compulsory in North America and China.
#[test]
fn wrong_check_digit_is_a_typo_where_it_is_required() {
    for vin in ["1HGCM82643A004352", "LRW3E7EK7NC000001"] {
        let r = d(vin);
        assert!(!r.check_digit_valid, "{vin}");
        assert!(r.check_digit_note.contains("a character is probably wrong"), "{vin}");
        assert!(r.model_year_note.contains("a character may be mistyped"), "{vin}");
        assert_eq!(r.model_year, None, "{vin}");
    }
}

/// A digit at position 7 must not date a car from outside North America. The first four
/// VINs are the reviewer's. Real cars: Audi A3 type 8V, 2012-2020, and Volvo V60, "a 2013
/// Volvo V60 has YV1xxx7xxDxxxxxxx" (Wikipedia, "Vehicle identification number"). Check
/// digits by a separate Python script; Wikibooks' Audi page says European Audis have had
/// them since 2002. 3VWZZZ and 1C4BU0000 are North American codes on cars for Europe.
#[test]
fn position_7_digit_does_not_date_cars_for_other_markets() {
    for (vin, year) in [
        ("WAUZZZ8V6KA000001", 2019),
        ("WAUZZZ8K3DA123456", 2013),
        ("SHHFK2766CU012345", 2012),
        ("SAJAA0677DNS12345", 2013),
        ("YV1FW1758D1000001", 2013),
        ("WVGZZZ5N5DW000001", 2013),
        ("3VWZZZ1K9DM000001", 2013),
        ("1C4BU0000FPB12345", 2015),
    ] {
        let r = d(vin);
        assert!(r.check_digit_valid, "{vin}");
        assert_eq!((r.model_year, r.model_year_status), (None, YearStatus::Ambiguous), "{vin}");
        assert_eq!(r.model_year_candidates, [year, year - 30], "{vin}");
        assert!(r.model_year_note.contains("only on vehicles made for the US or Canada"), "{vin}");
    }
    // One possible year, and Volkswagen group VINs do have it at position 10.
    assert_eq!(d("WVWZZZ1K35W000001").model_year, Some(2005));
    // Acura is sold in North America only, so the rule holds (vPIC: 1993).
    assert_eq!(d("JH4KA7567PC000001").model_year, Some(1993));
}

/// Wikibooks, Mercedes-Benz page: outside North America positions 4-6 are the series and
/// position 10 the steering side. 205 is the 2014-2021 C-Class; code '1' would be 2001.
#[test]
fn european_mercedes_has_no_year() {
    for (vin, passes) in [("WDD2050061F123456", true), ("WDD2050041F123456", false)] {
        let r = d(vin);
        assert_eq!(r.check_digit_valid, passes, "{vin}");
        assert_eq!((r.model_year, r.model_year_status), (None, YearStatus::None), "{vin}");
        assert!(r.model_year_candidates.is_empty(), "{vin}");
        assert!(r.model_year_note.contains("steering side"), "{vin}");
    }
}

/// Wikipedia: outside North America "the 10th digit is usually 0", so it need not be a
/// year. Renault left the US in the 1980s and Citroen is not in NHTSA's records.
#[test]
fn passing_check_digit_alone_does_not_confirm_a_year() {
    for vin in ["VF1BM0B0053123456", "VF7SC5FW75W123456"] {
        let r = d(vin);
        assert!(r.check_digit_valid, "{vin}");
        assert_eq!((r.model_year, r.model_year_status), (None, YearStatus::Unconfirmed), "{vin}");
        assert!(r.model_year_note.contains("the check digit passes"), "{vin}");
    }
}

/// First model years: Rivian 2022 and Tesla 2008 (NHTSA vPIC has no VIN patterns for
/// earlier ones), Infiniti 1990 (Wikipedia).
#[test]
fn years_before_a_make_existed_are_ruled_out() {
    for vin in ["7FCTGAAA5AN000001", "5YJSA1CN65FP01234"] {
        let r = d(vin);
        assert!(r.check_digit_valid, "{vin}");
        assert_eq!((r.model_year, r.model_year_status), (None, YearStatus::None), "{vin}");
        assert!(r.model_year_candidates.is_empty(), "{vin}");
        assert!(r.model_year_note.contains("first model year was"), "{vin}");
    }
    assert_eq!(d("7FCTGAAA8NN000001").model_year, Some(2022));
    assert_eq!(d("7FCTGAAA8NN000001").model_year_status, YearStatus::Certain);
    assert_eq!(d("JNKCP11A4GT000001").model_year_candidates, [2016]);
}

/// 49 CFR 565.15, note to Table VII: a letter at position 7 of a car means 2010-2039, so
/// 1998 contradicts it.
#[test]
fn year_that_contradicts_position_7_is_not_certain() {
    assert_eq!(d("1HGCM8268WA004352").model_year_status, YearStatus::Certain);
    let r = d("1HGCM8A2XWA004352");
    assert_eq!((r.model_year, r.model_year_status), (Some(1998), YearStatus::Likely));
    assert!(r.model_year_note.contains("doesn't match it"));
}

/// NHTSA vPIC DecodeVINValuesBatch, run 2026-12-22: the one make it gives for each VIN.
/// (vPIC returns "Dodge" for a 2012 Ram 1500, whose brand was already Ram: both are shown.)
#[test]
fn make_matches_nhtsa_vpic() {
    let rows = "1C4RJFAG8FC Jeep;1C4RDJAG5FC Dodge;1C6RR7LT0FS Ram;1C6HJTAG1LL Jeep;3C6UR5DL5FG Ram;\
        3C6TRVAG7FE Ram;3C7WRTCL2FG Ram;2C4RC1BG4FR Chrysler;2C4RVABG7CR Volkswagen;2C3CDXBG4FH Dodge;\
        3C3CFFBR8FT Fiat;1C3CCCAB3FN Chrysler;1C3CDFBBXFD Dodge;3C4NJDBB4JT Jeep;ZACCJABT1FP Jeep;\
        ZACNDFANXPP Dodge;ZFBCFXBT0GP Fiat;1C4GP64L45B Chrysler;1C3EL56R82N Chrysler;3C4FY48B32T Chrysler;\
        1HTMMAAN95H International;1HVBBAAN35H International|IC Bus;4DRBUAAN1CA IC Bus;JB4FJ43E2KU Dodge;\
        JC1NFAEK4H0 Fiat;W06VR54R1WR Cadillac;W08AR671785 Saturn;KMUHBDSB2MU Genesis;1G5CT18B9F8 GMC;\
        2CKDL33F196 Pontiac;SJKCH5CR0HA Infiniti;3PCAJ5M31KF Infiniti;7MMVABAL5PN Mazda;JTEBU5JR6D5 Toyota;\
        WD4PE7CC2E5 Mercedes-Benz;3N1AB7AP7EY Nissan;1N6AD0ER3DN Nissan;1C6RD7LT8CS Ram|Dodge;\
        U5YPC81D0FL Kia";
    for row in rows.split(';') {
        let (vin, makes) = row.trim().split_once(' ').unwrap();
        let vin = format!("{vin}000001");
        let r = d(&vin);
        assert!(r.check_digit_valid, "{vin}");
        assert_eq!(r.makes.join("|"), makes, "{vin}");
    }
}

/// The reviewer's inputs. 1C4 was a Chrysler-brand code up to 2005 (Wikibooks, Chrysler
/// page). International built the Caterpillar CT and Chevrolet Silverado MD under 1HT:
/// vPIC gives CATERPILLAR for 1HTJGTKT and GM for 1HTKHPVK. Renault sold the Eagle
/// Medallion as VF1 in 1988-1989 only.
#[test]
fn makes_are_limited_to_the_code_and_year() {
    assert_eq!(d("1C4AA1A195A123456").makes, ["Chrysler"]);
    assert_eq!(d("1HTJGTKT6DJ000001").makes, ["International", "Caterpillar"]);
    assert_eq!(d("1HTKHPVK6KH000001").makes, ["International", "Chevrolet"]);
    assert_eq!(d("VF1BM0B0053123456").makes, ["Renault"]);
}

/// Wikibooks, "Vehicle Identification Numbers (VIN codes)/World Manufacturer Identifier
/// (WMI)": who built the vehicles, where NHTSA lists the importer or another filer.
#[test]
fn manufacturer_is_the_builder() {
    let rows = [
        ("U5Y", "Kia Slovakia"),
        ("5NP", "Hyundai Motor Manufacturing Alabama"),
        ("YS3", "Saab Automobile AB"),
        ("WV1", "Volkswagen AG"),
        ("WV2", "Volkswagen AG"),
        ("19X", "Honda Manufacturing of Indiana"),
        ("5FN", "Honda Manufacturing of Alabama"),
        ("4S3", "Subaru of Indiana"),
        ("4S2", "Subaru-Isuzu Automotive"),
        ("5TE", "New United Motor Manufacturing"),
        ("JS2", "Suzuki Motor Corporation"),
        ("JB3", "Mitsubishi Motors Corporation"),
        ("KL1", "GM Korea"),
        ("KL5", "GM Korea"),
        ("SB1", "Toyota Motor Manufacturing (UK)"),
        ("TRU", "Audi Hungaria"),
        ("ZDC", "Honda Italia"),
        ("RFD", "Tai Ling"),
        ("MLC", "Thai Suzuki"),
    ];
    for (code, builder) in rows {
        let name = find_maker(code).unwrap().name;
        assert!(name.starts_with(builder) || name.contains(&format!("formerly {builder}")), "{code}: {name}");
    }
    assert_eq!(d("5NPAA1A175A123456").manufacturer, Some("Hyundai Motor Manufacturing Alabama LLC (HMMA)"));
}

/// No row outside North America may name a US sales company, and no name may contradict
/// the country of its code.
#[test]
fn table_names_fit_their_country() {
    let places = ["Philippines", "Vietnam", "Australia", "Thailand", "Indonesia", "India", "Taiwan",
        "Hong Kong", "Kazakhstan", "South Africa", "Turkey", "Brazil", "Argentina", "Malaysia"];
    for line in WMI_TABLE.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let place = country::find(f[0]).unwrap();
        let country = place.country.unwrap_or_else(|| panic!("no country: {line}"));
        if !is_north_american(Some(country)) {
            for us in ["of America", "North America", "(America)", "FCA US", "USA", "General Motors LLC"] {
                assert!(!f[3].contains(us), "{line}");
            }
            let named = f[3].split(|c: char| !c.is_alphabetic() && c != ' ');
            for p in named.flat_map(|n| places.iter().filter(move |p| n.split(' ').any(|w| w == **p))) {
                assert_eq!(country, *p, "{line}");
            }
        }
        for m in f[2].split('|') {
            let year = |y: &str| y.parse::<u16>().is_ok_and(|y| (1980..=2039).contains(&y));
            let ok = m.split_once('@').is_none_or(|(_, y)| y.split_once('-').is_some_and(|(a, b)| year(a) && year(b) && a <= b));
            assert!(ok && m.matches('(').count() == m.matches(')').count(), "{line}");
            assert!(!["Ltd", "Limited", "LLC", "Inc"].iter().any(|w| m.starts_with(w)), "{line}");
        }
    }
}

/// Codes the 2021 chart leaves spare: Wikipedia, "Vehicle identification number", revision
/// of 2020-05-20 ("PA-PE Philippines", "DA-DE Egypt", "Y6-Y0 Ukraine"). Wikibooks lists
/// PE1 Ford Philippines, DDY Geyushi (Egypt), Y9H LAZ (Ukraine), RP8 Piaggio Vietnam, and LM1 and LPR as former
/// codes of makers in Taiwan.
#[test]
fn countries_from_the_earlier_allocation() {
    for (code, country) in [
        ("PE1", "Philippines"),
        ("PE3", "Philippines"),
        ("PD1", "Philippines"),
        ("DDY", "Egypt"),
        ("Y9H", "Ukraine"),
        ("RP8", "Vietnam"),
        ("6ZZ", "Australia"),
        ("LM1", "Taiwan"),
        ("LPR", "Taiwan"),
        ("R8C", "Hong Kong"),
    ] {
        assert_eq!(country::find(code).unwrap().country, Some(country), "{code}");
    }
    let r = d("PE1AA1A195A123456");
    assert_eq!((r.country, r.region), (Some("Philippines"), Some("Asia")));
    assert!(r.notes.iter().any(|n| n.contains("PE is not in the current ISO 3780 chart")), "{:?}", r.notes);
    // Never allocated: still no country.
    assert_eq!(country::find("SSS").map(|p| p.country), Some(Some("Germany")));
    assert_eq!(country::find("S5A").unwrap().country, None);
}
