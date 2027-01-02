## How to use it

Paste your list, one entry per line. IPv4 and IPv6 can be mixed. The result covers exactly the addresses you gave, with the fewest CIDR blocks.

| Entry | Write |
|---|---|
| CIDR block | `192.168.0.0/24`, `2001:db8::/32` |
| Single address | `10.0.0.5`, `2001:db8::1` |
| Range | `10.0.0.5-10.0.0.20`, or `10.0.0.5-20` for short |
| Address with mask | `10.0.0.0 255.0.0.0`, `10.0.0.0 0.255.255.255`, `10.0.0.0 netmask 0xff000000` |
| Wildcard | `10.0.0.*` |

Networks in the second field are taken out of the result. Below the list you see which entries were duplicates, lay inside another entry or overlapped one, and which could not be read.

To go back from blocks to addresses, choose "Every single address".

## Worked example

Merge 10.0.0.0/24, 10.0.1.0/24, 10.0.2.0/24 and 10.0.1.128/25:

1. 10.0.1.128/25 lies inside 10.0.1.0/24, so it adds nothing.
2. 10.0.0.0/24 and 10.0.1.0/24 are neighbours, and 0 is even, so together they are 10.0.0.0/23.
3. 10.0.2.0/24 could only join 10.0.3.0/24, which is not in the list. It stays.

The result is 10.0.0.0/23 and 10.0.2.0/24: 512 + 256 = 768 addresses.

## How input is read

- `10.0.0.5/24` has host bits set. It is read as 10.0.0.0/24, with a remark.
- An address without a prefix length is that single address (/32 or /128).
- `10.0.0.5-20` is a range up to 10.0.0.20, not a prefix length, with a remark.
- A port or a range of ports, as in `10.0.0.1:80-90`, is left out, with a remark.
- `10.0.0.5 to 10.0.0.20` is a range only without other text. In a rule such as `allow from 10.0.0.1 to 10.0.0.9` it is a source and a destination, so that line is refused.
- An arrow, as in `10.0.0.1 -> 10.0.0.9`, is not a range. Both addresses are entries, with a remark.
- A line with only two addresses in ascending order, such as `1.0.1.0,1.0.3.255`, is refused, because it can be the start and end of a range or two addresses. Write `1.0.1.0-1.0.3.255`, or put each address on its own line.
- List marks, quotes, and firewall or route text around one network are left out, such as `deny from 10.0.0.0/8` or `10.0.0.0/8 via 192.168.1.1`. The next hop behind `via`, `gw` or `ip route` is not merged.
- Comments behind `#` or `//`, and lines that start with `#`, `;`, `//` or `!` and a space (as in a router configuration), are skipped.
- An address directly behind `!` or `-`, or behind a word such as `except`, is refused. Put it in the second field.
- A line with several addresses and other text is refused, because it is unclear which ones you mean. The text may begin a list, such as `allow from`, `name:` or `name =` before the addresses.
- An entry that cannot be read is listed with the reason, and the others are still merged.

## Limits

- Each list: up to 50,000 entries on at most 50,000 lines, and 4,000,000 bytes.
- Browsers are slow to show more than about 10,000 lines in a text field. Spaces instead of line breaks between the entries avoid that.
- The result: up to 100,000 CIDR blocks, or 65,536 single addresses. A larger result is an error, never a cut list. Ranges always fit.
- Up to 500 overlaps, unreadable entries and remarks are listed each. The counts are exact.
- Refused, because programs read them differently: numbers with a leading zero (`010.0.0.1`), short forms (`10/8`) and loose numbers behind an entry (`10.0.0.0 24`, `10.0.0.1-3,5`). Netmasks with gaps, such as `255.0.255.0`, are refused too.
- Not included: next hops, AS numbers, DNS names and the owner of an address.

## Questions

<details>
<summary>Why do 192.168.1.0/24 and 192.168.2.0/24 not become a /23?</summary>

A /23 must start at an even third number. 192.168.0.0/23 holds 0 and 1, and 192.168.2.0/23 holds 2 and 3. No single block holds exactly 1 and 2, so both stay.

</details>

<details>
<summary>Can I get one block for everything, even if it covers more?</summary>

Tick the box for a loose block. It is shown separately, with the number of addresses that are not in the result. For 192.168.1.0/24 and 192.168.2.0/24 that is 192.168.0.0/22, with 512 extra addresses. Check that number before you use such a block in a firewall.

</details>

<details>
<summary>How do I make a list of everything except some networks?</summary>

Enter `0.0.0.0/0` (and `::/0` for IPv6) in the first field and the exceptions in the second. VPN settings that only accept allowed networks need such a list. 0.0.0.0/0 without the three private networks is 31 blocks.

</details>

<details>
<summary>Why is the result longer than my list?</summary>

A range that does not start and end on block borders needs several blocks: 10.0.0.5-10.0.0.20 needs five. Taking a small network out of a large one also splits it: 10.0.0.0/8 without 10.1.0.0/16 is eight blocks. No shorter exact list exists.

</details>

<details>
<summary>Are IPv4 and IPv6 merged with each other?</summary>

No. They are separate, also for IPv4 addresses in IPv6 form such as `::ffff:10.0.0.0/104`. That entry stays IPv6, with a remark that shows the IPv4 form.

</details>
