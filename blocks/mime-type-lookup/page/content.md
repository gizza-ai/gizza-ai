## Example

Enter `report.docx, image/jpeg, .woff2` and you get:

| Entry | Result |
|---|---|
| report.docx | application/vnd.openxmlformats-officedocument.wordprocessingml.document |
| image/jpeg | .jpg |
| .woff2 | font/woff2 |

For a single entry you also see the format, all extensions of a content type, other types used for the same extension, and whether the type is in the official IANA registry.

## What you can enter

- **An extension:** `jpg`, `.jpg` or `*.jpg`. Upper and lower case are the same.
- **A file name, path or URL:** only the last extension counts, so `backup.tar.gz` is looked up as `.gz`. Nothing is opened or fetched.
- **A content type:** `image/png`, or a header such as `Content-Type: text/html; charset=utf-8`. Everything after the `;` is ignored.
- **A group of types:** `image/*` lists every image type that has an extension. A group with more than 200 of them, such as `application/*`, is not listed.
- **Several at once:** one per line or separated by commas, at most 100 entries and 10,000 characters. Put a file name that contains a comma, semicolon or spaces in double quotes, or it may be read as a list. A note says when that happens. Unknown entries are marked "not found". If none of the entries is known, you get an error with the messages for the first five.

## Extensions with two meanings

Some extensions belong to more than one format. The first type in the result is the one that is most useful today, and a note names the other meaning:

| Extension | First result | Also used for |
|---|---|---|
| .ts | video/mp2t (video stream) | TypeScript source |
| .key | application/vnd.apple.keynote | cryptographic keys |
| .stl | model/stl (3D model) | Microsoft certificate trust lists |
| .rs | text/rust | application/rls-services+xml |
| .dot | application/msword (template) | Graphviz graphs |

## Where the data comes from

The table has about 1,900 extensions and 3,100 content types. It combines the IANA Media Types registry of 23 December 2026, mime-db 1.54 (which includes the Apache and nginx lists), the Debian list and some additions made by hand. Types registered later are missing. All types are shown in lowercase.

## Limits

The lookup uses the name only. A file can have the wrong extension, and anyone can rename a file, so do not use this to decide whether an upload is safe. Check the content of the file for that.

## FAQ

<details>
<summary>What is a MIME type?</summary>

A label for the format of some data, such as `image/png` or `text/html`. Web servers send it in the `Content-Type` header so that the browser knows whether to show, run or download a file. Emails use the same labels for attachments. The official name today is "media type".

</details>

<details>
<summary>Why do other lists give a different type for the same extension?</summary>

Many formats got an unofficial name, often starting with `x-`, before an official one was registered. For example, `.js` was `application/javascript` in older lists and is `text/javascript` now. This tool normally shows the registered name first and the others below it. The exceptions, such as `.rs`, have a note.

</details>

<details>
<summary>Is it image/jpg or image/jpeg?</summary>

`image/jpeg`, for both `.jpg` and `.jpeg` files. `image/jpg` was never registered. Some programs accept it, but others do not.

</details>

<details>
<summary>What does "not registered, but in use" mean?</summary>

IANA, which keeps the official list, does not have the type, but software uses it. Some of these are everywhere: `audio/wav` and `video/webm` are not registered, and browsers play both.

</details>

<details>
<summary>What should I use when there is no type for my file?</summary>

`application/octet-stream`. It means "binary data of an unknown kind", and browsers offer the file as a download. For a text file without its own type use `text/plain`.

</details>

<details>
<summary>Do I need to add a charset?</summary>

For text types it is a good idea: `Content-Type: text/html; charset=utf-8`. Without it a browser may guess the encoding and show accented letters wrongly. Images, audio, video and `application/json` do not need it.

</details>
