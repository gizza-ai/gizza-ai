## Example

A site that loads everything from its own domain, except fonts from Google and one script from a CDN. Choose **Self only** and enter:

| Field | Sources |
| --- | --- |
| Scripts | `https://cdn.example.com` |
| Styles | `https://fonts.googleapis.com` |
| Fonts | `https://fonts.gstatic.com` |
| Other directives | `object-src 'none'` |

The result:

```
Content-Security-Policy: default-src 'self'; script-src 'self' https://cdn.example.com; style-src 'self' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'
```

## The presets

- **Strict** is the nonce-based policy that [web.dev](https://web.dev/articles/strict-csp) recommends: `script-src 'nonce-{RANDOM}' 'strict-dynamic'; object-src 'none'; base-uri 'none'`. It gives the best protection against injected scripts. It needs a server that writes a new nonce into every page. It does not limit images, styles or frames.
- **Self only** allows your own domain and nothing else, for resources, forms, base tags and embedding. Inline scripts and styles are blocked.
- **Empty** contains only what you write.

Your sources are added to those of the preset. With **Self only**, `https://cdn.example.com` for scripts gives `script-src 'self' https://cdn.example.com`. Write `'none'` to replace the list, or use **Empty** for full control.

## How to write sources

| Source | What it allows |
| --- | --- |
| `'self'` | your own site: same scheme, host and port |
| `'none'` | nothing; only alone |
| `https://cdn.example.com` | this host over https |
| `cdn.example.com` | this host, with the scheme of your page or https |
| `*.example.com` | all subdomains, but not `example.com` itself |
| `https://example.com/js/` | everything below `/js/` |
| `https://example.com/app.js` | only this file |
| `localhost:3000` | this port |
| `data:`, `blob:`, `https:` | everything with this scheme; the colon is needed |
| `'unsafe-inline'` | inline scripts or styles; for scripts this removes most of the protection |
| `'sha256-...'` | the script or style with this hash, in base64 |
| `*` | every site |

Put spaces between sources. A comma or semicolon would end the policy or the directive, so they are refused. Missing quotes around a keyword are added, and a note says so. Input that could mean two things, such as `https` or `example.com:`, is refused with an explanation. Sources that you repeat are written once.

## Use it on your site

1. **Test first.** Check "Only report, block nothing" and use that header for a while. Violations appear in the console of the browser, and at your report address if you gave one.
2. **Fix what is reported**: add the source, or move inline code to a file.
3. **Send the real header.** The nginx line goes in the `server` or `location` block, the Apache line in the configuration or `.htaccess` (it needs mod_headers).
4. **Look for a second policy.** If your application or CDN already sends one, both apply, and only what both allow is loaded.

In nginx, a `location` with its own `add_header` does not take over those of the `server` block. Repeat the line there.

## Limits

- The page does not visit your site, so it cannot find out which sources you need.
- It writes the directives of CSP Level 3, `upgrade-insecure-requests` and Trusted Types. Unknown and obsolete ones are an error.
- At most 10,000 bytes per field. nginx takes at most about 4,000 bytes in one line; a note tells you if the policy is longer.
- Hosts with other letters than a to z must be written in their `xn--` form.
- A meta tag cannot contain `frame-ancestors`, `sandbox` or `report-uri`, and cannot be report-only. They are left out, with a note.

## FAQ

<details>
<summary>Why does default-src not cover everything?</summary>

It is only the fallback for things that a page loads: scripts, styles, images, fonts, connections, media, frames and workers. `base-uri`, `form-action` and `frame-ancestors` have no fallback. With `default-src 'none'` alone, every site can still embed your page.

</details>

<details>
<summary>My own images are blocked since I added img-src. Why?</summary>

A specific directive replaces `default-src`, it does not add to it. With `default-src 'self'; img-src https://images.example.com`, images from your own site are blocked. Write `img-src 'self' https://images.example.com`. The notes point this out.

</details>

<details>
<summary>What is {RANDOM}, and can I leave it?</summary>

No. It is a placeholder for the nonce. Your server must put a new random value there for every response, at least 16 random bytes in base64, and the same value in the `nonce` attribute of each script tag. If you forget it, browsers block your scripts. A value that never changes would let an attacker copy it.

</details>

<details>
<summary>I cannot set a nonce, for example on a static site. What then?</summary>

Use **Self only** and keep scripts in files. For a few inline scripts, add their hashes, such as `'sha256-...'`, to the scripts. The browser console shows the hash of every inline script that it blocks.

</details>

<details>
<summary>Is a meta tag as good as the header?</summary>

Use the header if you can. A meta tag works only for what comes after it in the page, cannot control who may embed the page, and cannot only report.

</details>

<details>
<summary>Do I need report-uri and report-to?</summary>

Browsers are moving to `report-to`, which needs a second header, `Reporting-Endpoints`. Browsers that know it ignore `report-uri`, the others still need it. With a report address, all three are written.

</details>
