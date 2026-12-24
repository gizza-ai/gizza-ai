//! Element symbols and names (IUPAC), and other names people type.

/// Symbol and name; the element with atomic number 1 comes first.
pub const ELEMENTS: [(&str, &str); 118] = [
    ("H", "hydrogen"), ("He", "helium"), ("Li", "lithium"), ("Be", "beryllium"),
    ("B", "boron"), ("C", "carbon"), ("N", "nitrogen"), ("O", "oxygen"),
    ("F", "fluorine"), ("Ne", "neon"), ("Na", "sodium"), ("Mg", "magnesium"),
    ("Al", "aluminum"), ("Si", "silicon"), ("P", "phosphorus"), ("S", "sulfur"),
    ("Cl", "chlorine"), ("Ar", "argon"), ("K", "potassium"), ("Ca", "calcium"),
    ("Sc", "scandium"), ("Ti", "titanium"), ("V", "vanadium"), ("Cr", "chromium"),
    ("Mn", "manganese"), ("Fe", "iron"), ("Co", "cobalt"), ("Ni", "nickel"),
    ("Cu", "copper"), ("Zn", "zinc"), ("Ga", "gallium"), ("Ge", "germanium"),
    ("As", "arsenic"), ("Se", "selenium"), ("Br", "bromine"), ("Kr", "krypton"),
    ("Rb", "rubidium"), ("Sr", "strontium"), ("Y", "yttrium"), ("Zr", "zirconium"),
    ("Nb", "niobium"), ("Mo", "molybdenum"), ("Tc", "technetium"), ("Ru", "ruthenium"),
    ("Rh", "rhodium"), ("Pd", "palladium"), ("Ag", "silver"), ("Cd", "cadmium"),
    ("In", "indium"), ("Sn", "tin"), ("Sb", "antimony"), ("Te", "tellurium"),
    ("I", "iodine"), ("Xe", "xenon"), ("Cs", "cesium"), ("Ba", "barium"),
    ("La", "lanthanum"), ("Ce", "cerium"), ("Pr", "praseodymium"), ("Nd", "neodymium"),
    ("Pm", "promethium"), ("Sm", "samarium"), ("Eu", "europium"), ("Gd", "gadolinium"),
    ("Tb", "terbium"), ("Dy", "dysprosium"), ("Ho", "holmium"), ("Er", "erbium"),
    ("Tm", "thulium"), ("Yb", "ytterbium"), ("Lu", "lutetium"), ("Hf", "hafnium"),
    ("Ta", "tantalum"), ("W", "tungsten"), ("Re", "rhenium"), ("Os", "osmium"),
    ("Ir", "iridium"), ("Pt", "platinum"), ("Au", "gold"), ("Hg", "mercury"),
    ("Tl", "thallium"), ("Pb", "lead"), ("Bi", "bismuth"), ("Po", "polonium"),
    ("At", "astatine"), ("Rn", "radon"), ("Fr", "francium"), ("Ra", "radium"),
    ("Ac", "actinium"), ("Th", "thorium"), ("Pa", "protactinium"), ("U", "uranium"),
    ("Np", "neptunium"), ("Pu", "plutonium"), ("Am", "americium"), ("Cm", "curium"),
    ("Bk", "berkelium"), ("Cf", "californium"), ("Es", "einsteinium"), ("Fm", "fermium"),
    ("Md", "mendelevium"), ("No", "nobelium"), ("Lr", "lawrencium"), ("Rf", "rutherfordium"),
    ("Db", "dubnium"), ("Sg", "seaborgium"), ("Bh", "bohrium"), ("Hs", "hassium"),
    ("Mt", "meitnerium"), ("Ds", "darmstadtium"), ("Rg", "roentgenium"), ("Cn", "copernicium"),
    ("Nh", "nihonium"), ("Fl", "flerovium"), ("Mc", "moscovium"), ("Lv", "livermorium"),
    ("Ts", "tennessine"), ("Og", "oganesson"),
];

/// Other spellings and names, with the atomic number.
pub const ALIASES: [(&str, u8); 18] = [
    ("aluminium", 13), ("sulphur", 16), ("caesium", 55), ("wolfram", 74),
    // Latin names behind the symbols
    ("natrium", 11), ("kalium", 19), ("ferrum", 26), ("cuprum", 29), ("argentum", 47),
    ("stannum", 50), ("stibium", 51), ("aurum", 79), ("hydrargyrum", 80), ("plumbum", 82),
    ("d", 1), ("t", 1), ("deuterium", 1), ("tritium", 1),
];

/// Names of ions of one atom, with the atomic number and the charge.
pub const IONS: [(&str, u8, i32); 30] = [
    ("hydride", 1, -1), ("nitride", 7, -3), ("oxide", 8, -2), ("fluoride", 9, -1), ("phosphide", 15, -3),
    ("sulfide", 16, -2), ("sulphide", 16, -2), ("chloride", 17, -1), ("arsenide", 33, -3), ("selenide", 34, -2),
    ("bromide", 35, -1), ("telluride", 52, -2), ("iodide", 53, -1), ("astatide", 85, -1), ("auride", 79, -1),
    // Older names of positive ions
    ("ferrous", 26, 2), ("ferric", 26, 3), ("cuprous", 29, 1), ("cupric", 29, 2), ("stannous", 50, 2),
    ("stannic", 50, 4), ("plumbous", 82, 2), ("plumbic", 82, 4), ("chromous", 24, 2), ("chromic", 24, 3),
    ("aurous", 79, 1), ("auric", 79, 3), ("cobaltous", 27, 2), ("cobaltic", 27, 3), ("mercuric", 80, 2),
];
