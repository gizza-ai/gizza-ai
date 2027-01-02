## How to use it

Enter the addresses in the first field and the networks in the second, one per line. IPv4 and IPv6 can be mixed in both.

| Network as | Write |
|---|---|
| CIDR block | `192.168.1.0/24`, `2001:db8::/32` |
| Range | `10.0.0.5-10.0.0.20`, or `10.0.0.5-20` for short |
| Address with netmask | `10.0.0.0 255.0.0.0`, `10.0.0.0/255.0.0.0` |
| With a label | `10.0.0.0/8 office` |

For each address you see whether it is inside, in which networks, and which of those is the most specific. Below that are the addresses in no network, the number of addresses per network, and the networks that contain or overlap each other.

## Worked example

Is 192.168.1.130 in 192.168.1.128/26?

1. A /26 leaves 32 - 26 = 6 bits for hosts, so the block has 2^6 = 64 addresses.
2. It runs from 192.168.1.128 to 192.168.1.128 + 63 = 192.168.1.191.
3. 130 lies between 128 and 191, so the address is inside.

It is not in 192.168.1.0/25, which ends at 192.168.1.127.

## How input is read

- The first and last address of a block (network and broadcast address) are inside it.
- The most specific network is the one with the fewest addresses. For CIDR blocks that is the longest prefix. If several have the same size, the first in the list is named.
- `192.168.1.130/26` as a network has host bits set. It stands for 192.168.1.128/26, with a note.
- A network without a prefix length is a single address (/32 or /128), with a note.
- `10.0.0.5-20` is a range up to 10.0.0.20, not a prefix length, with a note.
- A wildcard mask such as `0.0.0.255` is accepted, with a note.
- In the address list, a port, brackets, a zone such as `%eth0`, a prefix length and text after the address are left out, with a note.
- Commas, semicolons and spaces between entries also work. Lines that start with `#`, `;` or `//` are skipped.
- An entry that cannot be read is listed with the reason, and the others are still tested.

## Limits

- Up to 5,000 addresses and 2,000 networks, and 500,000 bytes per list. Labels are cut to 100 characters.
- With more than 25,000 matches in total (fewer with long labels), each address lists only its most specific networks. The counts stay exact. At most 500 overlaps are listed.
- Numbers with a leading zero (`010.1.1.1`), short forms (`10/8`), wildcards (`10.0.0.*`) and plain integers are refused, because programs read them differently or not at all.
- Netmasks must be contiguous: `255.0.255.0` is refused. Masks are for IPv4 only.
- Two addresses on one line of the networks are refused. Put a hyphen between them for a range.
- Not included: DNS names, the location or owner of an address, listing all addresses of a network, and merging networks.

## Questions

<details>
<summary>Does 0.0.0.0/0 include IPv6 addresses?</summary>

No. It holds every IPv4 address and nothing else. For every IPv6 address add `::/0`. A rule list that has only `0.0.0.0/0` says nothing about IPv6.

</details>

<details>
<summary>What happens with ::ffff:192.0.2.1?</summary>

That is an IPv4-mapped IPv6 address: the IPv4 address 192.0.2.1 in IPv6 form, as servers often write it in logs. It is tested against the IPv4 and the IPv6 networks. Clear the checkbox to test it against the IPv6 networks only, as Python's `ipaddress` module does. An IPv4 address never matches an IPv6 network.

</details>

<details>
<summary>Why is 010.1.1.1 refused?</summary>

Some programs read a number with a leading zero as octal, so 010 is 8 to them and 10 to others. An allowlist that is read in two ways is a security problem. Write `10.1.1.1` or `8.1.1.1`.

</details>

<details>
<summary>An address is in several networks. Which one counts?</summary>

Routers use the longest prefix, which is the most specific network shown here. Firewalls often use the first rule that matches instead, so look at all matches and the order of your rules.

</details>

<details>
<summary>Can I check whether a whole network is inside another?</summary>

Enter both in the networks field. The list of overlaps says whether one is inside the other, covers the same addresses, or overlaps it partly. The address field needs at least one address; any will do.

</details>
