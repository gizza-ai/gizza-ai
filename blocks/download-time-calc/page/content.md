## How to use it

Fill in two fields and leave the third empty. The empty one is calculated.

- **Size** and **speed** give the time that a download, upload, copy or backup takes.
- **Size** and **time** give the speed that you need.
- **Speed** and **time** give the amount of data that fits.

With only a **size** you get a list of times at common line speeds. With all three filled in, the result says whether the transfer fits in the time, and which speed it needs if it does not.

Always add the unit. The result shows the size and the speed in both bits and bytes, so you can check that they were read as you meant them.

## Example

A game of 50 GB on a 100 Mbit/s line:

- 50 GB = 50,000,000,000 bytes = 400,000,000,000 bits
- 400,000,000,000 ÷ 100,000,000 bits per second = 4,000 seconds
- 4,000 seconds = 1 h 6 min 40 s

If the 50 GB was read in Windows, it is really 50 GiB, and the download takes about 1 h 11 min 35 s. A note under the result tells you this.

## Units

| Written as | Meaning |
| --- | --- |
| kB, MB, GB, TB, PB, EB | bytes, in powers of 1000 |
| KiB, MiB, GiB, TiB, PiB, EiB | bytes, in powers of 1024 |
| kbit, Mbit, Gbit, Tbit | bits, in powers of 1000 |
| Mbit/s, Mbps, Mb/s | megabits per second, as internet plans are sold |
| MB/s, MBps | megabytes per second, 8 times as much as Mbit/s |

Speeds can also be per minute, hour or day, such as `10 GB/h` or `2 TB/day`.

Some notations do not say clearly whether they are bits or bytes:

- `100 mbps`, `100 mb/s` and `100 megs` as a speed are read as megabits per second. A note gives the answer for megabytes.
- `50 gb` and `50 gigs` as a size are read as gigabytes. `50 Gb`, with a capital G and a small b, is read as gigabits. A note gives the answer for the other one.
- `100 MBPS`, all in capitals, is refused. Write `100 Mbit/s` or `100 MB/s`.

## Times

`1 h 30 min`, `90 min`, `45 s`, `2 days`, `1h30` and `1:30:00` all work. `1:30` is read as 1 hour 30 minutes, and a note gives the answer for 1 minute 30 seconds. `1.30 h` is decimal hours, which is 1 h 18 min. Months and years are refused, because they differ in length.

## Limits

- One value per field, at most 60 characters, without other words. A number without a unit is an error.
- Size from 1 bit to 1000 EB, speed from 1 bit/s to 1 Ebit/s, time from 1 ms to 36,500 days.
- The calculation is exact. Shown values are rounded to about 6 digits, and times from one minute up to whole seconds; "about" and ≈ mark a rounded value.
- The result is for the full speed all the time. Real transfers usually take longer.
- It does not measure your connection, and it does not cover the price of data or compression.

## Questions

<details>
<summary>Why does my 100 Mbit/s line download only about 12 MB per second?</summary>

Internet speeds are sold in bits and programs show bytes. One byte is 8 bits, so 100 Mbit/s is at most 12.5 MB/s. Protocol overhead takes off a little more.

</details>

<details>
<summary>What is the difference between GB and GiB?</summary>

1 GB is 1,000,000,000 bytes and 1 GiB is 1,073,741,824 bytes, about 7% more. Windows counts in GiB but writes GB. For a size that you read in Windows, enter GiB here.

</details>

<details>
<summary>My plan says 100/20. Which speed do I enter?</summary>

The first number is usually the download speed and the second the upload speed. Enter `100 Mbit/s` for a download, and `20 Mbit/s` for an upload or an online backup.

</details>

<details>
<summary>Why does the real download take longer?</summary>

Part of the line is used for addressing and checking the data, other devices share the connection, and the server, the Wi-Fi or the disk can be slower than your line. For a better estimate, enter the speed that a download really shows, usually in MB/s.

</details>

<details>
<summary>How long does 1 TB take?</summary>

At full speed, 1 TB takes 22 h 13 min 20 s at 100 Mbit/s, and 2 h 13 min 20 s at 1 Gbit/s.

</details>
