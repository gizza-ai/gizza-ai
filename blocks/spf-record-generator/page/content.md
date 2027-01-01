## Examples

| You want to | Choices | Record |
|---|---|---|
| send with Google Workspace | Google Workspace | `v=spf1 include:_spf.google.com ~all` |
| send with Microsoft 365 and one server | Microsoft 365, address `192.0.2.10` | `v=spf1 ip4:192.0.2.10 include:spf.protection.outlook.com ~all` |
| send only from your own mail servers | mail servers, `-all` | `v=spf1 mx -all` |
| protect a domain without mail | the domain sends no mail | `v=spf1 -all` |

**Worked example:** `example.com` has the record `v=spf1 mx include:_spf.google.com ~all`, and a newsletter service asks you to add `include:_spf.example.net`. Paste the record into the field for the existing one, and write `_spf.example.net` into the includes. The result is `v=spf1 mx include:_spf.google.com include:_spf.example.net ~all`. It needs at least 3 of 10 DNS lookups, and it replaces the old record.

## Before you publish

- **One record per domain.** If two TXT records start with `v=spf1`, every check fails. Paste the record you have, and replace it with the result. If there are two already, paste both, one per line, and they become one.
- **Every server that sends.** Think of the mail program, newsletters, invoices, the shop, the website and the ticket system. Take the include of a provider from its documentation. The two presets are the names as of January 2027; check the provider's current documentation there too.
- **Subdomains need their own record.** The record of `example.com` does not count for `news.example.com`.
- **The return path counts,** not the From line. A newsletter service often uses its own domain there; then your SPF record is not asked at all.

## Which ending to choose

| Ending | Mail from other servers | When |
|---|---|---|
| `~all` | suspicious, usually delivered | the start, and the default |
| `-all` | may be refused | when DMARC reports have shown for some weeks that all your own mail passes |
| `?all` | no statement | hardly ever: it does not protect |
| `+all` | allowed | never: everybody can send as you. Only written if you choose it by name |
| redirect | the record of another domain decides | many domains with the same senders |

"Automatic" keeps the ending of an existing record, and otherwise writes `~all`. A redirect and an ending exclude each other, because receivers ignore a redirect next to `all`. Choosing both is an error.

## What counts as a DNS lookup

A record may cause 10 lookups at most. With more, receivers return `permerror`.

| Term | Lookups |
|---|---|
| `include:`, `redirect=` | 1, plus those inside the record of that domain |
| `a`, `a:`, `mx`, `mx:`, `ptr`, `exists:` | 1 |
| `ip4:`, `ip6:`, `all` | 0 |

This tool counts the terms it writes. It cannot see the lookups inside an include, so it says "at least". It warns from 8 on, and refuses more than 10. New addresses are written in front of the other new senders, because they cost nothing.

## How your input is read

- **Addresses:** `192.0.2.10` and `192.0.2.0` are single addresses. `192.0.2.5/24` becomes the whole network `192.0.2.0/24`, with a note. Ranges with a hyphen, network masks, ports, IPv4 addresses in IPv6 form and `/0` are refused.
- **Lists:** put commas, spaces or line breaks between the entries. Entries that are there twice are written once.
- **Domain:** you can leave it empty; the name of the record is then `@`. `https://example.com/` and `jane@example.com` are read as their domain, with a note.
- **Existing record:** its terms keep their order and their signs. A term after `all` is refused, because it has no effect today, and only you know whether it should have one. `ptr` is kept, with a warning that it is outdated.
- **Macros** such as `%{i}` in includes, the redirect and an existing record are passed on untested.

## Limits

- DNS is not queried. The tool does not see your current record, and does not check whether the names exist. Includes are not replaced by addresses.
- At most 30 terms, not counting `v=spf1` and the ending. Each list may have 5,000 characters, an existing record 10,000, and a domain 253.
- You get a warning if name and value together have more than 450 characters, because larger DNS answers can get lost.
- You also get a warning from 3 terms with `a` or `mx` on. If those servers have no IPv6 address, a sender with IPv6 causes an empty DNS answer for each, and more than 2 give `permerror`.
- International domain names are changed to their `xn--` form.
- The zone file line has a TTL of 3600 seconds. Values over 255 characters are split into quoted parts there.
- DKIM and DMARC need records of their own. The rules are those of [RFC 7208](https://www.rfc-editor.org/rfc/rfc7208.html).

## FAQ

<details>
<summary>Should I use ~all or -all?</summary>

Start with `~all`. Then a sender you forgot does not lose its mail. Collect DMARC reports, and move to `-all` when all your own mail has passed for some weeks. Some receivers refuse mail that fails with `-all` before they look at DKIM, so forwarded mail can be lost.

</details>

<details>
<summary>Where do I enter the record?</summary>

At your DNS provider, as a TXT record. For the main domain the name is `@` or empty; for a subdomain it is the part in front of the domain. Enter the value without quotation marks. The line with quotes is for zone files.

</details>

<details>
<summary>How do I add a second provider?</summary>

Put its include into the record you have; do not add a second record. Paste the record into the field for the existing one, choose the new provider, and publish the result in place of the old record.

</details>

<details>
<summary>What can I do about more than 10 lookups?</summary>

Remove services you no longer use. Replace `a` and `mx` by the addresses of the servers. Or let a service send from a subdomain, such as `news.example.com`, which has its own record and its own 10 lookups.

</details>

<details>
<summary>Is SPF enough against forged mail?</summary>

No. SPF only checks the return path, which readers do not see. DMARC connects it with the address in the From line and tells receivers what to do. Use SPF together with DKIM and DMARC.

</details>

<details>
<summary>Is my domain sent anywhere?</summary>

No. The record is made in your browser, and no DNS query is made.

</details>
