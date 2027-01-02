## Examples

| Record | Result |
|---|---|
| `v=DMARC1; p=reject; rua=mailto:dmarc@example.com` | Valid, failing mail is refused |
| `v=DMARC1; p=reject; sp=none` | Valid, but subdomains are not protected |
| `v=DMARC1; p=reject; pct=25` | Valid, but newer receivers ignore `pct` |
| `v=DMARC1; p=reject; pct=25%` | Not valid: `pct` is a whole number |
| `v=dmarc1; p=reject` | Not valid: the version is case-sensitive, so the record is ignored |
| `v=DMARC1 p=reject` | Not valid: a semicolon is missing |
| `v=DMARC1; p=none; rua=dmarc@example.com` | Not valid: the address needs `mailto:` |

**Worked example:** `v=DMARC1; p=reject; sp=quarantine; t=y`. The domain asks for `reject`, but `t=y` is test mode, which lowers every policy by one level. So receivers put failing mail from the domain in the spam folder (`quarantine`), and do nothing about failing mail from its subdomains (`none`).

## Which rules are used

DMARC got a new standard in May 2026: [RFC 9989](https://www.rfc-editor.org/rfc/rfc9989.html), known before as DMARCbis. It replaced RFC 7489. Your record still starts with `v=DMARC1`, but some tags changed:

| Tag | Values | Meaning |
|---|---|---|
| `v` | `DMARC1` | must be first, in capitals |
| `p` | `none`, `quarantine`, `reject` | policy for the domain |
| `sp` | same | policy for subdomains; without it, `p` counts |
| `np` | same | **new:** policy for subdomains that do not exist; without it, `sp` or `p` counts |
| `rua` | `mailto:` addresses, with commas | where daily statistics go |
| `ruf` | same | where reports about single messages go; most receivers send none |
| `adkim`, `aspf` | `r`, `s` | relaxed or strict match of the DKIM or SPF domain |
| `fo` | `0`, `1`, `d`, `s`, with colons | when to send reports to `ruf`; `0` and `1` exclude each other |
| `t` | `y`, `n` | **new:** test mode, one policy level lower |
| `psd` | `y`, `n`, `u` | **new:** `y` is only for public suffixes such as `co.uk` |
| `pct` | 0 to 100 | **dropped:** share of failing mail that gets the policy |
| `rf`, `ri` | `afrf`, seconds | **dropped:** report format and interval |

Dropped tags do not make a record invalid, but newer receivers ignore them. Their values are still checked by the old rules.

## What you can paste

- **The record itself,** with or without quotes, or a line from a zone file, `dig` or `nslookup`, also with parentheses and comments. Other quoted TXT records are left out, with a note.
- **Several quoted parts** are joined without a space, as DNS does. If two tags run together that way, a warning says so.
- **One record at a time.** Two DMARC records are refused: at the same name, receivers discard both.
- **Line breaks** next to a semicolon or comma are read as a space, with a note. Any other line break is refused, because it is not clear what it stands for.
- **A backslash before a semicolon** (`\;`) is read as a plain semicolon, with a warning. It belongs only in zone files.
- **A name in front** is checked too. The record belongs at `_dmarc.example.com`, not at `example.com`.
- **The domain** is optional. With it, you see where to publish the record and which report addresses are at another organization.

## Limits

- DNS is not queried. The tool cannot see whether a domain publishes this record, whether there is a second one at the same name, or whether an external report address is authorized.
- Whether two names belong to the same organization is judged by the names. If one is inside the other, such as `mail.example.com` and `example.com`, they count as one organization. If they only share a parent, such as `one.co.uk` and `two.co.uk`, the result says "if".
- It does not check SPF or DKIM, and a policy is only a request: receivers decide.
- A warning starts at more than 255 characters without quotes or in one quoted part.
- At most 10,000 characters. At most 50 tags, 50 findings and 20 report addresses are listed.
- International domain names must be in their `xn--` form.

## FAQ

<details>
<summary>Should I still use pct?</summary>

No. RFC 9989 dropped it, because receivers applied values between 0 and 100 very differently. Newer receivers ignore `pct=25` and apply the policy to all failing mail. For a careful start, use `p=none` with a `rua` address, then `p=quarantine`, or test mode with `t=y`. Receivers that still follow the old standard ignore `t`; adding `pct=0` tells them nearly the same.

</details>

<details>
<summary>Does p=none protect my domain?</summary>

No. It only asks for reports, and mail that fails is still delivered. It is the right first step: read the reports until all your own mail passes, then change to `quarantine` or `reject`. Without a `rua` address, `p=none` does nothing.

</details>

<details>
<summary>What happens without a p tag?</summary>

With a usable `rua` address, receivers act as if you wrote `p=none`. Without one, they do not apply DMARC at all, so the tool reports an error. The same happens if `p`, `sp` or `np` has a value that does not exist: one typing mistake in `sp` also switches off `p=reject`.

</details>

<details>
<summary>Why do reports to another domain need a DNS record?</summary>

Otherwise anybody could flood a stranger with reports. If `example.com` sends its reports to `reports.example.net`, that domain must have a TXT record with `v=DMARC1;` at `example.com._report._dmarc.reports.example.net`. Report services normally have one for all customers. You can paste such a record here too, with its name in front.

</details>

<details>
<summary>What does !10m after an address mean?</summary>

A size limit for reports: 10 megabytes. The units are `k`, `m`, `g` and `t`; without a letter the number counts bytes. RFC 9989 dropped these limits, so newer receivers ignore them. Remove it.

</details>

<details>
<summary>Is p=reject right for every domain?</summary>

RFC 9989 advises against it if your users post to mailing lists, because lists often change messages, and such mail can then be refused. It also says that a domain with `p=reject` must sign its mail with DKIM, and not rely on SPF alone.

</details>

<details>
<summary>Is my record sent anywhere?</summary>

No. It is checked in your browser, and no DNS query is made either.

</details>
