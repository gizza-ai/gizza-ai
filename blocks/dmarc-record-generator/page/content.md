## Examples

| You want to | Choices | Record |
|---|---|---|
| see who sends mail as your domain | policy none, one address | `v=DMARC1; p=none; rua=mailto:dmarc@example.com` |
| block forged mail | policy reject, one address | `v=DMARC1; p=reject; rua=mailto:dmarc@example.com` |
| block made-up subdomains already | none, subdomains that do not exist: reject | `v=DMARC1; p=none; np=reject; rua=mailto:dmarc@example.com` |
| try out reject | policy reject, test mode, pct 0 | `v=DMARC1; p=reject; rua=mailto:dmarc@example.com; t=y; pct=0` |

**Worked example:** the domain is `example.com`, the policy is none, and reports go to `reports@service.example.net`. The record `v=DMARC1; p=none; rua=mailto:reports@service.example.net` belongs at `_dmarc.example.com`. The address is at another organization, so the owner of `service.example.net` must also publish `v=DMARC1;` at `example.com._report._dmarc.service.example.net`. Without that, receivers send no reports there. You get both records.

## Before you publish

- **DMARC needs SPF or DKIM.** A message passes only if one of them passes for the domain in its From address. Without them, a strict policy blocks your own mail.
- **Start with none and a report address.** RFC 9989 advises a month with none, then a month with quarantine, before reject. The result has the record for each step, and what to look for in the reports before you go on.
- **One record per name.** Replace an old DMARC record. If there are two, receivers ignore both.
- **Main domain or subdomain.** The record of `example.com` also covers its subdomains. Make one for `news.example.com` only if it needs other settings; it then counts for that name alone.

## Which rules are used

The record follows [RFC 9989](https://www.rfc-editor.org/rfc/rfc9989.html) of May 2026, which replaced RFC 7489. It starts with `v=DMARC1`, and `p` comes second, because older receivers expect that. Settings that are the same as the default are not written, which keeps the record short.

| Tag | Meaning | If it is left out |
|---|---|---|
| `p` | policy for the domain | always written |
| `sp` | policy for subdomains | `p` counts |
| `np` | policy for subdomains that do not exist, new | `sp` or `p` counts |
| `rua` | where daily statistics go | no reports |
| `ruf`, `fo` | where reports about single messages go, and when | no reports |
| `adkim`, `aspf` | how exactly the DKIM and SPF domains must match | relaxed |
| `t` | test mode, new: one policy level lower | no test mode |
| `pct` | share of failing mail, dropped by RFC 9989 | 100% |

`pct` is only written if you enter a number. The dropped tags `rf` and `ri`, and `psd` for operators of public suffixes, are never written.

## Report addresses

- Write up to 10 addresses for each kind of report, with commas or line breaks between them. `mailto:` is added for you. Older receivers only have to support two.
- Characters that have a meaning in the record, such as `!`, are encoded. Write a comma that is part of an address as `%2C`, with `mailto:` in front.
- Whether an address belongs to another organization is judged by the Public Suffix List. So `one.github.io` and `two.github.io` count as two owners, and so do `one.co.uk` and `two.co.uk`.
- Most free mailboxes, such as gmail.com, do not accept reports about other domains. You get a warning for the best-known ones.

## Limits

- DNS is not queried. The tool does not see your current record, and does not check SPF, DKIM or whether the addresses work.
- A list of addresses may have at most 5,000 characters, and a domain 253, including `_dmarc`.
- International domain names are changed to their `xn--` form. The part of an address before the @ must be ASCII.
- The zone file line has a TTL of 3600 seconds. Values over 255 characters are split into quoted parts there.

## FAQ

<details>
<summary>Which policy should I choose?</summary>

Start with none and read the reports until all your own mail passes. Then move to quarantine, and after that to reject. If your users write to mailing lists, RFC 9989 advises against reject, because lists often change messages, and these can then be refused.

</details>

<details>
<summary>Where do I enter the record?</summary>

At your DNS provider, as a TXT record. The name is `_dmarc.example.com`. Many providers add your domain by themselves; there you enter only `_dmarc`. If you enter the full name there, the record ends up at `_dmarc.example.com.example.com`, where nobody looks for it. Leave out quotation marks in a web form.

</details>

<details>
<summary>Should I still use pct for a slow start?</summary>

No. Newer receivers ignore it, so `p=reject; pct=10` means reject for all failing mail there. Use none, then quarantine, or test mode. Test mode with `pct=0` tells new and old receivers nearly the same.

</details>

<details>
<summary>My domain sends no mail. What do I publish?</summary>

`v=DMARC1; p=reject; adkim=s; aspf=s`, and an SPF record `v=spf1 -all`. Then nobody can use the domain in forged mail. There is no real mail to lose, so you can skip the rollout. A report address is useful here too, but not needed.

</details>

<details>
<summary>What does quarantine do together with test mode?</summary>

The same as none: receivers are asked to act one level lower. Reject with test mode works like quarantine. Older receivers do not know test mode and apply the full policy, unless you also set pct to 0.

</details>

<details>
<summary>Is my domain sent anywhere?</summary>

No. The record is made in your browser, and no DNS query is made.

</details>
