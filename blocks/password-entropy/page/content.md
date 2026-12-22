## Check password strength in your browser

Type or paste a password to see its estimated **entropy in bits**, a strength
rating, a rough **crack-time** estimate, and any weaknesses. Everything runs
locally in your browser — **your password is never uploaded or stored**.

### How the estimate works

- **Entropy ≈ length × log2(alphabet size)** where the alphabet is the set of
  character types you used (lowercase 26 + uppercase 26 + digits 10 + symbols 33
  …). More types and more length = more bits.
- **Rating:** under 28 bits Very weak, 36 Weak, 60 Fair, 128 Strong, above that
  Very strong.
- **Crack time** assumes a fast offline attacker (~10 billion guesses/second).

### Weakness flags

- Shorter than 8 characters
- Uses only one type of character
- Is (or contains) a very common password
- A single repeated character, or a sequential run like `1234` / `abcd`

This is a **heuristic** estimate of guessability, not a guarantee — a long,
random passphrase from a password manager is always the safest choice.

## FAQ

<details>
<summary>Is it safe to type a real password in here?</summary>

The analysis runs entirely in your browser via WebAssembly — the password is
never uploaded, logged, or stored. That said, the cautious habit is to test a
*similar* password (same length and character mix) rather than the exact one
you use.

</details>

<details>
<summary>Why does "P@ssw0rd123!" score so low?</summary>

Crackers try common passwords and their usual variations (capitals, `@` for `a`,
`0` for `o`) first, so a known word counts as one guess from a wordlist rather
than eight random characters. Runs such as `1234`, `qwerty` or `aaaa` are treated
the same way. The built-in wordlist is short, so a low score is reliable but a
high score still assumes you did not pick a dictionary word or a personal detail.

</details>

<details>
<summary>What attack speed does the crack-time estimate assume?</summary>

An offline attacker making 10 billion (10^10) guesses per second, finding the
password after searching half the keyspace on average. Anything at or above
about 200 bits is simply reported as "centuries (effectively uncrackable)".

</details>

<details>
<summary>Do spaces, emoji, or accented characters help?</summary>

Yes — a space adds 1 to the alphabet-size estimate, and any non-ASCII
character (emoji, accents, CJK) adds a generous 100, on top of the 26 + 26 +
10 + 33 for lowercase, uppercase, digits, and symbols. Length still matters
more than any single exotic character.

</details>
