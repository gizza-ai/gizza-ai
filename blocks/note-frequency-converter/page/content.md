## Examples

| You enter | A4 tuning | Result |
|---|---|---|
| `C4` | 440 | 261.6256 Hz, MIDI 60 |
| `C4` | 432 | 256.8687 Hz, MIDI 60 |
| `450 Hz` | 440 | A4, 38.91 cents sharp |
| `MIDI 61` | 440 | C#4 / Db4, 277.1826 Hz |
| `A4 +20 cents` | 440 | 445.1126 Hz |

## What you can enter

- **Notes** with their octave: `A4`, `F#3`, `Bb2`. Double signs (`C##4`, `Bbb3`), `♯` and `♭`, and pairs such as `C#4/Db4` work too. Small letters are fine.
- **Frequencies** from 1 to 100,000 Hz: `440`, `442.5 Hz`, `1.5 kHz`. Write large numbers without a separator: `1500`. `1,500` and `1 500` could also be two entries, so they are refused.
- **MIDI numbers** from 0 to 127, with the word MIDI: `MIDI 60`. A number alone is read as Hz.
- **Cents** after any entry, with a sign: `A4 +20 cents`, up to 1200 cents.
- **Several at once**, separated by commas, spaces or new lines. Put a space after commas between numbers.

Limits: 500 entries and 10,000 characters at a time, and an A4 tuning from 300 to 600 Hz. Ranges (`C4-E4`), chords and Helmholtz names (`c'`) are not read.

## How it works

The result is in twelve-tone equal temperament, the tuning of keyboards, guitars with frets and electronic instruments:

`frequency = A4 × 2^((n − 69) / 12)`

Here *n* is the MIDI number of the note; A4 is 69 and middle C is 60. Each semitone multiplies the frequency by about 1.0595, and twelve of them double it.

From a frequency, the formula runs backwards: `n = 69 + 12 × log2(frequency / A4)`. The nearest whole number is the note. The rest, times 100, is the distance in cents. A semitone has 100 cents, so the result is never more than 50 cents off. Exactly halfway, the upper note is named.

**Octave numbers change at C, not at A.** The note after B3 is C4. That is why Cb4 is the same key as B3, and B#3 the same as C4.

## Note frequencies at A4 = 440 Hz

In Hz. The columns are octaves; a piano goes from A0 to C8.

| Note | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| C | 16.35 | 32.70 | 65.41 | 130.81 | 261.63 | 523.25 | 1046.50 | 2093.00 | 4186.01 |
| C# / Db | 17.32 | 34.65 | 69.30 | 138.59 | 277.18 | 554.37 | 1108.73 | 2217.46 | 4434.92 |
| D | 18.35 | 36.71 | 73.42 | 146.83 | 293.66 | 587.33 | 1174.66 | 2349.32 | 4698.64 |
| D# / Eb | 19.45 | 38.89 | 77.78 | 155.56 | 311.13 | 622.25 | 1244.51 | 2489.02 | 4978.03 |
| E | 20.60 | 41.20 | 82.41 | 164.81 | 329.63 | 659.26 | 1318.51 | 2637.02 | 5274.04 |
| F | 21.83 | 43.65 | 87.31 | 174.61 | 349.23 | 698.46 | 1396.91 | 2793.83 | 5587.65 |
| F# / Gb | 23.12 | 46.25 | 92.50 | 185.00 | 369.99 | 739.99 | 1479.98 | 2959.96 | 5919.91 |
| G | 24.50 | 49.00 | 98.00 | 196.00 | 392.00 | 783.99 | 1567.98 | 3135.96 | 6271.93 |
| G# / Ab | 25.96 | 51.91 | 103.83 | 207.65 | 415.30 | 830.61 | 1661.22 | 3322.44 | 6644.88 |
| A | 27.50 | 55.00 | 110.00 | 220.00 | 440.00 | 880.00 | 1760.00 | 3520.00 | 7040.00 |
| A# / Bb | 29.14 | 58.27 | 116.54 | 233.08 | 466.16 | 932.33 | 1864.66 | 3729.31 | 7458.62 |
| B | 30.87 | 61.74 | 123.47 | 246.94 | 493.88 | 987.77 | 1975.53 | 3951.07 | 7902.13 |

## Common A4 tunings

| A4 | Compared with 440 Hz | Used for |
|---|---|---|
| 440 Hz | 0 | International standard (ISO 16) |
| 442 Hz | +7.85 cents | Many orchestras |
| 443 Hz | +11.76 cents | Some European orchestras |
| 435 Hz | −19.79 cents | French standard of 1859 |
| 432 Hz | −31.77 cents | Alternative tuning |
| 430.539 Hz | −37.63 cents | Middle C = 256 Hz |
| 415 Hz | −101.27 cents | Baroque music, about a semitone lower |

## FAQ

<details>
<summary>Is middle C called C3 or C4?</summary>

C4 in scientific pitch notation, and C3 in the manuals of Yamaha and some music programs. Both mean MIDI number 60, about 261.63 Hz. If your note names come from such a program, choose C3 in the menu, or every result will be an octave too low. The A at 440 Hz is then called A3.

</details>

<details>
<summary>What does "cents sharp" or "cents flat" mean?</summary>

Sharp is higher than the note, flat is lower. One cent is a hundredth of a semitone. Differences of about 5 cents are hard to hear in a melody, but they cause slow beats when two instruments play the same note.

</details>

<details>
<summary>Why are there two names for one note?</summary>

C# and Db are the same key on a piano and have the same frequency in equal temperament. Which name is right depends on the key of the music. Choose sharps or flats for the names found from a frequency; a note you type keeps its name.

</details>

<details>
<summary>How do I get all notes for 432 Hz?</summary>

Set the A4 tuning to 432 and enter the notes you need, or start with the example "One octave at A4 = 432 Hz". Every octave higher doubles the frequency.

</details>

<details>
<summary>Does my piano have exactly these frequencies?</summary>

Not quite. Tuners stretch the octaves a little, because piano strings have slightly raised overtones: the lowest notes are tuned lower and the highest ones higher than calculated.

</details>

<details>
<summary>Which B does the converter mean, the German or the English one?</summary>

The English one: B is a semitone below C. In German that note is H, and the German B is Bb here. An entry such as `H4` is refused with this hint.

</details>
