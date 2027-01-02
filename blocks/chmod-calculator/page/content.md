## About this tool

Unix file permissions are twelve bits. This calculator shows them as an octal number (`754`) and as the letters of `ls` (`rwxr-xr--`), in both directions, and says what each bit allows. It also applies a change such as `u+x,go-w` to a starting mode, as POSIX and the `chmod` of GNU coreutils do. It only calculates; no files are touched.

### Worked example

`754` is `rwxr-xr--`. Each digit is a sum of read (4), write (2) and execute (1):

| Class | Digit | Letters | Allows |
| --- | --- | --- | --- |
| Owner (u) | 7 = 4 + 2 + 1 | rwx | read, write, execute |
| Group (g) | 5 = 4 + 1 | r-x | read, execute |
| Others (o) | 4 | r-- | read |

With the change `u-x,g+w`, `754` becomes `674`, or `rw-rwxr--`.

### Setuid, setgid and sticky

A fourth digit in front holds three special bits. In the letters they share the place of x:

| Bit | Value | With execute | Without execute | Effect on Linux |
| --- | --- | --- | --- | --- |
| Setuid | 4000 | s in the owner part | S | A program, but not a script, runs with the rights of the file's owner |
| Setgid | 2000 | s in the group part | S | A program runs with the rights of the file's group; in a directory, new files get the group of the directory |
| Sticky | 1000 | t in the part for others | T | In a directory, only the owner of a file, the owner of the directory or root can delete or rename the file |

So `4755` is `rwsr-xr-x`, and `4644` is `rwSr--r--`.

### What you can enter

- **Octal:** `754`, `0754`, `4755` or `0o754`. One or two digits get zeros in front, as in chmod: `75` is `075`, not `750`.
- **Letters:** nine, such as `rwxr-xr--`, or ten as in `ls -l`, where the first one is the file type (`-` file, `d` directory). You can paste one whole line of `ls -l`, up to 1000 characters.
- **Mode with file type:** `100644`, as in Git or `st_mode`.
- **A full symbolic mode:** `u=rwx,g=rx,o=r`, up to 200 characters.

Numbers are always read as octal. `493` is refused, because 9 is not an octal digit; as a decimal number it would be `755`. Thousands separators, hexadecimal and binary numbers, and several modes at once are refused too.

### How changes are read

A change has at most 200 characters. Its clauses are separated by commas and applied in order. A clause has classes (`u`, `g`, `o`, `a`), a sign (`+` add, `-` remove, `=` set) and permissions.

- **No class:** `+w` is not `a+w`. Without `u`, `g`, `o` or `a`, the umask decides which bits are left alone. With the usual umask 022, `+w` only gives write to the owner. If you enter no umask, 022 is assumed.
- **Capital X:** execute only for a directory, or if some execute bit is set at that moment.
- **Hyphens:** `g=r-x` sets read and then removes execute. Write `g=rx` for read and execute.
- **Copies:** `g=u` gives the group the permissions of the owner.
- **Directories:** GNU chmod keeps setuid and setgid on a directory unless the change names them. `chmod 755` on a `2755` directory leaves `2755`; `chmod 00755` clears it. Other systems may differ.

If you do not choose File or Directory, and the input does not show it, the result is for a file. A note tells you if a directory would give another result.

## FAQ

<details>
<summary>What do chmod 755 and 644 mean?</summary>

`755` is `rwxr-xr-x`: the owner may do everything, everyone else may read and execute. It is common for directories and programs. `644` is `rw-r--r--`: the owner may read and write, everyone else may only read. It is common for ordinary files.

</details>

<details>
<summary>Why is chmod 777 a bad idea?</summary>

With `777`, every user and every program on the system can change the file, and in a directory they can delete files of others. Give the owner or the group what they need instead, for example `755`, or `775` for a shared group.

</details>

<details>
<summary>What does execute mean on a directory?</summary>

It allows entering the directory and reaching the files inside by name. Read only allows listing the names. That is why directories usually have both, as in `755`. For a whole tree, `chmod -R u=rwX,go=rX` sets execute on directories and on files that already have an execute bit.

</details>

<details>
<summary>Why can the owner do less than others?</summary>

Only one class counts: the owner digit for the owner, the group digit for members of the group, and the last digit for everyone else. With `077` the owner cannot read the file, though everybody else can. Root can read and write in any case.

</details>

<details>
<summary>What is the extra character at the start or end in ls -l?</summary>

The first of the ten characters is the file type: `-` file, `d` directory, `l` symbolic link, `c` and `b` devices, `p` pipe, `s` socket. A `+` at the end means that there is an ACL, `.` a SELinux context, and `@` extra attributes on macOS. With an ACL, the middle three letters are its mask, not always the rights of the group.

</details>

<details>
<summary>How do the umask and chmod belong together?</summary>

New files usually start from `666` and new directories from `777`, minus the bits in the umask. With umask 022 that gives `644` and `755`. chmod uses the umask only for clauses without a class, such as `+x`. An octal mode ignores it.

</details>
