use super::*;

/// `cost=60 price=100`, with `;` between fields if a value has spaces.
fn run(text: &str) -> Result<Output, String> {
    let mut i = Input::default();
    for part in text.split(if text.contains(';') { ';' } else { ' ' }).filter(|p| !p.trim().is_empty()) {
        let (name, value) = part.trim_start().split_once('=').unwrap();
        match name {
            "cost" => i.cost = value.into(),
            "price" => i.price = value.into(),
            "profit" => i.profit = value.into(),
            "margin" => i.margin = value.into(),
            "markup" => i.markup = value.into(),
            "tax" => i.tax_rate = value.into(),
            "incl" => i.price_includes_tax = value == "true",
            "discount" => i.discount = value.into(),
            "decimals" => i.decimals = value,
            _ => panic!("{name}"),
        }
    }
    calculate(&i)
}

fn text(s: &Option<Shown>) -> &str {
    s.as_ref().map_or("none", |s| &s.text)
}

/// cost price profit margin markup
fn all(s: &Sale) -> String {
    [&s.cost, &s.price, &s.profit, &s.margin, &s.markup].map(text).join(" ")
}

#[track_caller]
fn check(input: &str, expected: &str) -> Output {
    let o = run(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    assert_eq!(all(&o.sale), expected, "{input}");
    o
}

#[track_caller]
fn fails(input: &str, message: &str) {
    let e = run(input).err().unwrap_or_else(|| panic!("{input} was accepted"));
    assert!(e.contains(message), "{input}: {e}");
}

#[track_caller]
fn notes(input: &str, message: &str) -> Output {
    let o = run(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    assert!(o.notes.iter().any(|n| n.contains(message)), "{input}: {:?}", o.notes);
    o
}

// Source: calculatorsoup.com, margin calculator, the six examples (read 2027-01-01). The
// page gives the input and the margin; the other values follow from the definitions.
#[test]
fn calculatorsoup_margin_examples() {
    check("profit=30 price=150", "120.00 150.00 30.00 20 25");
    check("profit=25 cost=100", "100.00 125.00 25.00 20 25");
    assert_eq!(text(&run("profit=125 markup=43").unwrap().sale.margin), "30.07");
    check("cost=80 price=100", "80.00 100.00 20.00 20 25");
    assert_eq!(text(&run("cost=80 markup=50").unwrap().sale.margin), "33.33");
    assert_eq!(text(&run("price=125 markup=25").unwrap().sale.margin), "20");
}

// Source: sage.com/en-gb/blog/margin-calculator, examples in pounds (read 2027-01-01).
#[test]
fn sage_examples() {
    check("cost=£60 price=£100", "60.00 100.00 40.00 40 66.67");
    assert_eq!(text(&run("cost=150 margin=25%").unwrap().sale.price), "200.00");
    assert_eq!(text(&run("price=500 margin=30%").unwrap().sale.cost), "350.00");
    assert_eq!(text(&run("cost=10 markup=60%").unwrap().sale.price), "16.00");
    assert_eq!(text(&run("cost=10 margin=60%").unwrap().sale.price), "25.00");
    assert_eq!(text(&run("cost=25 price=100").unwrap().sale.margin), "75");
    assert_eq!(text(&run("margin=60%").unwrap().sale.markup), "150");
}

// Source: Wikipedia, "Gross margin" (read 2027-01-01). It writes 66.7% and 67%.
#[test]
fn wikipedia_examples() {
    check("cost=100 price=200", "100.00 200.00 100.00 50 100");
    check("cost=204 price=340", "204.00 340.00 136.00 40 66.67");
    assert_eq!(text(&run("cost=100 margin=40").unwrap().sale.price), "166.67");
    assert_eq!(text(&run("markup=100").unwrap().sale.margin), "50");
    assert_eq!(text(&run("margin=50").unwrap().sale.markup), "100");
    assert_eq!(text(&run("margin=40").unwrap().sale.markup), "66.67");
}

// Source: omnicalculator.com/business/markup, examples and questions (read 2027-01-01).
#[test]
fn omni_examples() {
    check("cost=40 price=50", "40.00 50.00 10.00 20 25");
    assert_eq!(text(&run("cost=50 markup=40%").unwrap().sale.profit), "20.00");
}

// Source: the values that were given with the order for this tool.
#[test]
fn ordered_values() {
    assert_eq!(text(&run("markup=50").unwrap().sale.margin), "33.33");
    check("cost=75 margin=40", "75.00 125.00 50.00 40 66.67");
    check("cost=80 markup=25", "80.00 100.00 20.00 20 25");
    check("cost=80 margin=25", "80.00 106.67 26.67 25 33.33");
    let o = check("cost=60 price=100 discount=20", "60.00 100.00 40.00 40 66.67");
    assert_eq!(all(o.discounted.as_ref().unwrap()), "60.00 80.00 20.00 25 33.33");
    assert_eq!(text(&o.zero_profit_discount), "40");
}

// Python 3 fractions.Fraction and decimal with ROUND_HALF_UP:
// 119.99/1.19 = 100.831932…, minus 60 = 40.831932…, /100.831932 = 40.4950…%, /60 = 68.0532…%
// 0.9 × 100.831932 = 90.748739…, tax 17.242260…, 107.991
#[test]
fn tax() {
    let o = check("cost=60 price=119.99 tax=19 incl=true discount=10", "60.00 100.83 40.83 40.5 68.05");
    assert_eq!((text(&o.sale.tax), text(&o.sale.price_with_tax)), ("19.16", "119.99"));
    assert!(o.summary.ends_with("After 10% off: price without tax ≈ 90.75, price with tax ≈ 107.99, margin ≈ 33.88%, markup ≈ 51.25%"), "{}", o.summary);
    let d = o.discounted.unwrap();
    assert_eq!((text(&d.price), text(&d.tax), text(&d.price_with_tax)), ("90.75", "17.24", "107.99"));
    assert_eq!(o.formulas[0], "Price without tax = price with tax ÷ (1 + tax rate) = 119.99 ÷ (1 + 19%) ≈ 100.83");

    // Margin is on the price without tax: 120 with 20% tax is 100.
    check("cost=60 price=120 tax=20% incl=true", "60.00 100.00 40.00 40 66.67");
    let o = notes("cost=60 price=100 tax=20%", "read as the price without tax");
    assert_eq!((text(&o.sale.price), text(&o.sale.price_with_tax)), ("100.00", "120.00"));
    let o = notes("cost=75 margin=40 tax=20 incl=true", "price_includes_tax was not used");
    assert_eq!(text(&o.sale.price_with_tax), "150.00");
    fails("cost=60 price=120 incl=true", "tax_rate is empty");
    notes("margin=40 tax=20", "tax_rate was not used");
    fails("cost=60 price=120 tax=-5", "negative");
    fails("cost=60 price=120 tax=1001", "more than 1000%");
}

// 1 − (1 − 0.4) ÷ (1 − 0.2) = 0.25
#[test]
fn discount_without_amounts() {
    let o = run("margin=40 discount=20%").unwrap();
    assert_eq!(all(&o.sale), "none none none 40 66.67");
    assert_eq!(all(&o.discounted.unwrap()), "none none none 25 33.33");
    fails("margin=40 discount=101", "more than 100%");
    fails("margin=40 discount=-20%", "Write 20% for 20% off");
    fails("cost=60 price=100 discount=$20", "enter the lower price as price");
    assert!(run("margin=40 discount=20%off").is_ok() && run("margin=40;discount=20% OFF").is_ok());
    notes("cost=60 price=100 discount=50", "below the cost, so you sell at a loss");
    assert!(notes("cost=60 price=100 discount=100", "the price is 0, so there is no margin").discounted.unwrap().margin.is_none());
}

#[test]
fn losses_and_zero() {
    notes("cost=100 price=80", "this is a loss");
    check("cost=100 price=80", "100.00 80.00 -20.00 -25 -20");
    check("cost=100 profit=-20", "100.00 80.00 -20.00 -25 -20");
    check("cost=100 profit=(20)", "100.00 80.00 -20.00 -25 -20");
    check("cost=100 margin=-25%", "100.00 80.00 -20.00 -25 -20");
    check("price=80 markup=−20%", "100.00 80.00 -20.00 -25 -20");
    check("profit=-20 margin=-25", "100.00 80.00 -20.00 -25 -20");
    check("cost=5 price=5", "5.00 5.00 0.00 0 0");
    notes("cost=5 markup=0", "no profit");
    notes("cost=0 price=5", "no markup");
    check("cost=0 price=5", "0.00 5.00 5.00 100 none");
    check("price=5 margin=100", "0.00 5.00 5.00 100 none");
    check("profit=5 margin=100", "0.00 5.00 5.00 100 none");
    notes("cost=5 price=0", "no margin");
    check("cost=5 markup=-100", "5.00 0.00 -5.00 none -100");
    check("profit=-5 markup=-100", "5.00 0.00 -5.00 none -100");
    check("markup=-100", "none none none none -100");
}

#[test]
fn impossible() {
    for m in ["100", "100%", "120"] {
        fails(&format!("cost=60 margin={m}"), "100% or more is impossible with a cost above zero");
        fails(&format!("margin={m}"), "100% or more is impossible");
    }
    fails("price=60 margin=101", "100% or more is impossible");
    fails("profit=60 margin=101", "100% or more is impossible");
    fails("cost=60 markup=-101", "below -100% is impossible");
    fails("price=60 markup=-100", "price of 0");
    fails("price=60 profit=61", "more than the price");
    fails("cost=60 profit=-61", "more than the cost");
    fails("cost=-60 price=10", "cost is negative");
    fails("cost=60 price=-10", "price is negative");
    fails("cost=0 price=0", "both 0");
    fails("cost=0 markup=50", "With a cost of 0");
    fails("price=0 margin=50", "With a price of 0");
    fails("profit=0 margin=50", "any amount");
    fails("profit=10 markup=0", "any amount");
    fails("profit=10 margin=-20", "both be positive");
}

#[test]
fn number_of_values() {
    fails("", "Enter two of cost");
    fails("cost=60", "Only the cost is filled in");
    // More than two are accepted only if they agree, in the decimals that were entered.
    let o = notes("cost=75 price=125 profit=50 margin=40% markup=66.67%", "calculated from the cost and the price. The other values (profit, margin, markup) fit it");
    assert_eq!((all(&o.sale).as_str(), o.inputs.len()), ("75.00 125.00 50.00 40 66.67", 5));
    notes("margin=40 markup=66.7", "calculated from the margin. The other value (markup) fits");
    notes("cost=60 price=100 markup=67", "The other value (markup) fits");
    fails("margin=40 markup=50", "From the margin follows a markup of about 66.67%, not 50%");
    fails("cost=60 price=100 margin=35", "From the cost and the price follows a margin of 40%, not 35%");
    fails("cost=60 price=100 markup=66.66", "a markup of about 66.67%, not 66.66%");
    fails("cost=60 price=100 profit=41", "a profit of 40.00, not 41.00");
    fails("cost=60 price=0 margin=35", "no margin, not 35%");
    fails("cost=$60 price=$100 profit=€40", "Convert one of them");
    fails("cost=60 price=100 decimals=7", "from 0 to 6");
}

/// Inputs that a person could mean in two ways. Listed in the notes of the factory.
#[test]
fn ambiguous_input() {
    for field in ["margin", "markup", "tax", "discount"] {
        fails(&format!("cost=60 {}{field}=0.4", if field.starts_with('m') { "" } else { "price=100 " }), "can mean 40% or 0.4%");
    }
    fails("cost=60 margin=0,4", "can mean 40% or 0.4%");
    fails("cost=60 margin=.4", "can mean 40% or 0.4%");
    assert_eq!(text(&run("margin=0.4%").unwrap().sale.margin), "0.4");
    fails("cost=1.500 price=2000", "can mean 1500 or 1.5. Write 1500 without the point, or write 1.5000");
    assert_eq!(text(&run("cost=1.5000 price=2").unwrap().sale.cost), "1.50");
    let o = notes("cost=1,500 price=2000", "with the comma between thousands. If you mean 1.5");
    assert_eq!(text(&o.sale.cost), "1500.00");
    check("cost=1.200,50 price=$2,401.00", "1200.50 2401.00 1200.50 50 100");
    assert!(notes("cost=12,50 price=25", "comma as the decimal mark").sale.cost.unwrap().text == "12.50");
    fails("cost=2000,000 price=25", "comma in the cost");
    fails("cost=1,2345 price=25", "comma in the cost");
    fails("cost=60 markup=1,500%", "can mean 1500% or 1.5%");
    notes("cost=60 markup=12.500%", "read as 12.500%, with the point");
    notes("margin=33,333%", "read as 33.333%");
    notes("cost=60 markup=2", "2 times the cost is a markup of 100%");
    notes("cost=60 markup=2.5", "2.5 times the cost is a markup of 150%");
    notes("margin=1", "1%, not as 100%");
    notes("cost=60 price=100 tax=1.2", "the rate is 20%");
    fails("cost=60 markup=2.5x", "is a factor");
    notes("cost=60 100;price=70 000", "read as one amount, 60100");
    notes("cost=75 margin=40", "With a markup of 40%, the price would be 105.00.");
    notes("cost=80 markup=25", "With a margin of 25%, the price would be about 106.67.");
    notes("price=100 margin=40", "With a markup of 40%, the cost would be about 71.43.");
    notes("price=100 markup=25", "With a margin of 25%, the cost would be 75.00.");
    assert!(run("cost=60 markup=150").unwrap().notes.is_empty());
}

#[test]
fn ways_to_write_amounts() {
    for cost in ["60", "$60", "$ 60", "60 €", "60€", "USD 60", "60 usd", "US$60", "60,00", "+60", "£60.00", "60 zł", "kr 60", "Rs. 60", "$60 USD", "6e1", "60.", "\u{a0}60\u{200b}", "60 euros", "CHF 60"] {
        let o = run(&format!("cost={cost};price=100")).unwrap_or_else(|e| panic!("{cost}: {e}"));
        assert_eq!(all(&o.sale), "60.00 100.00 40.00 40 66.67", "{cost}");
    }
    for profit in ["-$20", "$-20", "$ -20", "−20", "(20)", "($20)", "$(20)", "-20 €", "- 20"] {
        let o = run(&format!("cost=100;profit={profit}")).unwrap_or_else(|e| panic!("{profit}: {e}"));
        assert_eq!(text(&o.sale.profit), "-20.00", "{profit}");
    }
    for bad in ["sixty", "about 60", "60 each", "60/2", "60+5", "60; 100", "60\n100", "60\t100", "Cost\n60", "60 100 5", "--60", "(-60)", "$", "-", "60 (net)", "1,2,3", "ü60", "60ü", "é", "€60 $", "$60 €"] {
        let i = Input { cost: bad.into(), price: "100".into(), ..Default::default() };
        let e = calculate(&i).err().unwrap_or_else(|| panic!("{bad} was accepted"));
        assert!(e.contains("The cost \""), "{bad}: {e}");
    }
    fails("cost=1.2k price=100", "such as 1200 for 1.2k");
    fails("cost=60¢ price=100", "0.60 for 60 cents");
    fails("cost=60;price=120 incl. VAT", "set price_includes_tax");
    fails("cost=25% price=100", "is a percentage");
    fails("cost=$60 price=€100", "Convert one of them");
    fails("cost=$60 markup=€5", "Write an amount of money in profit");
    assert!(run("cost=$60 price=CAD100").is_ok());
    fails("cost=1000000000001 price=1", "too large");
    fails("cost=0.0000000000000001 price=1", "more than 15 decimals");
    fails(&format!("cost={} price=1", "9".repeat(61)), "longer than 60");
    fails("cost=1e400 price=1", "too large");
    fails("cost=1e500 price=1", "could not be read");
}

#[test]
fn ways_to_write_percentages() {
    for margin in ["40", "40%", "40 %", "%40", "40 percent", "40pct", "+40%", "40.0", "40,0%", "40％", "4e1"] {
        let o = run(&format!("cost=75;margin={margin}")).unwrap_or_else(|e| panic!("{margin}: {e}"));
        assert_eq!(text(&o.sale.price), "125.00", "{margin}");
    }
    // 33 1/3% margin is exactly a 50% markup.
    for margin in ["33 1/3%", "33 1/3", "33⅓%", "33 ⅓ %"] {
        let o = run(&format!("margin={margin};")).unwrap_or_else(|e| panic!("{margin}: {e}"));
        assert_eq!(o.sale.markup, Some(Shown { text: "50".into(), exact: true }), "{margin}");
    }
    for bad in ["forty", "40 50", "40% 50%", "net 40%", "40 % net", "1/3", "40‰", "33 4/3%", "33 1/0%", "40%%", "--40", "é%", "%", "40-50"] {
        let e = run(&format!("cost=75;margin={bad}")).err().unwrap_or_else(|| panic!("{bad} was accepted"));
        assert!(e.contains("The margin \""), "{bad}: {e}");
    }
    fails("markup=1000001", "beyond 1,000,000%");
}

#[test]
fn rounding() {
    // Exact decimals: 0.3 − 0.1 is 0.2, and 1.005 is a half.
    check("cost=0.1 price=0.3", "0.10 0.30 0.20 66.67 200");
    assert_eq!(text(&run("cost=1.0050 markup=0 decimals=2").unwrap().sale.price), "1.01");
    // 99.9999% is not 100%; small amounts keep two digits.
    check("cost=1 price=1000000", "1.00 1000000.00 999999.00 99.9999 99999900");
    check("cost=0.01 markup=10", "0.01 0.011 0.001 9.09 10");
    check("cost=0.0125 margin=40", "0.0125 0.0208 0.0083 40 66.67");
    check("cost=100 markup=33.3333", "100.00 133.33 33.33 25 33.3333");
    check("cost=1000 margin=33 decimals=0", "1000 1493 493 33 49.25");
    // 0.0125 is shown in full although it was entered with fewer decimals asked for.
    check("cost=0.0125 margin=40 decimals=2", "0.0125 0.02 0.01 40 66.67");
    // 1 × 0.665 = 0.665 and 0.335 both round up.
    notes("price=1 margin=33.5", "sums can differ");
    let o = run("cost=80 margin=25").unwrap();
    assert!(o.report().contains("Selling price ≈ 106.67") && !o.report().contains("sums can differ"));
}

#[test]
fn report() {
    let expected = "Price = 125.00, profit = 50.00, markup ≈ 66.67%\n\n\
        Cost = 75.00\nSelling price = 125.00\nProfit = 50.00\nMargin = 40% of the price\nMarkup ≈ 66.67% of the cost\n\n\
        Formulas:\n\
        Price = cost ÷ (1 − margin) = 75.00 ÷ (1 − 40%) = 125.00\n\
        Profit = price − cost = 125.00 − 75.00 = 50.00\n\
        Margin = (price − cost) ÷ price = 50.00 ÷ 125.00 = 40%\n\
        Markup = (price − cost) ÷ cost = 50.00 ÷ 75.00 ≈ 66.67%\n\n\
        How the input was read:\ncost: $75  →  75.00\nmargin: 40%  →  40% of the price without tax\n\n\
        Notes:\n40% is a margin here. With a markup of 40%, the price would be 105.00.";
    assert_eq!(run("cost=$75 margin=40%").unwrap().report(), expected);
}
