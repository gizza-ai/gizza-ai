## Examples

**A caret range.** Enter `^1.2.3` and the versions `1.2.2`, `1.9.0` and `2.0.0`. The result:

- In npm the range means `>=1.2.3 <2.0.0-0`: at least 1.2.3 and below 2.0.0.
- `1.9.0` matches, and it is the highest match.
- `1.2.2` is too low, and `2.0.0` is too high.

**The same text in two dialects.** `1.2.3` matches only 1.2.3 in npm. In Cargo it means `^1.2.3`, so 1.3.0 matches too.

**A range with alternatives.** `>=1.2.0 <2.0.0 || 3.x` has two sets of comparators. A version must match one of them: 1.5.0 matches set 1, 3.1.0 matches set 2, and 2.4.0 falls between them.

## What ranges mean

| Range | In npm | In Cargo |
|---|---|---|
| `1.2.3` | exactly 1.2.3 | `>=1.2.3, <2.0.0-0` |
| `1.2` | `>=1.2.0 <1.3.0-0` | `>=1.2.0, <2.0.0-0` |
| `^1.2.3` | `>=1.2.3 <2.0.0-0` | the same |
| `^0.2.3` | `>=0.2.3 <0.3.0-0` | the same |
| `^0.0.3` | `>=0.0.3 <0.0.4-0` | the same |
| `~1.2.3` | `>=1.2.3 <1.3.0-0` | the same |
| `~1` | `>=1.0.0 <2.0.0-0` | the same |
| `1.2.*` | `>=1.2.0 <1.3.0-0` | the same |
| `1.2.3 - 2.3` | `>=1.2.3 <2.4.0-0` | not valid |
| `1.x \|\| 3.x` | either one | not valid |

The `-0` at the end is the lowest possible prerelease. `<2.0.0-0` leaves out 2.0.0 and also 2.0.0-beta.

In npm, a space between comparators means AND and `||` means OR. In Cargo, a comma means AND, and there is no OR.

### Ranges that are easy to read wrongly

The result has a note when you enter one of these:

- **`1.2.3-2.0.0`** is one version with the prerelease `2.0.0`. A range needs spaces: `1.2.3 - 2.0.0`.
- **`1.2.3 2.0.0`** means both at once, so nothing can match. Write `1.2.3 || 2.0.0`.
- **`>1.2`** starts at 1.3.0, not at 1.2.1. And `<=1.2` includes 1.2.9.
- **`1.2.3 ||`** matches every version, because npm reads the empty side as `*`.
- **`~>1.2`** is the same as `~1.2` in npm. In Ruby it goes up to 2.0. Python's `~=` differs in the same way.

## Prereleases

A version such as 1.3.0-beta is a prerelease. npm and Cargo accept it only if a comparator has the same three numbers and a prerelease. So `>1.2.3-alpha.3` accepts 1.2.3-alpha.7, but not 3.4.5-alpha.9. In npm, comparators count only within the same set.

Tick "Include prereleases" to compare prereleases like all other versions. This is the option `includePrerelease` of npm's library. Cargo has no such option.

## Order of versions

Your versions are listed by precedence, as semver.org 2.0.0 defines it:

1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-alpha.beta < 1.0.0-beta < 1.0.0-beta.2 < 1.0.0-beta.11 < 1.0.0-rc.1 < 1.0.0

Numbers in a prerelease compare as numbers, so beta.11 is higher than beta.2. Build metadata, such as `+sha.5114f85`, does not count.

## Limits

- At most 2,000 characters for the range, and 2,000 versions with 200,000 characters in total.
- A version needs three numbers. `1.2` is skipped, and the result says so. npm also accepts `v1.2.3`; Cargo does not.
- Numbers can go up to 9,007,199,254,740,991 in npm. Cargo requirements have at most 32 comparators.
- npm ranges follow the strict mode of its library, node-semver 7.8. Cargo follows the Rust crate semver 1.0.
- Not included: ranges of Python (PEP 440), Composer, Ruby and Maven, looking up the versions of a package, and lock files.

## FAQ

<details>
<summary>What is the difference between ^ and ~?</summary>

`^1.2.3` accepts new minor and patch versions: everything below 2.0.0. `~1.2.3` accepts only new patch versions: everything below 1.3.0.

</details>

<details>
<summary>Why does ^0.2.3 not accept 0.3.0?</summary>

The caret keeps the first number that is not zero. Before 1.0.0, a new minor version may break things, so `^0.2.3` stops at 0.3.0. And `^0.0.3` accepts only 0.0.3.

</details>

<details>
<summary>Why is my beta version not accepted?</summary>

Prereleases are left out unless the range names one with the same three numbers. To get the betas of 2.0.0, write `>=2.0.0-beta`, or add `|| >=2.0.0-beta` to your range in npm.

</details>

<details>
<summary>How do I test all versions of a package?</summary>

Run `npm view <package> versions --json` and paste the whole output into the versions field. Brackets, quotes and commas are ignored.

</details>

<details>
<summary>Does the highest match equal what npm install chooses?</summary>

Often, but not always. npm prefers the version tagged `latest` if it satisfies the range, and a lock file can hold an older one. This page only compares the versions you enter.

</details>
