## Example

Force HTTPS with `www`, move one page and a whole folder, and show your own page for missing addresses. Enter `example.com` as the domain, `404 /404.html` as the error page and these redirects:

```
/old-page.html /new-page
/blog/* https://blog.example.com/*
```

The result:

```
# For Apache 2.4 (not 2.2). Save as .htaccess in the root folder of the website.

# Error pages
ErrorDocument 404 "/404.html"

RewriteEngine On

# HTTPS and www
RewriteCond "%{HTTPS}" !=on [OR]
RewriteCond "%{HTTP_HOST}" "^example\.com(?::[0-9]+)?$" [NC]
RewriteCond "%{HTTP_HOST}" "^(?:www\.)?example\.com(?::[0-9]+)?$" [NC]
RewriteRule "^" "https://www.example.com%{REQUEST_URI}" [R=301,L]
RewriteCond "%{HTTPS}" !=on
RewriteCond "%{HTTP_HOST}" "^([^:]+)"
RewriteRule "^" "https://%1%{REQUEST_URI}" [R=301,L]

# Redirects
RedirectMatch 301 "^/old-page\.html/?$" "/new-page"
RedirectMatch 301 "^/blog(?:/+(.*))?$" "https://blog.example.com/$1"
```

## Before you upload it

1. **Keep a copy of your current `.htaccess`.** This page makes new rules and does not read the old file. If you have one, add the new rules above it. With WordPress, put them above the line `# BEGIN WordPress`.
2. **Test with 302.** Browsers remember a 301 for a long time, also a wrong one. Change to 301 when everything works.
3. **Save it as `.htaccess`**, with the dot and without `.txt`, in the root folder of the website. A login, IP rules, error pages, caching and compression alone also work in a subfolder and then count for that folder.
4. **If the site answers with error 500**, the server does not know or allow one of the lines. Take the file away again and look in the error log of the server, which names the line.

## How to write redirects

| You enter | What happens |
| --- | --- |
| `/old /new` | only `/old` and `/old/` go to `/new` |
| `/old/* /new/*` | `/old/a/b` goes to `/new/a/b` |
| `/old/* /new` | everything below `/old` goes to the one page `/new` |
| `/* https://new.example/*` | the whole site moves, each page to the same path |
| `/$ https://new.example/` | only the home page |
| `/page.php?id=5 /new` | only with exactly this query |
| `"/my page" /new` | an address with a space; `/my%20page` works too |
| `/old /new 302` | this one with its own code |

- The most specific address wins, in whatever order you write them.
- The query of the visitor is kept, unless the new address has its own or the old one names it.
- Upper and lower case differ. Regular expressions are not supported.
- Redirects that go in circles are refused, as far as one file can show it.
- A new address with a `#` works for single pages, not for `/old/*`.

Input that could mean two things, such as `/ https://new.example/`, `/a example.com` or `/a,/b`, is refused with an explanation.

## Limits

- Only Apache 2.4 and servers that read its files. Apache 2.2 needs `Order` and `Deny` instead of `Require`. nginx and IIS ignore an `.htaccess`.
- The host must allow the rules (`AllowOverride`). HTTPS, `www` and some redirects need mod_rewrite.
- Up to 500 redirects, 500 IP addresses per list and 50 lines of error pages, 50,000 bytes per field, 2000 bytes per address or path, 100 characters for the name of the login.
- IP addresses: single ones, networks such as `203.0.113.0/24` and beginnings such as `203.0.113`. No ranges with a dash, countries or host names.
- Not included: security headers, protection against image hotlinking, and making the password file itself.
- Nobody but you can test your server. This page does not contact it.

## FAQ

<details>
<summary>Why does my site say "too many redirects"?</summary>

Usually a CDN or load balancer handles HTTPS and talks to your server over http. Apache then never sees HTTPS and redirects again and again. Check the box for a proxy or CDN. The rule then looks at the header `X-Forwarded-Proto`, which most of them send.

</details>

<details>
<summary>Can I block IP addresses behind Cloudflare or a load balancer?</summary>

Not with these rules alone. Apache sees the address of the proxy, not of the visitor. The server needs mod_remoteip in its main configuration, which an `.htaccess` cannot set. It is easier to block the addresses at the proxy.

</details>

<details>
<summary>Where do I put the password file?</summary>

Outside the folder of the website, so that nobody can download it, for example `/home/user/.htpasswd`. Enter the full path on the disk of the server. A relative path is searched in Apache's own folder. The program `htpasswd` that comes with Apache makes the file. Use a login only with HTTPS, because the password is sent unencrypted otherwise.

</details>

<details>
<summary>Why FallbackResource and not RewriteRule for a single-page app?</summary>

The Apache documentation recommends it: one line does what otherwise takes four. Files that exist are still sent as they are. The file you name must exist, or missing pages end in error 500.

</details>

<details>
<summary>How long should browsers keep files?</summary>

A month or more is fine for images and fonts. For CSS and JavaScript choose a long time only if the file name changes with each version, as most build tools do. HTML is always checked again when you set one of the times, so new versions are found.

</details>

<details>
<summary>What happens if a module is missing?</summary>

Caching and compression are skipped without an error. The rules for HTTPS, redirects and access are not wrapped in `IfModule`, so a missing module gives error 500 instead of a site that is open without you knowing.

</details>
