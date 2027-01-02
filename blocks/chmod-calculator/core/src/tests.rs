use crate::*;

fn get(mode: &str) -> Permissions {
    convert(&Input { mode, ..Input::default() }).unwrap_or_else(|e| panic!("{mode}: {e}"))
}

fn error(mode: &str) -> String {
    convert(&Input { mode, ..Input::default() }).expect_err(mode)
}

fn changed(file_type: &str, mode: &str, change: &str, umask: &str) -> Result<Permissions, String> {
    convert(&Input { mode, change, file_type, umask })
}

fn change_error(change: &str) -> String {
    changed("", "644", change, "").expect_err(change)
}

fn noted(p: &Permissions, part: &str) -> bool {
    p.notes.iter().any(|n| n.contains(part))
}

// ---- Known answers from outside this code ----

/// GNU coreutils 9.7 on Linux: `chmod MODE file`, then `stat -c '%a %A'`.
#[test]
fn stat_shows_these_letters() {
    for (octal, ls) in [
        ("000", "----------"),
        ("007", "-------rwx"),
        ("075", "----rwxr-x"),
        ("400", "-r--------"),
        ("577", "-r-xrwxrwx"),
        ("644", "-rw-r--r--"),
        ("754", "-rwxr-xr--"),
        ("755", "-rwxr-xr-x"),
        ("1000", "---------T"),
        ("6000", "---S--S---"),
        ("7000", "---S--S--T"),
        ("4755", "-rwsr-xr-x"),
        ("1755", "-rwxr-xr-t"),
        ("7777", "-rwsrwsrwt"),
    ] {
        assert_eq!((get(octal).octal.as_str(), get(octal).ls.as_str()), (octal, ls));
        assert_eq!((get(ls).octal.as_str(), get(ls).file_type), (octal, "file"), "{ls}");
        assert_eq!(get(&ls[1..]).octal, octal, "{ls}");
    }
    // The same on a directory.
    for (octal, ls) in [("2755", "drwxr-sr-x"), ("2705", "drwx--Sr-x"), ("6555", "dr-sr-sr-x"), ("6777", "drwsrwsrwx")] {
        assert_eq!((get(ls).octal.as_str(), get(ls).file_type), (octal, "directory"));
    }
}

/// POSIX.1-2024, chmod, table of octal mode bits.
#[test]
fn posix_bit_table() {
    for (octal, name) in [
        ("4000", "setuid"), ("2000", "setgid"), ("1000", "sticky"),
        ("0400", "owner read"), ("0200", "owner write"), ("0100", "owner execute"),
        ("0040", "group read"), ("0020", "group write"), ("0010", "group execute"),
        ("0004", "others read"), ("0002", "others write"), ("0001", "others execute"),
    ] {
        let set: Vec<&str> = get(octal).bits.iter().filter(|b| b.set).map(|b| b.name).collect::<Vec<_>>();
        assert_eq!(set, [name]);
    }
}

/// GNU coreutils 9.7: umask set, `chmod START`, `chmod -- CHANGE`, `stat -c %a`.
#[test]
fn gnu_chmod_changes() {
    for (kind, start, change, umask, result) in [
        ("file", "644", "u+x", "022", "744"),
        ("file", "664", "u+x,go-w", "022", "744"),
        ("file", "640", "u+x+w-r", "022", "340"),
        ("file", "640", "u+", "022", "640"),
        ("file", "640", "o=g", "022", "644"),
        ("file", "751", "ug=o", "022", "111"),
        // X: directory, or an execute bit that is set at its turn.
        ("file", "644", "a+X", "022", "644"),
        ("directory", "644", "a+X", "022", "755"),
        ("file", "644", "u+x,a+X", "022", "755"),
        ("file", "755", "a-x,a+X", "022", "644"),
        // No class: the umask filters.
        ("file", "644", "+w", "022", "644"),
        ("file", "000", "+rwx", "022", "755"),
        ("file", "000", "+rwx", "077", "700"),
        ("file", "000", "+rwx", "000", "777"),
        ("file", "777", "-w", "022", "577"),
        ("file", "777", "-rwx", "077", "077"),
        ("file", "000", "=rw", "022", "644"),
        ("file", "7777", "=", "022", "000"),
        ("directory", "7777", "=", "022", "6000"),
        // s and t.
        ("file", "000", "+s", "022", "6000"),
        ("file", "000", "+t", "022", "1000"),
        ("file", "000", "o+s", "022", "000"),
        ("file", "000", "u+t", "022", "000"),
        ("file", "000", "u+s,g+s,o+t", "022", "7000"),
        ("file", "755", "u=rwxs", "022", "4755"),
        ("file", "4755", "u=u", "022", "755"),
        // Octal changes; a directory keeps setuid and setgid up to four digits.
        ("file", "6755", "755", "022", "755"),
        ("directory", "2755", "755", "022", "2755"),
        ("directory", "2755", "0755", "022", "2755"),
        ("directory", "2755", "00755", "022", "755"),
        ("directory", "2755", "=755", "022", "755"),
        ("directory", "2755", "g-s", "022", "755"),
        ("directory", "2755", "g=", "022", "2705"),
        ("directory", "7777", "a=rx", "022", "6555"),
        ("directory", "1777", "o=rx", "022", "775"),
        ("directory", "6755", "-755", "022", "6000"),
        ("file", "000", "+111", "077", "111"),
        // The hyphen inside a clause removes.
        ("file", "000", "u=r-x", "022", "400"),
        ("file", "777", "g=r-x", "022", "747"),
        ("file", "000", "u=rw-", "022", "600"),
    ] {
        let p = changed(kind, start, change, umask).unwrap_or_else(|e| panic!("{change}: {e}"));
        assert_eq!(p.octal, result, "{kind} {start} {change} umask {umask}");
    }
    // chmod: invalid mode
    for bad in ["u+4", "u=gw", "u=go", "u+x,", ",u+x", "u+x,,g+x", "u", "u+x g+x", "8", "017777", "100644", "u+111", "+111+x"] {
        change_error(bad);
    }
}

/// POSIX.1-2024, chmod, EXAMPLES.
#[test]
fn posix_examples() {
    let same = |a: &str, b: &str| {
        for start in 0..=ALL {
            let mode = octal_text(start);
            assert_eq!(changed("file", &mode, a, "").unwrap().octal, changed("file", &mode, b, "").unwrap().octal, "{mode} {a}");
        }
    };
    same("a+=", "a=");
    same("go+-w", "go-w");
    same("g=o-w", "g=o,g-w");
    same("g-r+w", "g-r,g+w");
}

/// The forms given back mean the same to GNU chmod 9.7: run on a file with mode 000 before.
#[test]
fn assignment_for_chmod() {
    assert_eq!(get("755").assignment, "u=rwx,g=rx,o=rx");
    assert_eq!(get("1755").assignment, "u=rwx,g=rx,o=rx,a+t");
    assert_eq!(get("7755").assignment, "u=rwxs,g=rxs,o=rx,a+t");
    assert_eq!(get("7755").command, "chmod 7755 FILE");
    for mode in 0..=ALL {
        let p = get(&octal_text(mode));
        assert_eq!(get(&p.assignment.replace(",a+t", "")).octal, octal_text(mode & 0o777 | mode & 0o6000));
        assert_eq!(changed("file", "000", &p.assignment, "").unwrap().octal, p.octal);
    }
}

/// Git's tree entry modes, and Python: stat.S_IFREG | 0o755 == 33261, 0o755 == 493, 0o644 == 420.
#[test]
fn modes_of_programs() {
    for (text, octal, kind) in [("100644", "644", "file"), ("100755", "755", "file"), ("040000", "000", "directory"), ("40755", "755", "directory"), ("0o104755", "4755", "file"), ("120777", "777", "symbolic link")] {
        let p = get(text);
        assert_eq!((p.octal.as_str(), p.file_type), (octal, kind), "{text}");
        assert!(noted(&p, "file type"));
    }
    assert!(error("33261").contains("the mode is 100755 in octal"));
    assert!(error("16877").contains("the mode is 040755 in octal"));
    assert!(error("493").contains("the mode is 755 in octal"));
    assert!(noted(&get("420"), "the mode is 644"));
}

// ---- Input a person could mean in two ways: refused, or the reading is named ----

#[test]
fn input_with_two_readings() {
    // Fewer than three digits.
    assert_eq!(get("75").octal, "075");
    assert!(noted(&get("75"), "075, not 750"));
    assert!(noted(&get("7"), "007, not 700"));
    // Decimal or octal. With a leading 0 or 0o there is no doubt.
    assert_eq!(get("420").octal, "420");
    assert!(!noted(&get("0420"), "decimal") && !noted(&get("0o420"), "decimal") && !noted(&get("755"), "decimal"));
    // One class only.
    assert!(error("r-x").contains("only one class (octal digit 5)"));
    assert!(error("rwx").contains("only one class (octal digit 7)"));
    // A leading hyphen: file type or missing permission; a removal or a mode.
    assert!(error("-rwxr-xr-").contains("one permission letter is missing"));
    assert_eq!((get("--x--x--x").octal.as_str(), get("---x--x--x").octal.as_str()), ("111", "111"));
    assert!(error("-w").contains("Put it in change"));
    assert!(error("-rwx").contains("in change"));
    // Binary digits are octal digits too.
    assert!(error("111101101").contains("looks like binary. Write the mode in octal: 755"));
    // A thousands separator, or two modes.
    assert!(error("1,755").contains("separator"));
    assert!(error("755 644").contains("only one mode"));
    // The hyphen in g=r-x.
    let p = changed("", "777", "g=r-x", "").unwrap();
    assert_eq!(p.octal, "747");
    assert!(noted(&p, "write g=rx"));
    assert!(!noted(&changed("", "777", "g=rw-", "").unwrap(), "not a gap"));
    // No class: +w is not a+w.
    let p = changed("", "644", "+w", "").unwrap();
    assert_eq!(p.octal, "644");
    assert!(noted(&p, "here 022, which holds back group write, others write") && noted(&p, "assumption"));
    // File or directory.
    assert!(noted(&changed("", "644", "a+X", "").unwrap(), "For a directory the result is 755"));
    assert!(noted(&changed("", "2755", "755", "").unwrap(), "For a directory the result is 2755"));
    // X in GNU chmod and in POSIX.
    assert!(noted(&changed("file", "755", "a-x,a+X", "").unwrap(), "would give 755"));
    // u=rwx alone leaves group and others open.
    assert!(error("u=rwx").contains("depends on it"));
    assert_eq!(get("u=rwx,g=rx,o=").octal, "750");
    // Dashes changed by a word processor.
    assert!(error("rw\u{2014}r\u{2014}r\u{2014}").contains("long dash"));
    assert!(change_error("u\u{2013}x").contains("long dash"));
}

#[test]
fn listings() {
    let p = get("  drwxrwsr-x+ 2 ann staff 4096 Jan  1 12:00 caf\u{e9} \n");
    assert_eq!((p.octal.as_str(), p.ls.as_str()), ("2775", "drwxrwsr-x"));
    assert!(noted(&p, "ACL") && noted(&p, "Read only drwxrwsr-x+"));
    assert_eq!(get("-rw-r--r--. 1 root root 0 f").octal, "644");
    assert_eq!(get("-rw-r--r--@").octal, "644");
    assert_eq!(get("rwx r-x r--").octal, "754");
    assert_eq!(get("crw--w----").file_type, "character device");
    assert!(noted(&get("lrwxrwxrwx"), "not used"));
    assert!(changed("", "lrwxrwxrwx", "u+x", "").unwrap_err().contains("follows"));
    assert!(error("-rw-r--r-- a\n-rwxr-xr-x b").contains("one mode at a time"));
}

#[test]
fn errors_help() {
    for (mode, part) in [
        ("", "Enter a mode"),
        ("758", "8 in \"758\" is not an octal digit"),
        ("0o9", "not an octal digit"),
        ("0o", "no digits after 0o"),
        ("77777", "too large"),
        ("10755", "too large"),
        ("99999999999999999999", "not an octal digit"),
        ("77777777777777777777", "too large"),
        ("0x1ed", "In octal it is 755"),
        ("0b111", "binary"),
        ("RWXR-XR-X", "Use small letters"),
        ("rwxrwsrws", "sticky bit is t"),
        ("rwtrwxrwx", "setuid and setgid are s"),
        ("rwxrxwrwx", "place 5 of the nine letters (group) can be w or -"),
        ("xrwxr-xr-x", "not a file type"),
        ("rwxrwxrw", "has 8 characters"),
        ("u=rwx,,g=rx", "The symbolic mode \"u=rwx,,g=rx\" has a comma"),
        ("chmod 755 file", "without the word chmod"),
        ("rwxr-xr-x file", "without a file name"),
        ("-755", "Put it in change"),
        ("\u{65e5}\u{672c}\u{8a9e}", "is not a mode"),
        ("7\u{e9}5", "not an octal digit"),
        ("rw\u{e9}r-xr-x", "is not a mode"),
    ] {
        let e = error(mode);
        assert!(e.contains(part), "{mode}: {e}");
    }
    for (change, part) in [
        ("rwxr-xr-x", "complete list of permissions"),
        ("u", "has no +, - or ="),
        ("x+u", "not valid at \"x\""),
        ("U+x", "Use small letters"),
        ("u+x go-w", "Separate the clauses"),
        ("u+x,", "comma without a clause"),
        ("u+7", "number may only follow"),
        ("u+\u{e9}", "not valid at \"\u{e9}\""),
        ("788", "not an octal digit"),
        ("100644", "too large"),
    ] {
        let e = change_error(change);
        assert!(e.contains(part), "{change}: {e}");
    }
    assert!(changed("", "644", "+x", "888").unwrap_err().contains("not an octal digit"));
    assert!(changed("", "644", "+x", "1022").unwrap_err().contains("000 to 777"));
    assert!(changed("folder", "644", "", "").unwrap_err().contains("auto, file or directory"));
    assert!(changed("file", "drwxr-xr-x", "", "").unwrap_err().contains("this is a directory"));
    assert!(changed("directory", "-rwxr-xr-x", "", "").unwrap_err().contains("this is a file"));
}

#[test]
fn limits() {
    let line = |n: usize| format!("-rw-r--r-- {}", "\u{e9}".repeat(n - 11));
    assert_eq!(get(&line(MAX_MODE_CHARS)).octal, "644");
    assert!(error(&line(MAX_MODE_CHARS + 1)).contains("1001 characters; the limit is 1000"));
    assert_eq!(changed("", "0", &"+x".repeat(100), "").unwrap().change.unwrap().steps.len(), 100);
    assert!(change_error(&"+".repeat(201)).contains("the limit is 200"));
    let full = |n: usize| format!("{}u=,g=", "a=r-x,".repeat((n - 5) / 6));
    let p = get(&full(197));
    assert_eq!(p.octal, "004");
    assert_eq!(p.notes.iter().filter(|n| n.contains("not a gap")).count(), 1);
    assert!(error(&full(203)).contains("The symbolic mode has 203 characters; the limit is 200"));
}

#[test]
fn parts_and_remarks() {
    let p = changed("directory", "4754", "", "").unwrap();
    assert_eq!((p.octal_four_digits.as_str(), p.classes[1].sum.as_str(), p.classes[0].letters.as_str()), ("4754", "4 + 1", "rws"));
    assert_eq!(p.command, "chmod 4754 DIRECTORY");
    assert!(p.bits[3].meaning.contains("list the names"));
    assert!(noted(&get("4644"), "Capital S in the owner part"));
    assert!(noted(&get("2644"), "Capital S in the group part"));
    assert!(noted(&get("1754"), "Capital T"));
    assert!(noted(&get("666"), "Others have write permission"));
    assert!(noted(&get("drwxrwxrwx"), "sticky bit (1777)"));
    assert!(!noted(&get("drwxrwxrwt"), "Every user"));
    assert!(noted(&get("drwxrwxrwt"), "chmod 01777 clears"));
    assert!(noted(&get("drw-------"), "without execute"));
    assert!(noted(&get("077"), "The owner lacks") && noted(&get("705"), "The group lacks"));
    assert!(get("644").notes.is_empty());
    assert!(noted(&changed("", "644", "u+x", "027").unwrap(), "umask was not used"));
    assert_eq!(get("000").report().contains("No bit is set"), true);
}

#[test]
fn steps() {
    let c = changed("", "664", "u+x, go-w", "").unwrap().change.unwrap();
    assert_eq!((c.from_octal.as_str(), c.from_symbolic.as_str()), ("664", "rw-rw-r--"));
    let lines: Vec<String> = c.steps.iter().map(|s| format!("{} {} {}", s.action, s.octal, s.effect)).collect();
    assert_eq!(lines, ["u+x 764 adds owner execute", "go-w 744 removes group write"]);
}

/// The tick boxes keep the way the mode is written.
#[test]
fn tick_boxes() {
    assert_eq!(mode_bits("drwxr-sr-x", ""), Some(0o2755));
    assert_eq!(mode_bits("nonsense", ""), None);
    assert_eq!(with_bits("", 0o400), "400");
    assert_eq!(with_bits("755", 0o4755), "4755");
    assert_eq!(with_bits("rwxr-xr-x", 0o754), "rwxr-xr--");
    assert_eq!(with_bits("drwxr-xr-x 2 a b c", 0o1777), "drwxrwxrwt");
    assert_eq!(with_bits("nonsense", 0), "000");
}
