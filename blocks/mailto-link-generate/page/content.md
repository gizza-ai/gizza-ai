## Example

To `jane@example.com, bob@example.com`, cc `team+sales@example.com` and the subject `Q&A: 50% off?` give this link:

```
mailto:jane@example.com,bob@example.com?cc=team%2Bsales@example.com&subject=Q%26A%3A%2050%25%20off%3F
```

As HTML, where the `&` between two fields has to be written as `&amp;`:

```
<a href="mailto:jane@example.com,bob@example.com?cc=team%2Bsales@example.com&amp;subject=Q%26A%3A%2050%25%20off%3F">Send email</a>
```

## How to use it

Copy the link for a button, a QR code or an address bar, the HTML for a web page, or the Markdown for a README. Paste them unchanged: encoding them again breaks them. **Open in email app** shows you what your visitors will see. Nothing is sent until they press Send themselves.

## What you can enter

- **To, cc, bcc:** plain addresses with commas between them. Semicolons work too, with a note. If you paste a list with one address per line, the page puts in the commas. An address that is repeated, also between the three fields, is used once, with a note.
- **Names:** `"Doe, Jane" <jane@example.com>` is accepted, but the name is left out, because the standard allows only addresses in a mailto link. A name with a comma needs the double quotes.
- **No recipient:** fine. The sender then chooses one, which is what "share by email" links do.
- **Subject:** one line of plain text.
- **Message:** plain text; line breaks are kept. HTML tags would be shown as typed.
- **Text to click on:** if it is empty, the address is used, or "Send email" if there is not exactly one.

Enter plain text everywhere, not text that is already encoded: `Hello%20World` would arrive with the `%20` in it. A note points this out. Domains with other letters, such as `münchen.example`, are written in their ASCII form, `xn--mnchen-3ya.example`.

## Limits

- **Length:** no standard sets a limit, but links above about 2000 characters are reported to be cut off or to do nothing in some browsers and email programs, mainly on Windows. A note warns you from there on. Above 32000 characters you get an error. In a link a space takes 3 characters, a line break or an accented letter 6, and an emoji 12 or more.
- A mailto link cannot attach files, format text or set the sender.
- It does nothing on a device where no email program is set up.
- The tool checks how an address is written, not whether it exists.
- Addresses are visible to everyone who has the link, also those in bcc.

## FAQ

<details>
<summary>Why do spaces become %20 and not a plus sign?</summary>

In a mailto link a plus sign is a real plus sign, so `Hello+World` would arrive with the plus in it. The standard, RFC 6068, asks for `%20`. The plus in an address such as `jane+news@example.com` is kept. In cc and bcc it is written as `%2B`, which means the same, because a program that reads the link like a web form would otherwise take it for a space.

</details>

<details>
<summary>How do I put a line break in the message?</summary>

Press Enter in the message field. The link then has `%0D%0A` at that place, the form that the standard requires. The subject has only one line: line breaks that you paste there become spaces.

</details>

<details>
<summary>Is a bcc address in the link hidden?</summary>

No. The other recipients of the email do not see it, but everyone who can see the link can read it. Do not put addresses there that should stay private.

</details>

<details>
<summary>Why does nothing happen when I click the link?</summary>

Usually no email program is set as the default for mailto links on that device. This can be changed in the settings of the operating system or the browser; webmail such as Gmail can be used too. A very long link can also be the cause.

</details>

<details>
<summary>Will spam robots find my address?</summary>

They can, if the link is on a public web page. A mailto link has to contain the address. A contact form avoids this.

</details>
