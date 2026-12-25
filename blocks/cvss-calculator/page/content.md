## Example

`CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H/E:P/RL:O/RC:C` gives:

- **Base score 9.8 (Critical):** anyone on the network can attack, without an account and without help from a user, and gets full control.
- **Temporal score 8.8 (High):** there is only proof-of-concept code (E:P) and an official fix (RL:O), and the report is confirmed (RC:C).

## What you can enter

Paste one vector, or pick a value for each of the 8 base metrics. The vector and the lists follow each other.

| Base metric | Values |
|---|---|
| AV, Attack Vector | N Network, A Adjacent, L Local, P Physical |
| AC, Attack Complexity | L Low, H High |
| PR, Privileges Required | N None, L Low, H High |
| UI, User Interaction | N None, R Required |
| S, Scope | U Unchanged, C Changed |
| C, I, A: Confidentiality, Integrity, Availability | H High, L Low, N None |

| Temporal metric (optional) | Values |
|---|---|
| E, Exploit Code Maturity | X Not Defined, U Unproven, P Proof-of-Concept, F Functional, H High |
| RL, Remediation Level | X Not Defined, O Official Fix, T Temporary Fix, W Workaround, U Unavailable |
| RC, Report Confidence | X Not Defined, U Unknown, R Reasonable, C Confirmed |

The environmental metrics are optional too: CR, IR and AR (X, L, M, H), and the modified base metrics MAV, MAC, MPR, MUI, MS, MC, MI and MA (the base values or X).

- The metrics can be in any order. The result shows the vector in the standard order, without the Not Defined (X) ones.
- Each metric may be there only once. A repeated, unknown or incomplete metric is an error, and so is a missing base metric.
- Without the label `CVSS:3.1/` the vector is read as v3.1, and small letters are read as capitals. A note says so.
- Enter only the vector, without a score or other text around it, at most 300 characters.

## How the score is calculated

The tool follows the [CVSS v3.1 specification](https://www.first.org/cvss/v3-1/specification-document) of FIRST:

- **Exploitability** = 8.22 × AV × AC × PR × UI
- **ISS** = 1 − (1 − C) × (1 − I) × (1 − A)
- **Impact** = 6.42 × ISS, or with a changed scope 7.52 × (ISS − 0.029) − 3.25 × (ISS − 0.02)^15
- **Base score** = Impact + Exploitability, times 1.08 with a changed scope, at most 10, rounded up to one decimal. Without impact it is 0.
- **Temporal score** = Base score × E × RL × RC, rounded up to one decimal

With a changed scope, Privileges Required has other weights: Low is 0.68 instead of 0.62, and High is 0.5 instead of 0.27. Rounding up uses whole numbers, as the specification advises, so that 4.0 does not become 4.1 through a tiny calculation error.

| Score | Severity |
|---|---|
| 0.0 | None |
| 0.1 to 3.9 | Low |
| 4.0 to 6.9 | Medium |
| 7.0 to 8.9 | High |
| 9.0 to 10.0 | Critical |

## Limits

- Only v3.1 is calculated. **v2 and v4.0 vectors are refused**, because their scores come from other formulas and tables.
- The tool does not look up a CVE. Copy the vector from the advisory.
- CVSS measures how severe a vulnerability is, not how large the risk is for you.

## FAQ

<details>
<summary>Can I use a CVSS v3.0 vector?</summary>

Yes, if it has no environmental metrics. The base and temporal scores are the same in v3.0 and v3.1 for every vector, although some v3.0 calculators show a temporal score 0.1 higher, because of how they round. The environmental formula is different, so a v3.0 vector with those metrics is refused. Change the label to `CVSS:3.1/` if you want the v3.1 score.

</details>

<details>
<summary>Why is the temporal score the same as the base score?</summary>

The vector has no temporal metrics, or they are all Not Defined (X). Those count as 1, so the score does not change. Temporal metrics can only keep the score or lower it.

</details>

<details>
<summary>When do I get an environmental score?</summary>

When at least one environmental metric is set to something other than X. They describe your own situation, such as CR:H if confidentiality matters a lot to you, or MAV:L if the system cannot be reached over the network. Other calculators may show an environmental score without such metrics. It can then be 0.1 away from the temporal score, because the formula is slightly different.

</details>

<details>
<summary>Why is my vector refused?</summary>

The message names the part that is wrong. Common reasons are a missing base metric, a metric that is there twice, a slash at the end, a score such as `9.8/` before the vector, or a v2 value such as `C:P`.

</details>

<details>
<summary>What does Scope: Changed mean?</summary>

An attack on the vulnerable part also harms something that another authority protects. An example is breaking out of a browser's sandbox and reaching the operating system. The same metrics usually score higher with a changed scope.

</details>
