## Example

Four subnets in `192.168.1.0/24`:

```
Sales: 100
Wi-Fi: 50
Office: 25
Link: 2
```

| Name | Subnet | Mask | Hosts | Broadcast | Usable |
|---|---|---|---|---|---|
| Sales | `192.168.1.0/25` | `255.255.255.128` | `.1` to `.126` | `.127` | 126 |
| Wi-Fi | `192.168.1.128/26` | `255.255.255.192` | `.129` to `.190` | `.191` | 62 |
| Office | `192.168.1.192/27` | `255.255.255.224` | `.193` to `.222` | `.223` | 30 |
| Link | `192.168.1.224/30` | `255.255.255.252` | `.225` to `.226` | `.227` | 2 |

28 addresses stay free: `192.168.1.228/30`, `192.168.1.232/29` and `192.168.1.240/28`.

## How to enter your subnets

- **Network:** the address and its size, `192.168.1.0/24` or `192.168.1.0 255.255.255.0`. An address inside the network is moved to its start, with a note.
- **Hosts:** a name, a colon and a number. The name is optional. Commas or semicolons work instead of new lines, and so do two columns copied from a spreadsheet.
- **Count every device** that needs an address, including the router. The network and broadcast address are added for you.
- **Several of the same size:** `WAN: 3x 2` is three subnets of 2 hosts.
- **A size instead of a count:** `DMZ: /28`, or `Loopback: /32` for a single address.
- **Names that end in a number** need the colon: `VLAN 10: 50`.
- **Large numbers:** write `1500`. `1,500` could also be two subnets of 1 and 500, so it is refused where both are possible. Put a space after commas between numbers.
- **Spare addresses** are added to every host count and rounded up: with 20%, 50 hosts become 60. Sizes such as `/28` stay as they are, and so do links with 1 or 2 hosts if you choose /31 for them. Without that choice, write `/30` for a link: 2 hosts plus spare need a /29.

## How it works

A subnet with prefix length *n* has 2^(32 − n) addresses. The first is the network address and the last is the broadcast address, so two fewer are left for hosts. That is why 30 hosts fit a /27, which has 32 addresses, and 31 hosts need a /26.

Each request gets the smallest size that is large enough. The largest subnets are placed first, from the start of the network; equal sizes keep your order. Each subnet then starts at a multiple of its own size, as it must, and there are no gaps between them.

If something does not fit, the plan shows what has no room and which size of network would hold everything. Smaller subnets are still placed if they fit.

| Prefix | Mask | Usable hosts |
|---|---|---|
| /22 | 255.255.252.0 | 1,022 |
| /23 | 255.255.254.0 | 510 |
| /24 | 255.255.255.0 | 254 |
| /25 | 255.255.255.128 | 126 |
| /26 | 255.255.255.192 | 62 |
| /27 | 255.255.255.224 | 30 |
| /28 | 255.255.255.240 | 14 |
| /29 | 255.255.255.248 | 6 |
| /30 | 255.255.255.252 | 2 |

## Limits

- IPv4 only.
- Up to 500 subnets and 20,000 characters, with 40 characters per name. Spare addresses from 0 to 1000%, whole numbers.
- It always starts at the beginning of the network and does not know which addresses you already use. If a part is taken, enter a free part as the network.

## FAQ

<details>
<summary>What is VLSM?</summary>

Variable-length subnet masking: subnets of one network have different sizes. With one size for all, a link between two routers would take as many addresses as an office with 100 computers.

</details>

<details>
<summary>Why does the largest subnet come first?</summary>

A subnet can only start at a multiple of its size: a /25 at `.0` or `.128`, never at `.32`. If small subnets came first, the next large one would have to skip addresses to reach such a place.

</details>

<details>
<summary>When should I use a /31?</summary>

For a link between exactly two routers. RFC 3021 lets both addresses of a /31 be hosts, without a network or broadcast address, which saves half of a /30. Both devices have to support it.

</details>

<details>
<summary>Can I use the first and the last subnet?</summary>

Yes. RFC 950 from 1985 advised against them, but that rule is long out of date, and RFC 1878 already counts all of them. Only very old equipment needs a setting for it.

</details>

<details>
<summary>Does it work for AWS and Azure?</summary>

Yes, with one change: both keep five addresses in every subnet instead of two, so add 3 to each host count. The smallest subnet is a /28 on AWS and a /29 on Azure.

</details>
