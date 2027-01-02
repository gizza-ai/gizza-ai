## How to use it

1. Enter the **disks** of the array. Write equal disks as `6x4TB` or `4 TB x 6`, and different sizes as a list: `4, 4, 8 TB` or `2x4TB, 1x8TB`. One disk per line works as well.
2. Choose a **RAID level**, or compare all of them.
3. For RAID 50 and 60, you can set the **number of groups**. If you leave it empty, the fewest possible groups are used and a note says so. With one level chosen, the note also shows the capacity for other numbers.

Leave out hot spares: they wait outside the array and add no space.

## Example

Six disks of 4 TB in RAID 6:

- Two disks' worth of space holds parity: (6 − 2) × 4 TB = 16 TB.
- 16 TB is 16,000,000,000,000 bytes, or 14.55 TiB. Windows shows this as 14.55 TB.
- Any two disks may fail without losing data.

The same disks in RAID 10 give 12 TB (10.91 TiB). One disk may fail for certain, and three at best, if each failure is in a different pair.

## The levels

For *n* disks, each counted as the smallest size *s*, and *g* groups:

| Level | Fewest disks | Usable capacity | Disks that may fail |
| --- | --- | --- | --- |
| RAID 0 | 2 | n × s | none |
| RAID 1 | 2 | s | n − 1 |
| RAID 5 | 3 | (n − 1) × s | 1 |
| RAID 6 | 4 | (n − 2) × s | 2 |
| RAID 10 | 4, even | n ÷ 2 × s | 1 for certain, n ÷ 2 at best |
| RAID 50 | 6 (3 per group) | (n − g) × s | 1 for certain, g at best |
| RAID 60 | 8 (4 per group) | (n − 2g) × s | 2 for certain, 2g at best |

The levels follow the SNIA Common RAID Disk Data Format specification. A layout with too few disks, or with groups that are not equal, is refused with a message that says what it needs.

## Limits

- At most 1000 disks of 1 MB to 500 TB each, 333 groups, and 10,000 characters.
- Units are MB, GB and TB (powers of 1000, as on the box) and MiB, GiB and TiB (powers of 1024). A disk without a unit is an error, except in a list where the last unit counts for all, such as `4, 4, 8 TB`. If such sizes differ more than 50 times (`500, 1 TB`), every disk needs its own unit.
- `4T` is refused, because some programs write it for TiB. A comma between two digits, as in `3,84 TB` or `1,920 GB`, is refused too: write `3.84 TB` or `1920 GB`. Only a list of three or more small whole numbers, such as `4,4,8 TB`, is read as a list, and a note says so.
- Capacities are calculated in whole bytes and shown rounded, normally to 3 decimals in TB and 2 in TiB.
- The real space is a little smaller, because the controller and the file system use some.
- Synology SHR, ZFS RAID-Z and Unraid follow rules of their own and can give other numbers. RAID 0+1, RAID 1E and JBOD are not covered.
- It does not estimate rebuild times, the chance of a failure, or speed.

## Questions

<details>
<summary>Why does my system show less than the calculator's TB figure?</summary>

Disks are sold in TB of 1,000,000,000,000 bytes. Windows counts in TiB of 1,099,511,627,776 bytes but still writes TB, so a 4 TB disk shows as 3.64. Compare what Windows shows with the TiB figure here. The file system takes a little more.

</details>

<details>
<summary>What happens if my disks have different sizes?</summary>

Every disk counts as the smallest one. Disks of 4, 4 and 8 TB in RAID 5 give 8 TB, and 4 TB of the large disk is not used. Some systems are more flexible: Linux software RAID 0 also uses the rest of the larger disks, and some controllers look at the smallest disk in each pair or group.

</details>

<details>
<summary>Why are there two numbers for the disks that may fail?</summary>

In RAID 10, 50 and 60 it matters which disks fail. In RAID 10, a second failure is harmless in another pair, but loses the data if it hits the partner of the first failed disk. The certain number holds for any disks. The best case needs luck, so do not plan with it.

</details>

<details>
<summary>How many groups should RAID 50 or RAID 60 have?</summary>

Each extra group costs the space of one disk in RAID 50, or two in RAID 60, and lets one or two more disks fail in the best case. Twelve disks of 4 TB in RAID 50 give 40 TB in 2 groups, 36 TB in 3 groups and 32 TB in 4 groups.

</details>

<details>
<summary>Can I use it for Synology SHR, ZFS or Unraid?</summary>

Not for exact numbers. SHR and Unraid can use more of mixed disks, and RAID-Z loses some space to padding and metadata. Use the calculator of the vendor for those.

</details>

<details>
<summary>Is RAID a backup?</summary>

No. It keeps the array running when a disk fails. Deleted files, malware, a broken controller or a fire affect all disks at once, so keep a copy somewhere else.

</details>
