## Examples

| Record | Result |
|---|---|
| `v=spf1 mx ip4:192.0.2.0/24 -all` | Valid, 1 of 10 lookups, others fail |
| `v=spf1 include:_spf.example.com ~all` | Valid, at least 1 of 10 lookups, others softfail |
| `v=spf1 ipv4:192.0.2.1 -all` | Not valid: the mechanism is called `ip4` |
| `v=spf1 a:192.0.2.1 -all` | Not valid: an address needs `ip4`, not `a` |
| `v=spf1 include=example.com -all` | Valid, but the `=` makes receivers ignore the term |
| `v=spf1 mx +all` | Valid, but every server on the internet may send as you |

**Worked example:** `v=spf1 include:_spf.example.com mx ~all`, where the record of `_spf.example.com` is `v=spf1 a mx ~all`. The `include` is 1 lookup, the `a` and `mx` inside it are 2 more, and the `mx` of the record itself is 1. That makes 4 of 10.

## What counts as a DNS lookup

| Term | Lookups | Meaning |
|---|---|---|
| `include:domain` | 1, plus those in its record | senders that pass the SPF record of that domain |
| `a`, `a:domain` | 1 | the addresses of the domain |
| `mx`, `mx:domain` | 1 | the mail servers of the domain |
| `exists:domain` | 1 | matches if the name has an A record |
| `ptr` | 1 | reverse DNS name; should not be used any more |
| `redirect=domain` | 1, plus those in its record | that record decides if nothing matches |
| `ip4:`, `ip6:`, `all`, `exp=` | 0 | addresses, everybody else, explanation text |

With more than 10, receivers return `permerror`, and the check fails for every sender that no earlier term matched. Terms after `all` are not counted, and neither is `redirect` in a record with `all`, because receivers skip them.

## Qualifiers

| Sign | Result | Typical use |
|---|---|---|
| `+` or none | pass | servers that may send |
| `-` | fail | `-all`: nobody else may send |
| `~` | softfail | `~all`: others are suspicious |
| `?` | neutral | `?all`: no statement, no protection |

## What you can paste

- **The record itself,** with or without quotes, or a line from a zone file or `dig`, also with parentheses and comments. Other quoted TXT records in the input are left out, with a note.
- **Several quoted parts** are joined without a space, as DNS does. If two terms run together that way, a warning says so.
- **One record at a time.** Two SPF records are refused: on one domain they make every check fail.
- **On one line.** A record that is wrapped without quotes is refused, because the line break could stand for a space or for nothing.
- **Records behind `include` and `redirect`** go into the second field, one per line: the domain, a space and its record. You can get them with `dig TXT _spf.example.com`. Records inside those can be added the same way. Without them, the lookup count is only a minimum. Names with macros such as `%{d}` cannot be followed.

Some input is legal but probably not what you meant. It is read as written, and a warning or note says how: `include=example.com`, a comma inside a domain, `ip4:192.0.2.5/24` (the whole network, not one address), and a zone file line without quotes.

## Limits

- DNS is not queried. The tool cannot see whether a domain publishes this record, whether the names in it exist, or whether more than 2 lookups come back empty, which also gives `permerror`. An `mx` with more than 10 mail servers fails too.
- It does not test the address of a sender, and does not check DKIM or DMARC.
- A warning starts at 8 lookups, at more than 450 characters, at more than 255 characters without quotes, for private addresses, and for `+` ranges larger than /12 (IPv4) or /20 (IPv6). One quoted part over 255 characters is an error.
- At most 10,000 characters for the record and 50,000 for the records behind it. Counting stops at 100 lookups, and at most 100 terms and 50 findings are listed.
- International domain names must be in their `xn--` form.

## FAQ

<details>
<summary>How do I fix "too many DNS lookups"?</summary>

First remove every `include` of a service you no longer use, and `a` or `mx` terms for servers that do not send mail. Then replace the remaining `a` and `mx` terms with `ip4` and `ip6`, which need no lookup. You can also send a service's mail from a subdomain, which has its own record and its own limit.

</details>

<details>
<summary>Why does the result say "at least"?</summary>

Each `include` leads to another record, which can cause lookups of its own. Without DNS the tool cannot see it. Paste those records into the second field to get the full count. Terms with an error are not counted either.

</details>

<details>
<summary>Should I use ~all or -all?</summary>

`-all` says that no other server may send, and some receivers then reject such mail at once. `~all` only marks it as suspicious. Many domains start with `~all`, and change to `-all` when all their senders are listed. A domain that sends no mail at all uses `v=spf1 -all`.

</details>

<details>
<summary>Can a domain have two SPF records?</summary>

No. With two records that start with `v=spf1`, receivers return `permerror`. Put all terms into one record, with one `v=spf1` at the start and one `all` at the end.

</details>

<details>
<summary>What does permerror mean?</summary>

The record cannot be used: it has a syntax error, needs too many lookups, or there are two of them. What happens to the mail is up to the receiver, but SPF does not give a pass, so DMARC can only pass through DKIM.

</details>

<details>
<summary>Is my record sent anywhere?</summary>

No. It is checked in your browser, and no DNS query is made either.

</details>
