## Example

These three lines:

```
https://example.com/ 2026-01-31 daily 1.0
https://example.com/shop?cat=2&page=1 weekly
https://example.com/über-uns
```

become this file. The `&` is escaped and the `ü` is percent-encoded:

```
<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url>
    <loc>https://example.com/</loc>
    <lastmod>2026-01-31</lastmod>
    <changefreq>daily</changefreq>
    <priority>1.0</priority>
  </url>
  <url>
    <loc>https://example.com/shop?cat=2&amp;page=1</loc>
    <changefreq>weekly</changefreq>
  </url>
  <url>
    <loc>https://example.com/%C3%BCber-uns</loc>
  </url>
</urlset>
```

Save it as `sitemap.xml` in the root of your site, so that it opens at `https://example.com/sitemap.xml`. Then submit that address in Google Search Console, or add the line `Sitemap: https://example.com/sitemap.xml` to your robots.txt.

## How to write a line

First the full address, then any of the three values in any order. Separate them with spaces, tabs, commas or semicolons.

| Value | Form | Example |
| --- | --- | --- |
| Last change (lastmod) | year-month-day | `2026-01-31` |
| with a time | with time zone | `2026-01-31T14:30:00+01:00` or `2026-01-31T13:30:00Z` |
| Change frequency (changefreq) | always, hourly, daily, weekly, monthly, yearly, never | `weekly` |
| Priority | 0.0 to 1.0, with a point, at most 4 decimals | `0.8` |

- The fields under the list fill in lines that have no value of their own.
- A table copied from a spreadsheet works, also with a header row `url`, `lastmod`, `changefreq`, `priority`.
- If an address contains a space, comma or semicolon, put it in double quotes: `"https://example.com/a,b" weekly`.
- Lines that start with `#` are skipped.
- You can also open a text or CSV file. Of a list over 3000 lines, the field shows only the beginning, but all of it is used.

## What is checked

- **One site per sitemap.** `http` and `https`, `example.com` and `www.example.com`, or another port count as different sites. Such lines are listed as errors, not dropped.
- **Full addresses only.** `/about` or `example.com/about` is an error.
- **Encoding.** Non-ASCII letters and spaces are percent-encoded as UTF-8, and domains get their `xn--` form. What is already encoded stays as it is. Enter `&` as it is, not as `&amp;`.
- **Repeated addresses** are listed once. If they have different values, you are asked which one is right. `/a` and `/a/` are two addresses.
- **Parts after `#`** are removed, because search engines ignore them. Addresses such as `/#/about` are an error.
- **Unclear input** is refused with an explanation: `01/02/2026`, a time without time zone, or `/news,1`, which could be an address or a priority.

## Limits

- Up to 100,000 addresses and 5,000,000 bytes per list, fewer than 2048 characters per address after encoding.
- All files together have at most 10,000,000 bytes. If yours would be larger, split the list.
- One file holds at most 50,000 addresses, as the protocol says, and stays far below its 50 MiB. Longer lists become `sitemap-1.xml`, `sitemap-2.xml` and so on, with `sitemap.xml` as the index. You can choose a smaller number per file, up to 1000 files.
- The files are not compressed. Image, video, news and language (hreflang) entries are not supported.
- This page does not visit your site. It cannot find pages, test whether addresses work or look up when they changed.

## FAQ

<details>
<summary>Which date belongs in lastmod?</summary>

The day the content of the page last changed in a way that matters to readers, not the day you make the sitemap. Google uses the date only if it is reliably right. If you do not know it, leave it out.

</details>

<details>
<summary>Do changefreq and priority help?</summary>

Not for Google, which ignores both. Other search engines may read them as hints. Priority only compares pages of your own site, so 1.0 for every page says nothing. Without a value, 0.5 is assumed.

</details>

<details>
<summary>How do I submit several files?</summary>

Upload all of them to the same folder and submit only the index, `sitemap.xml`. It contains the full addresses of the other files. If they will not be in the root of the site, enter the address first.

</details>

<details>
<summary>Can the sitemap be in a subfolder?</summary>

It then counts only for addresses in that folder, unless you submit it yourself, for example in Google Search Console. A note tells you if addresses are outside. The root of the site is the safe place.

</details>

<details>
<summary>Will every page in the sitemap appear in Google?</summary>

No. A sitemap helps search engines find pages, but they decide what to show. List only pages that should appear: no redirects, error pages, `noindex` pages or copies of another page.

</details>
