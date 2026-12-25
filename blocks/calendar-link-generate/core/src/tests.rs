use super::*;
use std::collections::BTreeMap;

const NY: &str = "America/New_York";

fn timed<'a>(start: &'a str, end: &'a str, timezone: &'a str) -> Input<'a> {
    Input { title: "T", start, end, timezone, ..Input::default() }
}

fn days<'a>(start: &'a str, end: &'a str) -> Input<'a> {
    Input { title: "T", start, end, all_day: true, ..Input::default() }
}

fn ok(input: Input) -> Links {
    generate(&input).unwrap_or_else(|e| panic!("{:?} {:?}: {e}", input.start, input.end))
}

fn err(input: Input) -> String {
    match generate(&input) {
        Ok(links) => panic!("{:?} {:?} was accepted: {}", input.start, input.end, links.when),
        Err(e) => e,
    }
}

fn noted(links: &Links, text: &str) -> bool {
    links.notes.iter().any(|n| n.contains(text))
}

/// The value of a parameter, still encoded.
fn raw<'a>(url: &'a str, name: &str) -> &'a str {
    url.split(['?', '&']).find_map(|p| p.strip_prefix(name)?.strip_prefix('=')).unwrap_or_else(|| panic!("no {name} in {url}"))
}

fn decode(text: &str) -> String {
    let (mut out, mut rest) = (Vec::new(), text.as_bytes());
    while let Some((&b, tail)) = rest.split_first() {
        if b == b'%' {
            out.push(u8::from_str_radix(std::str::from_utf8(&tail[..2]).unwrap(), 16).unwrap());
            rest = &tail[2..];
        } else {
            out.push(b);
            rest = tail;
        }
    }
    String::from_utf8(out).unwrap()
}

/// Host and decoded parameters, so that order and optional escapes do not matter.
fn parts(url: &str) -> (String, BTreeMap<String, String>) {
    let (base, query) = url.split_once('?').unwrap();
    (base.into(), query.split('&').map(|p| p.split_once('=').unwrap()).map(|(k, v)| (k.to_ascii_lowercase(), decode(v))).collect())
}

/// The "Add a test event" links printed in
/// github.com/InteractionDesignFoundation/add-event-to-calendar-docs, services/google.md,
/// outlook-web.md and yahoo.md (2026-08-19), character by character. The Yahoo one has a
/// local time and guests; the guests are left out here.
#[test]
fn links_of_the_service_docs() {
    let event = |start, end, timezone| {
        ok(Input { title: "Birthday", description: "With clowns and stuff", location: "North Pole", ..timed(start, end, timezone) })
    };
    assert_eq!(
        event("2020-12-31T19:30:00Z", "2020-12-31T22:30:00Z", "").google,
        "https://calendar.google.com/calendar/render?action=TEMPLATE&text=Birthday&dates=20201231T193000Z/20201231T223000Z&details=With%20clowns%20and%20stuff&location=North%20Pole"
    );
    let links = event("2023-08-09T19:30:00Z", "2023-08-09T22:30:00Z", "");
    assert_eq!(
        links.outlook,
        "https://outlook.live.com/calendar/deeplink/compose?path=/calendar/action/compose&rru=addevent&startdt=2023-08-09T19:30:00Z&enddt=2023-08-09T22:30:00Z&subject=Birthday&body=With%20clowns%20and%20stuff&location=North%20Pole"
    );
    assert_eq!(
        links.office365,
        "https://outlook.office.com/calendar/deeplink/compose?path=/calendar/action/compose&rru=addevent&startdt=2023-08-09T19:30:00Z&enddt=2023-08-09T22:30:00Z&subject=Birthday&body=With%20clowns%20and%20stuff&location=North%20Pole"
    );
    assert_eq!(
        event("2020-12-31 19:30", "2020-12-31 22:30", "floating").yahoo,
        "https://calendar.yahoo.com/?v=60&TITLE=Birthday&ST=20201231T193000&ET=20201231T223000&DESC=With%20clowns%20and%20stuff&in_loc=North%20Pole"
    );
}

/// Links made with the npm package calendar-link 2.12.0 (google and yahoo functions), run under
/// Node 20. Its Yahoo links also have dur, which Yahoo ignores next to et.
#[test]
fn same_as_calendar_link() {
    let rent = Input { title: "Rent & rates: half off", description: "Line 1\nLine 2", location: "Café Zoë, 5 Main St", ..timed("2027-07-01 18:00", "2027-07-01 19:30", "Europe/Berlin") };
    let party = Input { title: "年会 🎉", duration_minutes: "60", ..timed("2028-02-29 23:30", "", NY) };
    let conference = Input { title: "Conference", ..days("2027-12-30", "2028-01-01") };
    for (input, google, yahoo) in [
        (
            rent,
            "https://calendar.google.com/calendar/render?action=TEMPLATE&dates=20270701T160000Z%2F20270701T173000Z&details=Line%201%0ALine%202&location=Caf%C3%A9%20Zo%C3%AB%2C%205%20Main%20St&text=Rent%20%26%20rates%3A%20half%20off",
            "https://calendar.yahoo.com/?desc=Line%201%0ALine%202&et=20270701T173000Z&in_loc=Caf%C3%A9%20Zo%C3%AB%2C%205%20Main%20St&st=20270701T160000Z&title=Rent%20%26%20rates%3A%20half%20off&v=60",
        ),
        (
            party,
            "https://calendar.google.com/calendar/render?action=TEMPLATE&dates=20280301T043000Z%2F20280301T053000Z&text=%E5%B9%B4%E4%BC%9A%20%F0%9F%8E%89",
            "https://calendar.yahoo.com/?et=20280301T053000Z&st=20280301T043000Z&title=%E5%B9%B4%E4%BC%9A%20%F0%9F%8E%89&v=60",
        ),
        (
            conference,
            "https://calendar.google.com/calendar/render?action=TEMPLATE&dates=20271230%2F20280102&text=Conference",
            "https://calendar.yahoo.com/?et=20280102&st=20271230&title=Conference&v=60",
        ),
    ] {
        let links = ok(input);
        assert_eq!(parts(&links.google), parts(google));
        assert_eq!(parts(&links.yahoo), parts(yahoo));
    }
    // Its Outlook link for the same three days: startdt=2027-12-30T00:00:00,
    // enddt=2028-01-02T00:00:00, allday=true. spatie/calendar-links 2.2.0 writes the same dates
    // without the time, as here.
    let (_, outlook) = parts(&ok(conference).outlook);
    assert_eq!((&*outlook["startdt"], &*outlook["enddt"], &*outlook["allday"]), ("2027-12-30", "2028-01-02", "true"));
}

/// UTC times and weekdays from Python 3 zoneinfo. The first is also the worked example of the
/// page.
#[test]
fn time_zones() {
    for (start, zone, utc, iso, weekday) in [
        ("2027-03-10 14:00", NY, "20270310T190000Z", "2027-03-10T14:00:00-05:00", "Wednesday"),
        ("2027-07-15 09:30", NY, "20270715T133000Z", "2027-07-15T09:30:00-04:00", "Thursday"),
        ("2027-01-15 09:00", "Asia/Kolkata", "20270115T033000Z", "2027-01-15T09:00:00+05:30", "Friday"),
        ("2027-06-01 08:15", "Asia/Kathmandu", "20270601T023000Z", "2027-06-01T08:15:00+05:45", "Tuesday"),
        ("2027-01-10 10:00", "Australia/Lord_Howe", "20270109T230000Z", "2027-01-10T10:00:00+11:00", "Sunday"),
        ("2027-07-10 10:00", "Australia/Lord_Howe", "20270709T233000Z", "2027-07-10T10:00:00+10:30", "Saturday"),
        ("2028-02-29 23:30", "America/Los_Angeles", "20280301T073000Z", "2028-02-29T23:30:00-08:00", "Tuesday"),
        ("2027-12-31 23:00", "Pacific/Kiritimati", "20271231T090000Z", "2027-12-31T23:00:00+14:00", "Friday"),
        ("2027-03-28 03:00", "Europe/Berlin", "20270328T010000Z", "2027-03-28T03:00:00+02:00", "Sunday"),
        ("2099-07-01 12:00", "Europe/London", "20990701T110000Z", "2099-07-01T12:00:00+01:00", "Wednesday"),
        ("1999-12-31 23:59", "Pacific/Pago_Pago", "20000101T105900Z", "1999-12-31T23:59:00-11:00", "Friday"),
    ] {
        let links = ok(timed(start, "", zone));
        assert!(raw(&links.google, "dates").starts_with(&format!("{utc}/")), "{start} {zone}: {}", links.google);
        assert_eq!(raw(&links.yahoo, "ST"), utc);
        assert_eq!(raw(&links.outlook, "startdt").replace([':', '-'], ""), utc);
        assert_eq!(links.start, iso);
        assert!(links.when.starts_with(weekday), "{}", links.when);
    }
}

/// README of github.com/spatie/calendar-links 2.2.0: 2027-03-15, 10:00 to 17:00 in Brussels, is
/// 20270315T090000Z/20270315T160000Z.
#[test]
fn spatie_readme() {
    let links = ok(Input { title: "Birthday party", ..timed("2027-03-15 10:00", "17:00", "Europe/Brussels") });
    assert_eq!(raw(&links.google, "dates"), "20270315T090000Z/20270315T160000Z");
    assert_eq!(links.when, "Monday, 15 March 2027, 10:00 to 17:00 in Europe/Brussels (UTC+01:00)");
}

/// Clock changes of 2027 in New York (14 March and 7 November, 2:00) and the UTC offsets around
/// them: US Energy Policy Act of 2005, and Python zoneinfo with fold=0 and fold=1.
#[test]
fn clock_changes() {
    let e = err(timed("2027-03-14 02:30", "", NY));
    assert!(e.contains("does not exist") && e.contains("2027-03-14 03:30"), "{e}");
    let links = ok(timed("2027-11-07 01:30", "2027-11-07 03:00", NY));
    assert_eq!(raw(&links.google, "dates"), "20271107T053000Z/20271107T080000Z");
    assert!(noted(&links, "happens twice") && noted(&links, "2027-11-07 01:30-05:00"), "{:?}", links.notes);
    // What the note says to write gives the other one.
    let links = ok(timed("2027-11-07 01:30-05:00", "2027-11-07 01:45", NY));
    assert_eq!(raw(&links.google, "dates"), "20271107T063000Z/20271107T064500Z");
    assert!(noted(&links, "The second one was used"), "{:?}", links.notes);
    // 60 minutes are 60 minutes, whatever the clock shows.
    let links = ok(timed("2027-03-14 01:30", "", NY));
    assert_eq!((&*links.start, &*links.end), ("2027-03-14T01:30:00-05:00", "2027-03-14T03:30:00-04:00"));
    assert!(links.when.contains("01:30 to 03:30 in America/New_York (UTC-05:00 to UTC-04:00)"), "{}", links.when);
}

/// Texts sent through the link parser and event form of calendar.yahoo.com (its script
/// bundle_epoch_calendar.js 1.0.2120, run in Chromium on 2026-12-24). With these encoded values
/// the form shows the text on the left; with a single %2B or %25 it showed "C  " and "Call  1".
#[test]
fn yahoo_text() {
    for (text, encoded) in [
        ("C++ 100% a&b=c", "C%252B%252B%20100%2525%20a%26b%3Dc"),
        ("Call +1 555", "Call%20%252B1%20555"),
        ("Café", "Caf%C3%A9"),
        // A single & here became "®ion" and "¬e" in the form.
        ("ex.com?a=1&region=eu&note=2&b=3", "ex.com%3Fa%3D1%26amp%3Bamp%3Bregion%3Deu%26amp%3Bamp%3Bnote%3D2%26b%3D3"),
    ] {
        let links = ok(Input { title: text, ..timed("2027-03-10 14:00", "", NY) });
        assert_eq!(raw(&links.yahoo, "TITLE"), encoded);
        assert_eq!(decode(raw(&links.google, "text")), text);
        assert_eq!(decode(raw(&links.outlook, "subject")), text);
    }
}

/// From the same run: DUR=allday gives an all-day event of one day, and with ET=20270313 the
/// form shows 10 March 0:00 to 13 March 0:00, not all day.
#[test]
fn all_day() {
    let links = ok(days("2027-03-10", ""));
    assert!(links.yahoo.ends_with("&ST=20270310&DUR=allday"));
    assert_eq!(raw(&links.google, "dates"), "20270310/20270311");
    assert_eq!((&*links.start, &*links.end, &*links.when), ("2027-03-10", "2027-03-10", "Wednesday, 10 March 2027, all day"));
    assert!(links.notes.is_empty(), "{:?}", links.notes);
    let links = ok(days("2027-03-10", "2027-03-12"));
    assert!(links.yahoo.ends_with("&ST=20270310&ET=20270313"));
    assert_eq!(links.when, "Wednesday, 10 March 2027 to Friday, 12 March 2027, all day (3 days)");
    assert!(noted(&links, "Yahoo cannot show"));
    // Month ends, a leap day and the end of a year.
    for (day, next) in [("2028-02-29", "20280301"), ("2027-02-28", "20270301"), ("2027-04-30", "20270501"), ("2099-12-31", "21000101")] {
        assert!(raw(&ok(days(day, "")).google, "dates").ends_with(&format!("/{next}")));
    }
    assert_eq!(ok(Input { duration_minutes: "2880", ..days("2027-03-10", "") }).end, "2027-03-11");
    assert!(err(Input { duration_minutes: "90", ..days("2027-03-10", "") }).contains("whole days"));
    assert!(err(days("2027-03-10", "2027-03-09")).contains("before start"));
    assert_eq!(ok(days("2027-01-01", "2028-01-01")).when.rsplit_once('(').unwrap().1, "366 days)");
    assert!(err(days("2027-01-01", "2028-01-03")).contains("367 days"));
    assert!(err(days("2027-03-10T00:00:00Z", "")).contains("only the date"));
    // A time zone does not matter.
    assert_eq!(ok(days("2027-03-10", "")), ok(Input { timezone: "Asia/Tokyo", ..days("2027-03-10", "") }));
}

/// Inputs that a person could mean in two ways are refused.
#[test]
fn two_readings_are_refused() {
    let start = |start| err(timed(start, "", NY));
    let e = start("03/04/2027 14:00");
    assert!(e.contains("2027-04-03 or 2027-03-04"), "{e}");
    assert!(start("25/12/2027 14:00").contains("write the date as 2027-12-25"));
    assert!(start("05.05.2027").contains("write the date as 2027-05-05"));
    assert!(start("03/04/27").contains("two-digit year"));
    assert!(start("2027-03-10 2").contains("Write 02:00 or 14:00"));
    assert!(start("2027-03-10 14").contains("Write 14:00."));
    assert!(start("2027-03-10 14:00 EST").contains("abbreviations have several meanings"));
    assert!(start("2027-03-10 24:00").contains("00:00 of the next day"));
    assert!(start("1804705200").contains("Unix timestamp"));
    // No time zone.
    let e = err(timed("2027-03-10 14:00", "15:00", ""));
    assert!(e.contains("timezone is missing") && e.contains("floating"), "{e}");
    // Abbreviations, and the reversed signs of Etc/GMT.
    for (zone, hint) in [("EST", NY), ("CST", "Asia/Shanghai"), ("ist", "Asia/Kolkata"), ("CET", "Europe/Berlin"), ("BST", "Europe/London"), ("Etc/GMT+5", "-05:00"), ("New York", NY), ("berlin", "Europe/Berlin"), ("Eastern Standard Time", "IANA name")] {
        let e = err(timed("2027-03-10 14:00", "", zone));
        assert!(e.contains(hint), "{zone}: {e}");
    }
    // After midnight, or in the afternoon?
    let e = err(timed("2027-03-10 22:00", "01:00", NY));
    assert!(e.contains("write end as 2027-03-11 01:00"), "{e}");
    let e = err(timed("2027-03-10 14:00", "3:30", NY));
    assert!(e.contains("write 15:30"), "{e}");
    // A date and a time.
    assert!(err(timed("2027-03-10 14:00", "2027-03-11", NY)).contains("end has no time"));
    assert!(err(timed("2027-03-10", "2027-03-10 15:00", NY)).contains("start has no time"));
    // End and length that differ.
    assert!(err(Input { duration_minutes: "30", ..timed("2027-03-10 14:00", "15:00", NY) }).contains("lasts 60 minutes until end, not 30"));
    assert!(err(timed("2027-03-10 14:00Z", "", "floating")).contains("floating"));
}

/// Or the result says which reading was used.
#[test]
fn chosen_reading_is_noted() {
    let links = ok(timed("2027-03-10 2:30", "", NY));
    assert!(links.start.contains("T02:30") && noted(&links, "For the afternoon or evening write 14:30"));
    assert!(!noted(&ok(timed("2027-03-10 02:30", "", NY)), "morning"));
    let links = ok(timed("2027-03-10 14:00", "", NY));
    assert!(links.end.contains("T15:00") && noted(&links, "lasts 60 minutes"));
    // The offset decides, the time zone is for display.
    let links = ok(timed("2027-03-10T14:00:00Z", "2027-03-10T15:00:00Z", NY));
    assert_eq!(raw(&links.google, "dates"), "20270310T140000Z/20270310T150000Z");
    assert!(links.start.ends_with("T09:00:00-05:00") && noted(&links, "is 2027-03-10 09:00 in America/New_York"));
    assert!(ok(timed("2027-03-10T14:00:00-05:00", "15:00", NY)).notes.is_empty());
    // Last day of an all-day event, and midnight as its end.
    assert!(noted(&ok(days("2027-03-10", "2027-03-12")), "2027-03-12, is included"));
    let links = ok(days("2027-03-10 00:00", "2027-03-11 00:00"));
    assert!(links.end == "2027-03-10" && noted(&links, "2027-03-10 was used as the last day"));
    let links = ok(timed("2027-03-10", "", NY));
    assert!(links.all_day && noted(&links, "so this is an all-day event"));
    assert!(noted(&ok(days("2027-03-10 14:00", "")), "times in start and end were left out"));
    assert!(noted(&ok(timed("2027-07-10 14:00", "", "GMT")), "Europe/London"));
    assert!(noted(&ok(timed("2027-07-10 14:00", "", "floating")), "same clock time"));
}

#[test]
fn ways_to_write_a_time() {
    for start in [
        "2027-03-10 14:00", "2027-03-10T14:00", "2027-03-10T14:00:00", "2027-03-10T14:00:00.000", "2027/03/10 14:00", "2027-3-10, 14:00", "20270310T140000",
        "2027-03-10 2:00 PM", "2027-03-10 2pm", "2027-03-10 02:00 p.m.", "2027-03-10 2:00\u{202f}PM", "2027-03-10T14:00-05:00", "2027-03-10T14:00-0500", " 2027-03-10 14:00 UTC-5 ", "2027-03-10 14:00 \u{2212}05",
    ] {
        assert_eq!(ok(timed(start, "", NY)).start, "2027-03-10T14:00:00-05:00", "{start}");
    }
    assert!(ok(timed("2027-03-10 12am", "", NY)).start.contains("T00:00"));
    assert!(ok(timed("2027-03-10 12:15 PM", "", NY)).start.contains("T12:15"));
    for zone in ["UTC+5:30", "+05:30", "GMT+0530", "asia/kolkata"] {
        assert_eq!(ok(timed("2027-03-10 14:00", "", zone)).start, "2027-03-10T14:00:00+05:30", "{zone}");
    }
    assert_eq!(ok(timed("2027-03-10T14:00:00+02:00", "", "")).when, "Wednesday, 10 March 2027, 14:00 to 15:00 (UTC+02:00)");
    assert_eq!(ok(timed("2027-03-10 22:00", "2027-03-11 01:00", "UTC")).when, "Wednesday, 10 March 2027, 22:00 to Thursday, 11 March 2027, 01:00 UTC");
    for bad in [
        "tomorrow at 3", "March 10, 2027", "2027-03-10 25:00", "2027-03-10 14:60", "2027-03-10 14:00 PM", "2027-03-10 0:30 am", "2027-02-29 10:00", "2027-13-01", "2027-00-10", "2027-04-31", "0027-03-10", "2100-01-01",
        "2027-03-10x14:00", "2027-03-10 14:0", "2027-03-10 14:00+99:00", "2027-03-10 14.30", "15:00", "-2027-03-10", "2027-03-10 14:00 (é)", "٢٠٢٧-٠٣-١٠", "年", "+", "2027-", "2027-03-1é",
    ] {
        assert!(!err(timed(bad, "", NY)).is_empty());
    }
    assert!(err(timed("2027-02-29", "", NY)).contains("February 2027 has 28 days"));
}

#[test]
fn durations() {
    let with = |minutes| Input { duration_minutes: minutes, ..timed("2027-03-10 14:00", "", NY) };
    assert_eq!(ok(with("90")).end, "2027-03-10T15:30:00-05:00");
    assert!(ok(with("527040")).end.starts_with("2028-03-10"));
    for bad in ["0", "-5", "527041", "1.5", "1h30", "1,500", "99999999999999999999", "+5", "é"] {
        assert!(err(with(bad)).contains("whole number from 1 to 527040"), "{bad}");
    }
    assert!(ok(Input { duration_minutes: "60", ..timed("2027-03-10 14:00", "15:00", NY) }).notes.is_empty());
    assert!(err(timed("2027-03-10 14:00", "2028-03-11 14:00", NY)).contains("more than 366 days"));
    assert!(err(timed("2027-03-10 14:00", "14:00", NY)).contains("the same"));
}

/// services/outlook-web.md: the body is read as HTML, so breaks and brackets must be HTML too.
#[test]
fn descriptions() {
    let links = |description| ok(Input { description, ..timed("2027-03-10 14:00", "", NY) });
    let bodies = |description| {
        let links = links(description);
        (decode(raw(&links.google, "details")), decode(raw(&links.outlook, "body")))
    };
    assert_eq!(bodies("a\r\nb & c < d"), ("a\nb & c < d".into(), "a<br>b &amp; c &lt; d".into()));
    assert_eq!(bodies("Q&A; tea"), ("Q&A; tea".into(), "Q&amp;A; tea".into()));
    assert_eq!(bodies("Q & A"), ("Q & A".into(), "Q & A".into()));
    assert_eq!(bodies("ex.com?a=1&b=2").1, "ex.com?a=1&b=2");
    assert_eq!(bodies("ex.com?a=1&region=eu").1, "ex.com?a=1&amp;region=eu");
    assert_eq!(bodies("<a href=\"https://example.com\">Join</a>\nnow").1, "<a href=\"https://example.com\">Join</a><br>now");
    assert!(noted(&links("<b>Bold</b>"), "HTML tags") && !noted(&links("3 < 4 > 2"), "HTML tags"));
    let plain = ok(timed("2027-03-10 14:00", "", NY));
    assert!(!plain.google.contains("details") && !plain.outlook.contains("body") && !plain.yahoo.contains("DESC"));
}

#[test]
fn text_and_length() {
    let title = |title| Input { title, ..timed("2027-03-10 14:00", "", NY) };
    assert!(err(title(" \n ")).contains("title is missing"));
    assert_eq!(ok(title(" Team\n\tlunch\0 ")).title, "Team lunch");
    assert!(err(Input { start: "", ..title("T") }).contains("start is missing"));
    let long = "é".repeat(4001);
    assert!(err(title(&long)).contains("8002 bytes"));
    let base = ok(title("T")).outlook.len().max(ok(title("T")).office365.len());
    let (fits, over) = ("a".repeat(MAX_LINK - base + 1), "a".repeat(MAX_LINK - base + 2));
    assert!(noted(&ok(title(&fits)), "longest link has 8000 characters"));
    assert!(err(title(&over)).contains("8001 characters"));
}

#[test]
fn html() {
    let html = ok(Input { title: "Tom's \"R&B\" <night>", ..timed("2027-03-10 14:00", "", NY) }).html();
    assert_eq!(html.matches("<a href=\"https://").count(), 4);
    assert!(html.contains("action=TEMPLATE&amp;text=Tom%27s%20%22R%26B%22%20%3Cnight%3E&amp;dates="), "{html}");
}

/// The time zone database in use; the page and the timezone parameter name it.
#[test]
fn time_zone_release_is_named() {
    let page = include_str!("../../page/content.md");
    let block = include_str!("../../src/lib.rs");
    assert!([page, block].iter().all(|text| text.contains(&format!("release {}", jiff_tzdb::VERSION))));
}

#[test]
fn all_day_events_check_the_zone_and_reach_366_days() {
    assert!(err(Input { timezone: "Nowhere/City", ..days("2027-03-10", "") }).contains("Nowhere/City"));
    ok(Input { timezone: NY, ..days("2027-03-10", "") });
    ok(days("2027-01-01", "2028-01-02"));
    assert!(err(days("2027-01-01", "2028-01-03")).contains("367 days after the start"));
    assert!(err(timed("2027-01-01 10:00", "2028-01-02 10:01", "UTC")).contains("more than 366 days"));
}
