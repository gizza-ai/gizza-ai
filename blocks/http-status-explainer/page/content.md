## Example

Enter `HTTP/1.1 405` and you get, among other things:

| Line | Text |
|---|---|
| Name | 405 Method Not Allowed |
| Meaning | The address exists, but not for this method, for example POST where only GET works. |
| Try again | Only after a change. With a method that the Allow header lists. |
| Headers | Allow (response): the methods that work; required |
| Source | RFC 9110, section 15.5.6 |

## What you can enter

- **A code:** `404`, `HTTP 404` or `404 Not Found`.
- **A name:** `too many requests`, `NOT_FOUND` or an older name such as `Payload Too Large`. A word that fits several codes, such as `timeout`, gives you the choices.
- **A status line or a whole copied response:** only the lines that start with `HTTP/` are read.
- **Several at once:** separated by commas or line breaks, at most 50 entries and 5,000 characters. A code that is repeated is explained once.
- **A list:** `4xx` for a class, `520-526` for a range, `nginx`, `cloudflare`, `aws` or `shopify` for the codes of a vendor, or nothing at all for every code.

If a number and a name do not agree, as in `404 Gone`, the number counts and a note says so.

## The five classes

| Class | Meaning |
|---|---|
| 1xx Informational | The request is still being processed |
| 2xx Successful | The request worked |
| 3xx Redirection | Something more has to be done, usually going to another address |
| 4xx Client Error | Something about the request is wrong |
| 5xx Server Error | The server failed |

## When to send a request again

| Codes | Again? |
|---|---|
| 408, 421, 425, 429 | Yes, with any method. For 429, wait as long as `Retry-After` says |
| 500, 502, 503, 504 | Yes for GET, HEAD, OPTIONS, TRACE, PUT and DELETE. A POST or PATCH may already have been carried out, so repeat it only if the server recognizes repeats |
| 400, 401, 403, 409, 413, 422 | Only after changing the request, the login or the data |
| 404, 410, 501 | No, the answer will most likely be the same |

Wait longer before each new try, and stop after a few.

## Redirects and POST

| Redirect | May turn POST into GET | Keeps the method |
|---|---|---|
| Permanent | 301 | 308 |
| Temporary | 302 | 307 |

303 always continues with GET.

## Where the data comes from

The 64 registered codes are those of the IANA HTTP Status Code Registry as of 8 December 2026. Codes registered later are missing. The rules come from RFC 9110 and the other standards named in each result. The 30 unofficial codes come mostly from the documentation or source code of the companies that use them. There are more unofficial codes than these.

The causes are the usual ones, not a diagnosis. This page does not contact any server.

## FAQ

<details>
<summary>What is the difference between 401 and 403?</summary>

With 401 the server does not know who you are: the login is missing, wrong or has expired. With 403 it understood the request and refuses it, often because the account lacks the right. Logging in again helps with 401, but usually not with 403.

</details>

<details>
<summary>What is the difference between 502, 503 and 504?</summary>

502 and 504 come from a proxy or load balancer in front of the real server. With 502 it got an invalid answer, with 504 it got none in time. 503 means that the service is overloaded or in maintenance and should be back later.

</details>

<details>
<summary>Why does this page say Content Too Large for 413?</summary>

RFC 9110 changed some names in 2022. 413 was "Request Entity Too Large" and then "Payload Too Large"; 422 was "Unprocessable Entity" and is now "Unprocessable Content". The codes mean the same as before, and the old names work here too.

</details>

<details>
<summary>What if a code is not in the list?</summary>

The first digit still tells you the class. The standard says that a program must treat an unknown code like the first one of its class, so 471 counts as 400. Look in the documentation of the service for its own meaning. Numbers from 600 are not valid status codes.

</details>

<details>
<summary>Who sends 499, 520 or 522?</summary>

These codes are not official. nginx writes 499 to its log when the visitor closes the connection too early. Cloudflare shows 520 to 526 when it has a problem with the server behind it. Some numbers have two meanings: with Esri ArcGIS, 499 means that a token is missing.

</details>

<details>
<summary>Is 418 I'm a teapot a real code?</summary>

It began as an April Fools' joke in 1998. The registry lists 418 as unused, so that nobody gives it a serious meaning. Some sites send it to bots.

</details>
