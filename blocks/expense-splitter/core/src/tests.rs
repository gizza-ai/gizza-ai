use super::*;

fn ok(text: &str) -> Split {
    split(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn err(text: &str, part: &str) {
    match split(text) {
        Ok(s) => panic!("{text} was accepted:\n{}", s.report()),
        Err(e) => assert!(e.contains(part), "{text}\n  gave: {e}\n  not:  {part}"),
    }
}

fn balances(s: &Split) -> Vec<(&str, i64)> {
    s.people.iter().map(|p| (p.name.as_str(), p.balance())).collect()
}

fn has_note(text: &str, part: &str) -> Split {
    let s = ok(text);
    assert!(s.notes.iter().any(|n| n.contains(part)), "{text}: {:?} has no {part}", s.notes);
    s
}

// Source: the sure values of the task, checked by hand: 120 / 3 = 40 each.
#[test]
fn sure_value_three_people() {
    let s = ok("Ann paid 90\nBob paid 30\nCy paid 0");
    assert_eq!(balances(&s), [("Ann", 5000), ("Bob", -1000), ("Cy", -4000)]);
    assert_eq!((s.answer("; "), s.total), ("Cy pays Ann 40.00; Bob pays Ann 10.00".into(), 12000));
}

// Source: the sure values of the task. Ann 100 − 25 − 7, Bob 60 − 25 − 30, Cy 21 − 25 − 30 − 7, Dee −25 − 7.
#[test]
fn sure_value_four_people() {
    let s = ok("Ann paid 100\nBob paid 60 for Bob and Cy\nCy paid 21 for Ann, Cy, Dee");
    assert_eq!(balances(&s), [("Ann", 6800), ("Bob", 500), ("Cy", -4100), ("Dee", -3200)]);
    assert_eq!(s.answer("; "), "Cy pays Ann 41.00; Dee pays Ann 27.00; Dee pays Bob 5.00");
    assert_eq!(s.total, 18100);
}

// Source: the sure values of the task: 100 = 33.34 + 33.33 + 33.33.
#[test]
fn sure_value_extra_cent() {
    let s = has_note("Ann paid 100 for Bob, Ann, Cy", "1 cost does not divide evenly");
    assert_eq!(s.costs[0].shares, [(1, 3334), (0, 3333), (2, 3333)]);
    assert!(s.report().contains("Line 1: Ann paid 100.00, shared by Bob, Ann, Cy: 33.34 for Bob, 33.33 for each other person"));
}

// Source: kb.splitwise.com, "What is simplify debts": Anna owes Bob $20 and Bob owes Charlie $20,
// so Anna pays Charlie $20 and Bob is even.
#[test]
fn published_simplify_debts() {
    for text in ["Bob gave Anna $20\nCharlie gave Bob $20", "Bob paid $20 for Anna\nCharlie paid $20 for Bob\nAnna paid 0"] {
        let s = ok(text);
        assert_eq!(s.answer("; "), "Anna pays Charlie $20.00");
        assert_eq!(s.people.iter().find(|p| p.name == "Bob").map(Person::balance), Some(0));
    }
}

// Source: state/scratch/expense_ref.py, Python fractions, random.seed(20270102): 200 groups with
// paid, share and balance in cents, and the payments.
#[test]
fn python_reference() {
    let mut count = 0;
    for case in include_str!("python_cases.txt").lines() {
        let parts: Vec<&str> = case.split('|').collect();
        let s = ok(&parts[0].replace(';', "\n"));
        let people: Vec<String> = s.people.iter().map(|p| format!("{}:{}:{}:{}", p.name, p.paid, p.share, p.balance())).collect();
        let payments: Vec<String> = s.payments.iter().map(|p| format!("{}>{}:{}", s.name(p.from), s.name(p.to), p.amount)).collect();
        assert_eq!((people.join(" "), payments.join(" ")), (parts[1].to_string(), parts[2].to_string()), "{case}");
        count += 1;
    }
    assert_eq!(count, 200);
}

// Source: by hand. 90 / 3 = 30 each; Bob gave 20 of his 30.
#[test]
fn repayment() {
    let s = ok("Ann paid 90 for Ann, Bob, Cy\nBob gave Ann 20");
    assert_eq!(balances(&s), [("Ann", 4000), ("Bob", -1000), ("Cy", -3000)]);
    assert_eq!(s.total, 9000);
    assert!(s.report().contains("Line 2: Bob gave Ann 20.00 (repayment)"));
    has_note("Bob gave Ann 20", "from repayments only");
}

#[test]
fn the_report() {
    let s = ok("Ann paid 90\nBob paid 30\n\nCy paid 0");
    assert_eq!(
        s.report(),
        "Cy pays Ann 40.00\nBob pays Ann 10.00\n\nPerson  Balance    Paid   Share\nAnn      +50.00   90.00   40.00\nBob      -10.00   30.00   40.00\nCy       -40.00    0.00   40.00\nTotal      0.00  120.00  120.00\nBalance: + gets money back, - owes\n\nTotal spent: 120.00\n\nHow each line was read\nLine 1: Ann paid 90.00, shared by everyone (3 people): 30.00 each\nLine 2: Bob paid 30.00, shared by everyone (3 people): 10.00 each\nLine 4: Cy paid 0.00\n\nNotes\n- A cost without names is shared by everyone who is named anywhere in the text (3 people). To add somebody who is missing, enter them with the amount 0, such as \"Dee paid 0\"."
    );
    assert!(ok("Ann paid 10 for Ann, Bob\nBob paid 10 for Ann, Bob").report().starts_with("Nobody owes anything\n"));
}

#[test]
fn csv() {
    let lines = ok("Ann paid 90 for Ann, Bob, Cy\nBob paid 12.50\nCy paid 0");
    for text in [
        "payer,amount,for\nAnn,90,\"Ann, Bob, Cy\"\nBob,12.50,\nCy,0,",
        "\u{feff}Payer, Amount, For\r\nAnn, 90, \"Ann, Bob and Cy\"\r\nBob, \"12,50\", everyone\r\n,,\r\nCy,0,\r\n",
        "payer;amount;for\nAnn;90;Ann, Bob, Cy\nBob;12,50;\nCy;0;",
        "payer\tamount\tfor\nAnn\t90\tAnn, Bob, Cy\nBob\t12.50\t\nCy\t0\t",
        "for,amount,payer\nAnn & Bob & Cy,90,Ann\n,12.5,Bob\n,0,Cy",
    ] {
        let s = ok(text);
        assert_eq!((&s.people, &s.payments, s.total), (&lines.people, &lines.payments, 10250), "{text}");
    }
    for (text, part) in [
        ("payer,amount,for", "There are no rows"),
        ("name,amount,for\nAnn,90,Bob", "heading \"name\" is not known"),
        ("payer,amount\nAnn,90", "heading \"for\" is missing"),
        ("payer,payer,amount,for\n", "is there twice"),
        ("payer\nAnn", "only one heading"),
        ("payer,amount,for\nAnn,90,Ann,Bob", "Line 2: \"Ann,90,Ann,Bob\" has 4 cells"),
        ("payer,amount,for\nAnn,1,500,Bob", "has 4 cells"),
        ("payer,amount,for\nAnn,12,50", "\"50\" is a number"),
        ("payer,amount,for\nAnn,90", "has 2 cells"),
        ("payer,amount,for\nAnn,90,\nBob gave Ann 20", "Line 3: \"Bob gave Ann 20\" has 1 cell, and there are 3 headings. Sentences cannot be mixed"),
        ("payer,amount,for\nAnn,90,\"Ann, Bob", "quote is not closed"),
        ("payer,amount,for\nAnn,90,dinner", "Line 2: \"dinner\" is not known as a person"),
        ("payer,amount,for\nAnn,90,\nBob,30,\nTotal,120,", "Line 4: \"Total\" is not a name"),
        ("payer,amount,for\nAnn,,Bob", "amount is missing"),
        ("payer,amount,for\n,90,Bob", "a name is missing"),
        ("Ann,90,Bob", "is not one of the accepted lines"),
    ] {
        err(text, part);
    }
}

// Inputs that a person can mean in two ways: read with a note.
#[test]
fn two_meanings_with_a_note() {
    let s = has_note("Ann paid 60 for Bob and Cy\nBob paid 0", "Ann paid but has no share");
    assert_eq!(balances(&s), [("Ann", 6000), ("Bob", -3000), ("Cy", -3000)]);
    let s = has_note("Ann paid 90\nBob paid 30\nann paid 0", "\"Ann\" and \"ann\" were counted as one person, Ann");
    assert_eq!(s.people.len(), 2);
    assert_eq!(ok("Ann  paid 90 for Ann , Bob\n  Ann paid 3 for Ann,Bob").people.len(), 2);
    assert_eq!(has_note("Ann paid 90\nAnne paid 30", "\"Ann\" and \"Anne\" were counted as two people").people.len(), 2);
    has_note("Ann paid 90\nAnn Smith paid 30", "were counted as two people");
    has_note("José paid 90\nJose paid 30", "were counted as two people");
    has_note("Ann paid 90\nBob paid 30\nBob paid 3\nBib paid 30", "\"Bob\" and \"Bib\" were counted as two people");
    has_note("Person1 paid 90\nPersn1 paid 30", "were counted as two people");
    assert!(ok("Person1 paid 90 for Person1, Person2, Person11").notes.is_empty());
    has_note("Ann paid 0\nBob paid 0", "All amounts are 0");
    has_note("Michael paid 90\nMicheal paid 30", "were counted as two people");
    assert_eq!(has_note("Ann paid 1,500 for Ann, Bob", "\"1,500\" was read as 1500.").total, 150_000);
    assert_eq!(has_note("Ann paid 1,50 for Ann, Bob", "\"1,50\" was read as 1.50.").total, 150);
    assert_eq!(has_note("Ann paid $90\nBob paid 30", "Line 2: no currency sign, so counted as $").total, 12000);
    has_note("Ann paid ¥900\nBob paid 30", "read as yen");
    // No such notes without a reason.
    assert!(ok("Ann paid 90 for Ann, Bob, Cy\nTim paid 10 for Tim, Tom").notes.is_empty());
}

// Inputs that a person can mean in two ways: refused, with the line number.
#[test]
fn two_meanings_refused() {
    for (text, part) in [
        ("Ann paid 90\nBob paid 30 for dinner", "Line 2: \"dinner\" is not known as a person"),
        ("Ann paid 90\nBob paid 30 for Ikea", "Line 2: \"Ikea\" is not known as a person"),
        ("Ann paid 90 for Ann Bob\nBob paid 30", "looks like 2 people"),
        ("Ann paid 1.500 for Ann, Bob", "more than two decimals"),
        ("Ann paid 2000,000 for Ann, Bob", "more than two decimals"),
        ("Ann paid 1 500 for Ann, Bob", "can be one number or several"),
        ("Ann paid 90 for Ann, Ann, Bob", "named twice"),
        ("I paid 90 for me and Bob", "does not say who it is"),
        ("Ann and Bob paid 90", "looks like several people"),
        ("Ann paid Bob 20", "Money for one person is a repayment"),
        ("Ann paid 90 for Ann, Bob 2", "\"2\" is a number"),
        ("Ann paid 90 each for Ann, Bob", "is not an amount"),
        ("Ann paid 90 for Ann, Bob each", "because of the word \"each\""),
        ("Ann finally paid 90\nBob paid 3", "is \"finally\" part of the name?"),
        ("Bob gave Ann 1 500", "can be one number or several"),
        ("Ann paid ¥9.50\nBob paid 30", "for yuan write CNY"),
    ] {
        err(text, part);
    }
    // The advice works.
    assert_eq!(ok("Ann paid 90\nBob paid 30 for Ikea\nIkea paid 0").people.len(), 3);
}

#[test]
fn currencies() {
    for text in ["Ann paid €90 for Ann, Bob", "Ann paid 90€ for Ann, Bob", "Ann paid € 90 for Ann, Bob", "Ann paid 90 € for Ann, Bob"] {
        assert_eq!(ok(text).answer(""), "Bob pays Ann €45.00", "{text}");
    }
    for text in ["Bob gave Ann 20 EUR", "Bob gave Ann EUR 20", "Bob gave Ann eur20", "Bob gave Ann 20EUR"] {
        assert_eq!(ok(text).answer(""), "Ann pays Bob 20.00 EUR", "{text}");
    }
    assert_eq!(ok("Bob gave Ann US$ 20").answer(""), "Ann pays Bob US$20.00");
    assert_eq!(ok("Bob gave Mary Ann $ 20").answer(""), "Mary Ann pays Bob $20.00");
    // A surname is not a currency.
    assert_eq!(ok("Bob gave Mary Ron 20").answer(""), "Mary Ron pays Bob 20.00");
    let s = ok("Ann paid 100 JPY for Ann, Bob, Cy");
    assert_eq!(s.answer("; "), "Bob pays Ann 33 JPY; Cy pays Ann 33 JPY");
    for (text, part) in [
        ("Ann paid $90\nBob paid €30", "two different currency signs: $ in line 1 and € in line 2"),
        ("Ann paid $90 USD", "has two currency signs"),
        ("Ann paid 90 bucks", "is not an amount"),
        ("Ann paid 9.50 JPY for Ann, Bob", "has no cents"),
        ("Bob gave Ann 20 XYZ", "is not an amount"),
    ] {
        err(text, part);
    }
}

#[test]
fn other_lines_are_errors() {
    for (text, part) in [
        ("", "There are no expenses"),
        (" \n\n", "There are no expenses"),
        ("Ann paid 90", "Only one person is named, Ann"),
        ("Ann paid 90\nBob owes Ann 20", "Line 2: \"Bob owes Ann 20\" is not one of the accepted lines"),
        ("Ann paid 90\n\nTotal 120", "Line 3"),
        ("Ann: 90", "Line 1: \"Ann: 90\" is not one"),
        ("paid 90", "is not one of the accepted lines"),
        ("Ann paid", "is not one of the accepted lines"),
        ("Ann paid for Bob", "the amount is missing"),
        ("Ann paid 90 for", "a name is missing"),
        ("Ann paid 90 for Ann, Bob,", "a name is missing"),
        ("Ann paid 90 for Ann,, Bob", "a name is missing"),
        ("Ann paid -90 for Ann, Bob", "is negative"),
        ("Ann paid 90 Bob paid 30", "more than once"),
        ("Ann paid 9e1 for Bob", "is not an amount"),
        ("Ann paid 90+30 for Bob", "is not an amount"),
        ("Ann paid 90 - dinner", "goes in brackets at the end"),
        ("Dinner: Ann paid 90", "because of the character ':'"),
        ("Ann paid 90 (dinner) for Ann, Bob", "is not an amount"),
        ("Ann paid 90 for Ann, Bob for dinner", "because of the word \"for\""),
        ("Ann paid 90 for everyone except Bob", "\"everyone\""),
        ("Ann paid 90 for 3 people", "is a number"),
        ("Ann paid 50% for Bob", "is not an amount"),
        ("Bob gave 20 to Ann", "Write a repayment as"),
        ("Bob gave 20", "needs a name"),
        ("Bob gave Ann", "needs a name and then an amount"),
        ("Bob gave Ann and Cy 20", "looks like several people"),
        ("Bob gave bob 20", "to the same person"),
        ("Bob gave Ann 20 for dinner", "without other words"),
        ("Bob gave Ann back 20", "because of the word \"back\""),
        ("-Ann paid 90", "starts with a letter"),
        ("1.Ann paid 90", "is a number"),
        ("Person 1 paid 90 for Person 1, Person 2", "Write Person1"),
        ("Ann paid 1000000001 for Ann, Bob", "is too large"),
        ("Ann paid 99999999999999999999999 for Ann, Bob", "is too large"),
    ] {
        err(text, part);
    }
}

#[test]
fn names_and_wrapping() {
    assert_eq!(ok("\"Ann paid 90 for Ann, Bob, and Cy.\"").people.len(), 3);
    assert_eq!(ok("ANN PAID 90 FOR ANN, BOB AND CY").people.len(), 3);
    assert_eq!(ok("Ann paid 90 for everyone.\nBob J. paid 10 for Ann, Bob J.").people.len(), 2);
    let s = ok("Zoë O’Neil paid 90 for Zoë O'Neil, Ludwig van Beethoven, 李雷, Анна, प्रिया, D'Arcy-Jones");
    assert_eq!(s.people.len(), 6);
    // é as one character and as e with an accent
    assert_eq!(ok("Jos\u{e9} paid 9 for Jose\u{301}, Bob").people.len(), 2);
    assert_eq!(ok("A paid 9 for A and B").people.len(), 2);
    err(&format!("{} paid 9", "é".repeat(41)), "is too long for a name");
    err("🐻 paid 9 for Ann, 🐻", "because of the character");
    for text in ["€", "é", "Ann paid é", "Ann paid €", "\"", "paid", "gave gave", ",", "payer,", "Ann paid zł", "é gave é é"] {
        assert!(split(text).is_err(), "{text}");
    }
}

#[test]
fn limits() {
    let all = |n: usize| (1..=n).map(|i| format!("P{i}")).collect::<Vec<_>>().join(", ");
    let s = ok(&format!("P1 paid 0.07 for {}", all(50)));
    assert_eq!(s.people.iter().map(|p| p.share).sum::<i64>(), 7);
    assert_eq!(s.payments.len(), 6);
    err(&format!("P1 paid 1 for {}", all(51)), "more than 50 people");
    let s = ok(&"Ann paid 1000000000\n".repeat(299).replacen("Ann", "Bob", 1));
    assert_eq!(s.total, 299 * 100_000_000_000);
    assert_eq!(s.currency.value(s.total), 299_000_000_000.0);
    err(&"Ann paid 1 for Ann, Bob\n".repeat(301), "more than 300 lines");
    err(&"x".repeat(30_001), "longer than 30000 characters");
}

/// The payments bring all balances to zero; gives their number.
fn settled(balances: &[i64]) -> usize {
    let (payments, _) = settle::settle(balances);
    let mut left = balances.to_vec();
    for p in &payments {
        assert!(p.amount > 0 && balances[p.from] < 0 && balances[p.to] > 0, "{balances:?}: {p:?}");
        left[p.from] += p.amount;
        left[p.to] -= p.amount;
    }
    assert!(left.iter().all(|b| *b == 0), "{balances:?}: {payments:?}");
    payments.len()
}

// Source: the review, with a subset search in Python (state/scratch/es/fuzz.py): 3 and 4 payments.
#[test]
fn fewest_payments() {
    assert_eq!(ok("Ann paid 60 for Cy, Dee\nBob paid 40 for Eve\nEve paid 0\nCy paid 0\nDee paid 0").answer("; "), "Eve pays Bob 40.00; Cy pays Ann 30.00; Dee pays Ann 30.00");
    assert_eq!(ok("A gave X 6\nB gave X 4\nY gave C 3\nY gave D 3\nY gave E 4").payments.len(), 4);
}

// Source: LeetCode 465, "Optimal Account Balancing", examples 1 and 2: 2 payments and 1.
#[test]
fn fewest_payments_published() {
    assert_eq!(ok("P0 gave P1 10\nP2 gave P0 5").payments.len(), 2);
    assert_eq!(ok("P0 gave P1 10\nP1 gave P0 1\nP1 gave P2 5\nP2 gave P0 5").answer("; "), "P1 pays P0 4.00");
}

// Source: state/scratch/es/fewest_ref.py, all divisions in groups by submasks, random.seed(20270103).
#[test]
fn fewest_payments_python() {
    let mut count = 0;
    for case in include_str!("fewest_cases.txt").lines() {
        let (balances, fewest) = case.split_once('|').unwrap();
        let balances: Vec<i64> = balances.split(' ').map(|b| b.parse().unwrap()).collect();
        assert_eq!(settled(&balances).to_string(), fewest, "{case}");
        count += 1;
    }
    assert_eq!(count, 300);
}

// Source: by hand. Everybody who owes pays at least once, so 30 people who owe need 30 payments,
// and 30 are enough: 5 times 60 from 30 + 30, and 10 times 40 from 20 + 20.
#[test]
fn fewest_payments_large_groups() {
    let balances: Vec<i64> = [(-30, 10), (60, 5), (-20, 20), (40, 10)].into_iter().flat_map(|(b, n)| vec![b; n]).collect();
    assert_eq!((settled(&balances), settle::settle(&balances).1), (30, true));
    // 20 different balances are searched, and 22 are not, which a note says.
    let pairs = |n: i64| (0..n).flat_map(|i| [1000 + (1 << i), -1000 - (1 << i)]).collect::<Vec<i64>>();
    assert_eq!((settled(&pairs(10)), settle::settle(&pairs(10)).1), (10, true));
    settled(&pairs(11));
    assert!(!settle::settle(&pairs(11)).1);
    let text = |n: usize| (1..=n).map(|i| format!("P{i} gave Q{i} {i}\n")).collect::<String>();
    has_note(&text(11), "fewer may be possible");
    assert!(!ok(&text(10)).notes.iter().any(|n| n.contains("fewer")));
}

// Source: the review. 120 / 2 = 60, so Bob owes 30 if the remark is not a person.
#[test]
fn bought_things_are_not_people() {
    for (text, name) in [
        ("Ann paid 90 for tacos and ramen\nBob paid 30", "tacos"),
        ("ann paid 45 for ice cream and popcorn\nbob paid 30", "ice cream"),
        ("Ann paid 90 for Ann, Bob, etc", "etc"),
        ("Ann paid 90 for Ann, Bob, popcorn\nBob paid 3", "popcorn"),
        ("Ann paid 90 for Tacos and Ramen\nBob paid 30", "Tacos"),
        ("Ann paid 90 for Ikea, Lidl\nAnn paid 30 for Ann, Bob", "Ikea"),
        ("Ann paid 20 for Pizza\nBob paid 30 for Pizza", "Pizza"),
        ("Ann paid 120 for Concert\nBob paid 0", "Concert"),
        ("payer,amount,for\nAnn,90,\"tacos, ramen\"\nBob,30,", "tacos"),
    ] {
        err(text, &format!("\"{name}\" is not known as a person"));
    }
    assert_eq!(ok("Ann paid 90 (tacos and ramen)\nBob paid 30").answer("; "), "Bob pays Ann 30.00");
    // The advice works, for a name in small letters too.
    assert_eq!(ok("ann paid 90 for ann, bob, cy\nbob paid 0\ncy paid 0").answer("; "), "bob pays ann 30.00; cy pays ann 30.00");
    // Cy shares a cost with Ann, who pays.
    assert_eq!(ok("Ann paid 90 for Ann, Cy\nAnn paid 10 for Cy").answer("; "), "Cy pays Ann 55.00");
}

// Source: by hand, as above: (90 + 30) / 2 = 60.
#[test]
fn remarks_and_bullets() {
    for text in [
        "Ann paid 90 (dinner)\nBob paid 30 (taxi to the airport).",
        "- Ann paid 90\n- Bob paid 30",
        "1. Ann paid 90 (dinner)\n2. Bob paid 30",
        "* Ann paid 90(dinner)\n• Bob paid 30 for everyone (Café & bar)",
        "1) Ann paid 90 for Ann, Bob (dinner)\n2) Bob paid 30",
        "payer,amount,for,note\nAnn,90,,dinner\nBob,30,\"Ann, Bob\",",
        "note;payer;amount;for\ndinner;Ann;90;\n;Bob;30;",
    ] {
        assert_eq!(ok(text).answer("; "), "Bob pays Ann 30.00", "{text}");
    }
    let s = has_note("Ann paid 90 (dinner)\nBob gave Ann 20 (cash)", "What was bought is only shown");
    assert_eq!(s.answer(""), "Bob pays Ann 25.00");
    assert!(s.report().contains("Line 1 (dinner): Ann paid 90.00, shared by everyone"));
    assert!(s.report().contains("Line 2 (cash): Bob gave Ann 20.00 (repayment)"));
    // A remark that can change the split is refused.
    for remark in ["", "30 each", "each", "without Bob", "for Bob", "Bob's", "only me", "half", "EUR", "10%", "2 nights", "+ Cy", "a (b)"] {
        err(&format!("Ann paid 90 ({remark})\nBob paid 30"), "can only say what was bought");
    }
    err("payer,amount,for,note\nAnn,90,,not Bob\nBob,30,,", "can only say what was bought");
    err("payer,amount,for,date\nAnn,90,,", "heading \"date\" is not known");
}

// Source: ISO 4217: USD is the US dollar, EUR the euro. kr is used for SEK, NOK, DKK and ISK.
#[test]
fn sign_and_code_of_one_currency() {
    for (text, answer) in [
        ("Ann paid $90\nBob paid 30 USD", "Bob pays Ann $30.00"),
        ("Ann paid 90 USD\nBob paid US$30", "Bob pays Ann 30.00 USD"),
        ("Ann paid 90 EUR\nBob paid €30", "Bob pays Ann 30.00 EUR"),
        ("Ann paid ¥90\nBob paid 30 JPY", "Bob pays Ann ¥30"),
        ("Ann paid CA$90\nBob paid C$30", "Bob pays Ann CA$30.00"),
    ] {
        assert_eq!(has_note(text, "were counted as one currency").answer(""), answer, "{text}");
    }
    for text in ["Ann paid $90\nBob paid 30 CAD", "Ann paid 90 kr\nBob paid 30 ISK", "Ann paid €90\nBob paid $30"] {
        err(text, "two different currency signs");
    }
}

// Source: the review. 1,500 is 1500 or 1.50 when another line has a decimal comma.
#[test]
fn one_meaning_of_the_comma() {
    err("Ann paid 1,5\nBob paid 1,500\nCy paid 1,50", "decimal mark in line 1 and a thousands separator in line 2");
    err("Ann paid 1,234.50\nBob paid 1,50", "decimal mark in line 2 and a thousands separator in line 1");
    assert_eq!(ok("Ann paid 1,500\nBob paid 1.50").total, 150_150);
    assert_eq!(ok("Ann paid 1.234,50\nBob paid 1,5").total, 123_600);
    for (amount, read) in [("1'500", "1500"), ("1,23,456", "123456"), ("1.000.000", "1000000"), ("1,234.50", "1234.50")] {
        has_note(&format!("Ann paid {amount}\nBob paid 0"), &format!("\"{amount}\" was read as {read}."));
    }
}
