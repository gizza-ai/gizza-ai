## Example

Block `/admin/`, keep `/admin/help/` open, block `GPTBot` everywhere and add the sitemap `https://example.com/sitemap.xml`:

```
User-agent: *
Allow: /admin/help/
Disallow: /admin/

User-agent: GPTBot
Disallow: /

Sitemap: https://example.com/sitemap.xml
```

Save the file as `robots.txt` in the root of the site, so that it opens at `https://example.com/robots.txt`. It does not work in a subfolder, and `shop.example.com` needs its own file.

## How to write paths

| You enter | It blocks | It does not block |
| --- | --- | --- |
| `/` | the whole site | |
| `/$` | only the home page | `/about` |
| `/admin/` | `/admin/`, `/admin/users` | `/admin`, `/admin.html` |
| `/admin` | `/admin`, `/admin.html`, `/administrator` | `/Admin`, `/en/admin` |
| `/*/admin/` | `/en/admin/`, `/de/admin/users` | `/admin/` |
| `/*.pdf$` | `/files/plan.pdf` | `/plan.pdf?v=2` |
| `/*?sort=` | `/shoes?sort=price` | `/shoes?page=2&sort=price` |

- A rule covers every address that **starts with** it. Upper and lower case differ.
- `*` stands for any characters, `$` as the last character for the end of the address. Regular expressions do not work.
- If a blocked and an allowed path both match, the longer one decides. For equal length the allowed one counts.
- Spaces and letters such as `é` are written with percent-encoding.
- `admin` without a slash is read as `/admin`, with a note. A full address of your site is cut to its path.

Input that could mean two things, such as `/a,/b`, `.pdf` or `example.com/admin`, is refused with an explanation.

## Rules for single crawlers

A crawler follows **one group**: the one with its name, or else the group for `*`. If you give Googlebot its own group, it ignores the rules for all crawlers, and a note lists what is missing. Repeat the rules it should follow.

Use the name from the crawler's documentation: `Googlebot`, not `Google`. Write more groups as in a robots.txt, or paste an existing file there to clean it up. Its comments are left out. If it has a group for `*`, leave the fields for blocked paths, exceptions and seconds empty.

## Limits

- Up to 1000 lines or entries and 50,000 bytes per field, 2000 characters per path or sitemap address, 100 per crawler name.
- The file can have at most 500 KiB, because Google ignores the rest.
- Seconds between requests: whole numbers from 1 to 3600. This is not part of the standard. Google ignores it, some other crawlers follow it.
- Only User-agent, Disallow, Allow, Crawl-delay and Sitemap. Fields such as Noindex, Host or Clean-param are refused.
- This page does not fetch your site, does not test existing files and has no built-in list of bots. It cannot tell whether a crawler with the name you enter exists.

## FAQ

<details>
<summary>Does robots.txt keep a page out of Google?</summary>

Not reliably. A blocked page can still appear in the results without a description if other sites link to it. To keep it out, let Google visit the page and put a `noindex` robots meta tag on it, or ask for a login.

</details>

<details>
<summary>Does it protect private files?</summary>

No. Anyone can read the file, so it even shows where private folders are. Well-behaved crawlers follow it, others do not have to. Use a password for anything private.

</details>

<details>
<summary>Why does Allow come before Disallow?</summary>

For Google and other crawlers that follow the standard, the order makes no difference. Some older crawlers use the first rule that matches, so the exception is written first. Groups that you paste keep their order.

</details>

<details>
<summary>What if I only want some folders to be crawled?</summary>

Enter `/` as the blocked path and the folders as exceptions. Add `/$` to the exceptions to open the home page too, and the folders with your CSS, scripts and images, so that search engines can display your pages.

</details>

<details>
<summary>Do I need a robots.txt if nothing should be blocked?</summary>

No. Without one, crawlers visit everything. A file that allows everything is still useful to list your sitemap. Leave all paths empty to get one.

</details>

<details>
<summary>Does blocking Google-Extended affect Google Search?</summary>

No. Google-Extended only controls whether Google may use your content for its Gemini models. Search uses Googlebot.

</details>
