//! What is known about each code.
//!
//! Codes, names and references: IANA HTTP Status Code Registry, `REGISTRY_UPDATED`. Meanings,
//! headers, retry and cache rules: the RFC named by each entry. Vendor codes: the page named by
//! each entry. All texts are our own words.
use crate::Retry::{self, *};
use Cache::*;
use Registration::*;
use Side::*;
use Source::*;

/// "Last Updated" of <https://www.iana.org/assignments/http-status-codes/>, fetched 2026-12-31.
pub const REGISTRY_UPDATED: &str = "2026-12-08";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Registration {
    Registered,
    Temporary,
    /// In the registry as "(Unused)": reserved, without a meaning.
    Reserved,
    Obsolete,
    Unofficial,
}

/// Whether a cache may store the response.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cache {
    /// Heuristically cacheable: may be stored although no header says so.
    ByDefault,
    OnlyIfAllowed,
    Never,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Response,
    Request,
}

#[derive(Clone, Copy)]
pub enum Source {
    Rfc(u16, &'static str),
    Page(&'static str, &'static str),
}

pub struct Code {
    pub code: u16,
    pub name: &'static str,
    /// Names from older standards or in wide use; shown in the result.
    pub other_names: &'static [&'static str],
    pub registration: Registration,
    /// Who uses an unofficial code.
    pub used_by: &'static str,
    pub source: Source,
    pub meaning: &'static str,
    pub causes: &'static [&'static str],
    pub retry: Retry,
    pub advice: &'static str,
    pub headers: &'static [(&'static str, Side, &'static str)],
    pub cache: Option<Cache>,
    pub notes: &'static [&'static str],
    /// The same number with another meaning: used by, name, meaning.
    pub also: &'static [(&'static str, &'static str, &'static str)],
}

const BASE: Code = Code {
    code: 0,
    name: "",
    other_names: &[],
    registration: Registered,
    used_by: "",
    source: Rfc(9110, "15"),
    meaning: "",
    causes: &[],
    retry: No,
    advice: "",
    headers: &[],
    cache: Some(OnlyIfAllowed),
    notes: &[],
    also: &[],
};

const LOCATION: (&str, Side, &str) = ("Location", Response, "the address to go to; should be present");
const RETRY_AFTER: (&str, Side, &str) = ("Retry-After", Response, "optional: how long to wait, in seconds or as a date");
const WAIT_FINAL: &str = "Not an error. The final response follows on the same connection.";
const DONE: &str = "Not needed: the request succeeded.";
const SERVER_TRIES: &str = "a few times, waiting longer before each try.";

const NGINX: Source = Page("nginx source, ngx_http_request.h", "https://github.com/nginx/nginx/blob/master/src/http/ngx_http_request.h");
const NGINX_SSL: Source = Page("nginx, ngx_http_ssl_module", "https://nginx.org/en/docs/http/ngx_http_ssl_module.html#errors");
const AWS: Source = Page("AWS, Application Load Balancer troubleshooting", "https://docs.aws.amazon.com/elasticloadbalancing/latest/application/load-balancer-troubleshooting.html");
const SHOPIFY: Source = Page("Shopify API response codes", "https://shopify.dev/docs/api/usage/response-codes");
const ESRI: Source = Page("Esri, REST authentication", "https://developers.arcgis.com/documentation/security-and-authentication/reference/rest-authentication-operations/");
const CLOUDFLARE: Source = Page("Cloudflare 5xx errors", "https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-5xx-errors/");

pub static CODES: &[Code] = &[
    // ---- 1xx ----
    Code {
        code: 100,
        name: "Continue",
        source: Rfc(9110, "15.2.1"),
        meaning: "The server has received the first part of the request and has not rejected it. The client should send the rest.",
        causes: &["The client sent Expect: 100-continue and waits before it uploads a large body (curl does this)."],
        retry: NotNeeded,
        advice: WAIT_FINAL,
        headers: &[("Expect", Request, "100-continue asks for this response")],
        cache: None,
        ..BASE
    },
    Code {
        code: 101,
        name: "Switching Protocols",
        source: Rfc(9110, "15.2.2"),
        meaning: "The server agrees to change the protocol on this connection, as the client asked.",
        causes: &["A WebSocket connection was opened."],
        retry: NotNeeded,
        advice: "Not an error. Go on with the new protocol on the same connection.",
        headers: &[("Upgrade", Response, "the new protocol; required"), ("Upgrade", Request, "the protocol the client asked for")],
        cache: None,
        ..BASE
    },
    Code {
        code: 102,
        name: "Processing",
        source: Rfc(2518, "10.1"),
        meaning: "The server has the complete request and is still working on it.",
        causes: &["A WebDAV operation on many files takes long, and the server wants to prevent a timeout."],
        retry: NotNeeded,
        advice: WAIT_FINAL,
        cache: None,
        notes: &["Hardly used: the WebDAV standard dropped it in 2007 (RFC 4918), but it is still registered."],
        ..BASE
    },
    Code {
        code: 103,
        name: "Early Hints",
        source: Rfc(8297, "2"),
        meaning: "The server sends some headers early, so that the browser can load styles, scripts or fonts while the page is still being prepared.",
        causes: &["The site or its CDN has early hints switched on."],
        retry: NotNeeded,
        advice: WAIT_FINAL,
        headers: &[("Link", Response, "what to load, for example </style.css>; rel=preload; as=style")],
        cache: None,
        ..BASE
    },
    Code {
        code: 104,
        name: "Upload Resumption Supported",
        registration: Temporary,
        source: Page("draft-ietf-httpbis-resumable-upload", "https://datatracker.ietf.org/doc/draft-ietf-httpbis-resumable-upload/"),
        meaning: "The server can resume this upload if it is interrupted.",
        causes: &["The client started an upload in the resumable way that the draft describes."],
        retry: NotNeeded,
        advice: "Not an error. Go on with the upload; if it breaks off, ask the upload address how much has arrived and send the rest.",
        headers: &[("Location", Response, "the address of the upload, for resuming it")],
        cache: None,
        notes: &["Registered temporarily, until 2027-11-13, for a standard that is still a draft. Details can change."],
        ..BASE
    },
    // ---- 2xx ----
    Code {
        code: 200,
        name: "OK",
        source: Rfc(9110, "15.3.1"),
        meaning: "The request succeeded. For GET the body is the requested content, for POST the result of the action.",
        causes: &["Everything worked.", "Some APIs also answer 200 when something failed and put the error in the body, so check the body."],
        retry: NotNeeded,
        advice: DONE,
        headers: &[("ETag", Response, "optional: a version mark, useful for later conditional requests")],
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 201,
        name: "Created",
        source: Rfc(9110, "15.3.2"),
        meaning: "The request succeeded and created something new.",
        causes: &["A POST or PUT created a record or a file."],
        retry: NotNeeded,
        advice: "Not needed. Repeating a POST could create a second one.",
        headers: &[("Location", Response, "the address of the new item; if it is missing, the item is at the requested address")],
        ..BASE
    },
    Code {
        code: 202,
        name: "Accepted",
        source: Rfc(9110, "15.3.3"),
        meaning: "The server has accepted the request but has not finished the work. The work can still fail later.",
        causes: &["The job went into a queue or runs in the background."],
        retry: NotNeeded,
        advice: "Do not send it again. Look up the state of the job; the response should say where.",
        ..BASE
    },
    Code {
        code: 203,
        name: "Non-Authoritative Information",
        source: Rfc(9110, "15.3.4"),
        meaning: "The request succeeded, but a proxy on the way changed the content that the server sent.",
        causes: &["A proxy compresses, filters or rewrites content."],
        retry: NotNeeded,
        advice: DONE,
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 204,
        name: "No Content",
        source: Rfc(9110, "15.3.5"),
        meaning: "The request succeeded and there is nothing to send back. The response has no body.",
        causes: &["A DELETE, or saving with PUT, worked.", "A CORS preflight request (OPTIONS) was answered."],
        retry: NotNeeded,
        advice: "Not needed: the request succeeded. Do not try to parse the empty body as JSON.",
        headers: &[("ETag", Response, "optional: the version that is now stored")],
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 205,
        name: "Reset Content",
        source: Rfc(9110, "15.3.6"),
        meaning: "The request succeeded, and the client should clear the form it was sent from. The response has no body.",
        causes: &["Data entry with one form for many records. Rare in practice."],
        retry: NotNeeded,
        advice: DONE,
        ..BASE
    },
    Code {
        code: 206,
        name: "Partial Content",
        source: Rfc(9110, "15.3.7"),
        meaning: "The server sends only the part of the file that was asked for.",
        causes: &["A video or audio player loads in pieces.", "A download is being resumed."],
        retry: NotNeeded,
        advice: "Not needed. Ask for the parts that are still missing.",
        headers: &[
            ("Content-Range", Response, "which part it is; required for a single part"),
            ("Content-Type", Response, "multipart/byteranges if there are several parts"),
            ("Range", Request, "the part that the client asked for"),
        ],
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 207,
        name: "Multi-Status",
        source: Rfc(4918, "11.1"),
        meaning: "The request covered several items. The body gives a separate status for each.",
        causes: &["A WebDAV request on a folder.", "An API that accepts batches."],
        retry: NotNeeded,
        advice: "Read the status of each item in the body, and repeat only those that failed and can be repeated.",
        notes: &["The status does not mean success: every item can have failed."],
        ..BASE
    },
    Code {
        code: 208,
        name: "Already Reported",
        source: Rfc(5842, "7.1"),
        meaning: "Used inside a 207 response: this WebDAV folder was already listed, so it is not listed again.",
        causes: &["The same folder is linked in several places on a WebDAV server."],
        retry: NotNeeded,
        advice: DONE,
        ..BASE
    },
    Code {
        code: 226,
        name: "IM Used",
        source: Rfc(3229, "10.4.1"),
        meaning: "The server sends only the changes since the version that the client has (delta encoding). IM stands for instance manipulation.",
        causes: &["The client asked for a delta with the A-IM header. Rare: some feed readers do."],
        retry: NotNeeded,
        advice: DONE,
        headers: &[("A-IM", Request, "the kinds of delta that the client accepts"), ("IM", Response, "the kind that was used"), ("ETag", Response, "the current version; required")],
        ..BASE
    },
    // ---- 3xx ----
    Code {
        code: 300,
        name: "Multiple Choices",
        source: Rfc(9110, "15.4.1"),
        meaning: "The content exists in several versions, and the client should choose one.",
        causes: &["Several formats or languages without an automatic choice. Rare."],
        retry: Redirect,
        advice: "Do not repeat the same request. Choose one of the addresses in the response.",
        headers: &[("Location", Response, "optional: the version that the server prefers")],
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 301,
        name: "Moved Permanently",
        source: Rfc(9110, "15.4.2"),
        meaning: "The page or resource has a new address for good. Links should be changed to the new one.",
        causes: &["A redirect from http to https, or from www to the bare domain.", "A page or site moved.", "The slash at the end of the address is missing."],
        retry: Redirect,
        advice: "Do not repeat the same request. Go to the address in Location, and use it from now on.",
        headers: &[LOCATION],
        cache: Some(ByDefault),
        notes: &["The client may change a POST to GET when it follows this redirect, and browsers do. Use 308 to keep the method."],
        ..BASE
    },
    Code {
        code: 302,
        name: "Found",
        other_names: &["Moved Temporarily"],
        source: Rfc(9110, "15.4.3"),
        meaning: "The page or resource is at another address for now. Keep using the original address.",
        causes: &["A redirect to a login page or after a login.", "A temporary campaign or maintenance page."],
        retry: Redirect,
        advice: "Do not repeat the same request. Go to the address in Location this time, and use the original address the next time.",
        headers: &[LOCATION],
        notes: &["The client may change a POST to GET when it follows this redirect, and browsers do. Use 307 to keep the method, or 303 if GET is what you want."],
        ..BASE
    },
    Code {
        code: 303,
        name: "See Other",
        source: Rfc(9110, "15.4.4"),
        meaning: "The answer to the request is at another address and should be fetched with GET.",
        causes: &["A form was sent, and the server redirects to a result page so that reloading does not send the form again."],
        retry: Redirect,
        advice: "Do not repeat the same request. Fetch the address in Location with GET.",
        headers: &[LOCATION],
        notes: &["The next request is a GET (or HEAD), whatever the method of the first one was."],
        ..BASE
    },
    Code {
        code: 304,
        name: "Not Modified",
        source: Rfc(9110, "15.4.5"),
        meaning: "The content has not changed since the client last loaded it, so the server does not send it again. The response has no body.",
        causes: &["The browser asked whether its cached copy is still current, and it is."],
        retry: NotNeeded,
        advice: "Not an error. Use the copy in the cache. If you have none, ask again without If-None-Match and If-Modified-Since.",
        headers: &[
            ("If-None-Match", Request, "the version that the client has"),
            ("If-Modified-Since", Request, "the date of the client's copy"),
            ("ETag", Response, "the current version; required if a 200 response would have it"),
        ],
        cache: None,
        ..BASE
    },
    Code {
        code: 305,
        name: "Use Proxy",
        source: Rfc(9110, "15.4.6"),
        meaning: "Meant that the resource can only be reached through a proxy. Deprecated.",
        causes: &["None today. If you see it, the server is very old or wrongly configured."],
        retry: No,
        advice: "Do not follow it: a server could use it to send traffic through a proxy of its choice.",
        ..BASE
    },
    Code {
        code: 306,
        name: "(Unused)",
        other_names: &["Switch Proxy"],
        registration: Reserved,
        source: Rfc(9110, "15.4.7"),
        meaning: "Has no meaning. An early draft used the code; since then it is reserved.",
        causes: &["None in a server that follows the standard."],
        retry: No,
        advice: "Nothing defines what to do. A client treats it as 300.",
        ..BASE
    },
    Code {
        code: 307,
        name: "Temporary Redirect",
        source: Rfc(9110, "15.4.8"),
        meaning: "The page or resource is at another address for now, and the client must repeat the request there with the same method. Keep using the original address.",
        causes: &["A temporary redirect of an API or a form.", "The browser itself changed http to https because of HSTS. The browser tools show this as 307, and no server sent it."],
        retry: Redirect,
        advice: "Do not repeat the request at the same address. Send it to the address in Location, with the same method and body.",
        headers: &[LOCATION],
        notes: &["The method must not change: a POST stays a POST. The older 302 allows a change to GET."],
        ..BASE
    },
    Code {
        code: 308,
        name: "Permanent Redirect",
        source: Rfc(9110, "15.4.9"),
        meaning: "The page or resource has a new address for good, and the client repeats the request there with the same method.",
        causes: &["An API or site moved, or changed from http to https, and POST requests must arrive as POST."],
        retry: Redirect,
        advice: "Do not repeat the request at the same address. Send it to the address in Location, with the same method and body, and use that address from now on.",
        headers: &[LOCATION],
        cache: Some(ByDefault),
        notes: &["The method does not change: a POST stays a POST. The older 301 allows a change to GET.", "Very old clients do not know this code (it is from 2014)."],
        ..BASE
    },
    // ---- 4xx ----
    Code {
        code: 400,
        name: "Bad Request",
        source: Rfc(9110, "15.5.1"),
        meaning: "The server cannot or will not process the request because something in it is wrong.",
        causes: &["Broken JSON, or a missing or wrong parameter.", "Characters in the address that are not encoded.", "Cookies that are damaged or too large."],
        retry: AfterChange,
        advice: "The body often says what is wrong. In a browser, delete the cookies of the site.",
        ..BASE
    },
    Code {
        code: 401,
        name: "Unauthorized",
        source: Rfc(9110, "15.5.2"),
        meaning: "The request has no valid login data. The server does not know who is asking.",
        causes: &["The Authorization header is missing.", "The token has expired or is wrong.", "The user name or password is wrong."],
        retry: AfterChange,
        advice: "With new or corrected login data. The same data gets the same answer.",
        headers: &[("WWW-Authenticate", Response, "how to log in, for example Bearer or Basic; required"), ("Authorization", Request, "the login data")],
        notes: &["If the server knows who you are but does not allow the action, the code is 403."],
        ..BASE
    },
    Code {
        code: 402,
        name: "Payment Required",
        source: Rfc(9110, "15.5.3"),
        meaning: "Reserved for future use. The standard gives it no meaning, but some APIs use it for unpaid bills or used-up credit.",
        causes: &["The account of the API has no credit, or a payment failed. See the documentation of the service."],
        retry: AfterChange,
        advice: "Usually only after paying or changing the plan.",
        ..BASE
    },
    Code {
        code: 403,
        name: "Forbidden",
        source: Rfc(9110, "15.5.4"),
        meaning: "The server understood the request and refuses it. If login data was sent, it is not enough for this.",
        causes: &["The account lacks the permission or role.", "A firewall, bot protection, IP or country block.", "Wrong file permissions, or no index page in the folder."],
        retry: AfterChange,
        advice: "Do not repeat it automatically with the same login data. Other login data or more rights can help.",
        notes: &["A server may answer 404 instead, to hide that the resource exists."],
        ..BASE
    },
    Code {
        code: 404,
        name: "Not Found",
        source: Rfc(9110, "15.5.5"),
        meaning: "The server has nothing at this address, or does not want to say that it does. It does not say whether this is permanent.",
        causes: &["A typing error in the address, or an old link.", "The page was deleted or moved without a redirect.", "The route is missing in the application, or an ID does not exist."],
        retry: No,
        advice: "The same request will most likely get the same answer. Check the address. An exception is something created a moment ago that the server does not show yet.",
        cache: Some(ByDefault),
        notes: &["If the removal is permanent and the server knows it, 410 is the better code."],
        ..BASE
    },
    Code {
        code: 405,
        name: "Method Not Allowed",
        source: Rfc(9110, "15.5.6"),
        meaning: "The address exists, but not for this method, for example POST where only GET works.",
        causes: &["The wrong method, or the right method at the wrong address.", "A redirect turned a POST into a GET."],
        retry: AfterChange,
        advice: "With a method that the Allow header lists.",
        headers: &[("Allow", Response, "the methods that work; required")],
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 406,
        name: "Not Acceptable",
        source: Rfc(9110, "15.5.7"),
        meaning: "The server cannot send the content in a format, language or encoding that the client accepts.",
        causes: &["The Accept header asks for a format that the server does not have.", "A security filter such as ModSecurity refused the request with this code."],
        retry: AfterChange,
        advice: "With another Accept header, or without one.",
        headers: &[("Accept", Request, "the formats that the client accepts"), ("Accept-Language", Request, "the languages"), ("Accept-Encoding", Request, "the compression methods")],
        ..BASE
    },
    Code {
        code: 407,
        name: "Proxy Authentication Required",
        source: Rfc(9110, "15.5.8"),
        meaning: "Like 401, but the proxy between the client and the server asks for a login.",
        causes: &["A company proxy needs a user name and password, and the program does not send them."],
        retry: AfterChange,
        advice: "With valid login data for the proxy.",
        headers: &[("Proxy-Authenticate", Response, "how to log in at the proxy; required"), ("Proxy-Authorization", Request, "the login data for the proxy")],
        ..BASE
    },
    Code {
        code: 408,
        name: "Request Timeout",
        other_names: &["Request Time-out"],
        source: Rfc(9110, "15.5.9"),
        meaning: "The client took too long to send the request, so the server stopped waiting.",
        causes: &["A slow or broken connection, often during an upload.", "The browser opened a connection and did not use it."],
        retry: Yes,
        advice: "Yes, on a new connection. This goes for POST too, because the server did not get the complete request.",
        notes: &["If it was the server that took too long, the code is 504."],
        ..BASE
    },
    Code {
        code: 409,
        name: "Conflict",
        source: Rfc(9110, "15.5.10"),
        meaning: "The request does not fit the current state of the resource.",
        causes: &["Somebody else changed the record in the meantime.", "An item with this name or ID already exists."],
        retry: AfterChange,
        advice: "After resolving the conflict, for example by loading the current version and applying the change to it.",
        ..BASE
    },
    Code {
        code: 410,
        name: "Gone",
        source: Rfc(9110, "15.5.11"),
        meaning: "The resource was removed, most likely for good. Links to it should be removed too.",
        causes: &["The content was deleted on purpose.", "An old version of an API was switched off."],
        retry: No,
        advice: "No. Delete the link or the bookmark.",
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 411,
        name: "Length Required",
        source: Rfc(9110, "15.5.12"),
        meaning: "The server wants to know the size of the body before it accepts the request.",
        causes: &["A POST or PUT without a Content-Length header, for example with chunked transfer."],
        retry: AfterChange,
        advice: "With a Content-Length header.",
        headers: &[("Content-Length", Request, "the size of the body in bytes")],
        ..BASE
    },
    Code {
        code: 412,
        name: "Precondition Failed",
        source: Rfc(9110, "15.5.13"),
        meaning: "The request was tied to a condition, and the condition is not true, so the server did nothing.",
        causes: &["The record has changed since the client read it (If-Match with an old ETag).", "The item already exists (If-None-Match: *)."],
        retry: AfterChange,
        advice: "After loading the current version, with its ETag.",
        headers: &[("If-Match", Request, "only if the version is still this one"), ("If-Unmodified-Since", Request, "only if it has not changed since this date"), ("If-None-Match", Request, "only if the version is not this one")],
        ..BASE
    },
    Code {
        code: 413,
        name: "Content Too Large",
        other_names: &["Payload Too Large", "Request Entity Too Large"],
        source: Rfc(9110, "15.5.14"),
        meaning: "The body of the request is larger than the server accepts.",
        causes: &["An uploaded file is too large.", "A limit of the web server, such as client_max_body_size in nginx (1 MB unless changed)."],
        retry: AfterChange,
        advice: "With a smaller body, or after raising the limit. Unchanged only if the response has a Retry-After header.",
        headers: &[("Retry-After", Response, "present if the condition is temporary: how long to wait")],
        ..BASE
    },
    Code {
        code: 414,
        name: "URI Too Long",
        other_names: &["Request-URI Too Long", "Request-URI Too Large"],
        source: Rfc(9110, "15.5.15"),
        meaning: "The address is longer than the server accepts.",
        causes: &["Form data that belongs in a POST body is in the address.", "A redirect loop makes the address longer each time."],
        retry: AfterChange,
        advice: "With a shorter address, or with POST and the data in the body.",
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 415,
        name: "Unsupported Media Type",
        source: Rfc(9110, "15.5.16"),
        meaning: "The server does not accept the format of the body.",
        causes: &["The Content-Type header is missing or wrong, for example text/plain instead of application/json.", "The body is compressed in a way that the server does not support."],
        retry: AfterChange,
        advice: "With a format that the server accepts and the matching Content-Type.",
        headers: &[("Content-Type", Request, "the format of the body"), ("Accept", Response, "optional: the formats that would work"), ("Accept-Encoding", Response, "the compression methods that would work")],
        ..BASE
    },
    Code {
        code: 416,
        name: "Range Not Satisfiable",
        other_names: &["Requested Range Not Satisfiable"],
        source: Rfc(9110, "15.5.17"),
        meaning: "The part of the file that was asked for does not exist, for example because it starts after the end.",
        causes: &["A download is resumed although the file is already complete or has become shorter."],
        retry: AfterChange,
        advice: "With another range, or without the Range header to get the whole file.",
        headers: &[("Range", Request, "the part that the client asked for"), ("Content-Range", Response, "the actual size, for example bytes */47022")],
        ..BASE
    },
    Code {
        code: 417,
        name: "Expectation Failed",
        source: Rfc(9110, "15.5.18"),
        meaning: "The server or a proxy cannot do what the Expect header asks for.",
        causes: &["An old server or proxy does not support Expect: 100-continue."],
        retry: AfterChange,
        advice: "Without the Expect header.",
        headers: &[("Expect", Request, "in practice always 100-continue")],
        ..BASE
    },
    Code {
        code: 418,
        name: "(Unused)",
        other_names: &["I'm a teapot"],
        registration: Reserved,
        source: Rfc(9110, "15.5.19"),
        meaning: "\"I'm a teapot\", an April Fools' joke of 1998 (RFC 2324): a teapot refuses to brew coffee. The code is reserved so that it gets no real meaning.",
        causes: &["A joke.", "Some sites use it to turn away bots."],
        retry: No,
        advice: "No. If a real site sends it, it probably blocks automatic requests.",
        ..BASE
    },
    Code {
        code: 421,
        name: "Misdirected Request",
        source: Rfc(9110, "15.5.20"),
        meaning: "The request reached a server that is not responsible for this host name.",
        causes: &["The browser reused an HTTP/2 connection for another host name with the same certificate.", "The TLS host name (SNI) and the Host header do not match."],
        retry: Yes,
        advice: "Yes, with any method, but over a new connection.",
        ..BASE
    },
    Code {
        code: 422,
        name: "Unprocessable Content",
        other_names: &["Unprocessable Entity"],
        source: Rfc(9110, "15.5.21"),
        meaning: "The server can read the request, but what it says cannot be carried out.",
        causes: &["A value breaks a rule, for example an invalid email address or an end date before the start date."],
        retry: AfterChange,
        advice: "After correcting the values. Many APIs list the wrong fields in the body.",
        ..BASE
    },
    Code {
        code: 423,
        name: "Locked",
        source: Rfc(4918, "11.3"),
        meaning: "The file or folder is locked (WebDAV).",
        causes: &["Somebody has the document open for editing.", "A lock was left behind after a crash."],
        retry: AfterChange,
        advice: "After the lock is released, or with the token of the lock if it is yours.",
        headers: &[("If", Request, "holds the token of the lock")],
        ..BASE
    },
    Code {
        code: 424,
        name: "Failed Dependency",
        source: Rfc(4918, "11.4"),
        meaning: "The action was not carried out because another action that it depends on failed (WebDAV).",
        causes: &["One command in a batch failed, so the rest failed with it."],
        retry: AfterChange,
        advice: "After solving the first error, which has a status of its own.",
        ..BASE
    },
    Code {
        code: 425,
        name: "Too Early",
        source: Rfc(8470, "5.2"),
        meaning: "The request arrived in the first data of a resumed TLS connection (0-RTT), where an attacker could replay it. The server does not want to risk that.",
        causes: &["TLS 1.3 early data is on, and the request could change something."],
        retry: Yes,
        advice: "Yes, after the TLS handshake is complete and not as early data. Browsers do this on their own.",
        headers: &[("Early-Data", Request, "1 if a proxy received the request as early data")],
        ..BASE
    },
    Code {
        code: 426,
        name: "Upgrade Required",
        source: Rfc(9110, "15.5.22"),
        meaning: "The server refuses the request with this protocol but may accept it with another one.",
        causes: &["A normal request to an address that accepts only WebSocket.", "The version of HTTP is too old for the server."],
        retry: AfterChange,
        advice: "With a protocol that the Upgrade header names.",
        headers: &[("Upgrade", Response, "the protocols that work; required")],
        ..BASE
    },
    Code {
        code: 428,
        name: "Precondition Required",
        source: Rfc(6585, "3"),
        meaning: "The server accepts this change only with a condition, so that nobody overwrites the work of others by mistake.",
        causes: &["A PUT, PATCH or DELETE without an If-Match header."],
        retry: AfterChange,
        advice: "With If-Match and the ETag of the version that you read.",
        headers: &[("If-Match", Request, "the version that you want to change")],
        cache: Some(Never),
        ..BASE
    },
    Code {
        code: 429,
        name: "Too Many Requests",
        source: Rfc(6585, "4"),
        meaning: "The client sent too many requests in a given time (rate limiting).",
        causes: &["A limit of an API, per key, user or IP address.", "A program that sends requests in a loop without a pause.", "Many users behind one IP address."],
        retry: Yes,
        advice: "Yes, after waiting as long as Retry-After says. Without that header, wait longer before each try, and send fewer requests from then on. This normally goes for POST too, because the request was refused before it was carried out.",
        headers: &[RETRY_AFTER],
        cache: Some(Never),
        ..BASE
    },
    Code {
        code: 431,
        name: "Request Header Fields Too Large",
        source: Rfc(6585, "5"),
        meaning: "The headers of the request are too large, together or one of them.",
        causes: &["Too many or too large cookies.", "A very long token or Referer."],
        retry: AfterChange,
        advice: "With smaller headers. In a browser, delete the cookies of the site.",
        headers: &[("Cookie", Request, "the most common reason")],
        cache: Some(Never),
        ..BASE
    },
    Code {
        code: 451,
        name: "Unavailable For Legal Reasons",
        source: Rfc(7725, "3"),
        meaning: "The content is blocked because of a legal demand.",
        causes: &["A court order or an authority requires the block.", "A site blocks visitors from some countries because of their laws, for example from the EU."],
        retry: No,
        advice: "No. It can work from another country, where the demand does not apply.",
        headers: &[("Link", Response, "who blocks it, with rel=\"blocked-by\"")],
        cache: Some(ByDefault),
        also: &[("Microsoft Exchange ActiveSync", "Redirect", "the mailbox is on another server, named in the X-MS-Location header")],
        ..BASE
    },
    // ---- 5xx ----
    Code {
        code: 500,
        name: "Internal Server Error",
        source: Rfc(9110, "15.6.1"),
        meaning: "Something unexpected went wrong in the server. The code says nothing about the reason.",
        causes: &["An error in the program that nobody handled.", "The database or the configuration has a problem.", "Wrong file permissions or an error in .htaccess."],
        retry: IfIdempotent,
        advice: "a few times, waiting longer before each try. If the error stays, only the operator can fix it; the reason is in the server log.",
        ..BASE
    },
    Code {
        code: 501,
        name: "Not Implemented",
        source: Rfc(9110, "15.6.2"),
        meaning: "The server does not support what the request needs, usually the method, for any address.",
        causes: &["A misspelled or very rare method.", "A feature of an API that does not exist yet."],
        retry: No,
        advice: "No, the server lacks the function. If the method works at other addresses, the code should be 405.",
        cache: Some(ByDefault),
        ..BASE
    },
    Code {
        code: 502,
        name: "Bad Gateway",
        source: Rfc(9110, "15.6.3"),
        meaning: "A proxy or load balancer got an invalid answer from the server behind it.",
        causes: &["The application behind the proxy has crashed or is restarting.", "The proxy uses the wrong port or protocol."],
        retry: IfIdempotent,
        advice: SERVER_TRIES,
        ..BASE
    },
    Code {
        code: 503,
        name: "Service Unavailable",
        other_names: &["Service Temporarily Unavailable"],
        source: Rfc(9110, "15.6.4"),
        meaning: "The server cannot handle the request at the moment. This is usually temporary.",
        causes: &["Too much load.", "Maintenance.", "No healthy server behind the load balancer."],
        retry: IfIdempotent,
        advice: "after waiting as long as Retry-After says. Without that header, wait longer before each try.",
        headers: &[RETRY_AFTER],
        ..BASE
    },
    Code {
        code: 504,
        name: "Gateway Timeout",
        other_names: &["Gateway Time-out"],
        source: Rfc(9110, "15.6.5"),
        meaning: "A proxy or load balancer waited too long for the server behind it.",
        causes: &["A slow database query or a long calculation.", "The server behind the proxy cannot be reached.", "The timeout of the proxy is too short."],
        retry: IfIdempotent,
        advice: "a few times, waiting longer before each try. The server may have finished the work although the answer was lost.",
        notes: &["If it was the client that took too long, the code is 408."],
        ..BASE
    },
    Code {
        code: 505,
        name: "HTTP Version Not Supported",
        source: Rfc(9110, "15.6.6"),
        meaning: "The server does not support the major version of HTTP that the request uses.",
        causes: &["A malformed first line of the request, for example a space in the address.", "A very old or a very new client."],
        retry: AfterChange,
        advice: "With another version of HTTP.",
        ..BASE
    },
    Code {
        code: 506,
        name: "Variant Also Negotiates",
        source: Rfc(2295, "8.1"),
        meaning: "The server is wrongly configured: the version of the content that it chose wants to choose a version itself.",
        causes: &["An error in the content negotiation setup. Very rare."],
        retry: No,
        advice: "No, the operator has to correct the configuration.",
        ..BASE
    },
    Code {
        code: 507,
        name: "Insufficient Storage",
        source: Rfc(4918, "11.5"),
        meaning: "The server has no room to store what the request needs (WebDAV). This counts as temporary.",
        causes: &["The disk is full.", "The storage quota of the account is used up."],
        retry: AfterChange,
        advice: "Not automatically: if a user started the request, it must not be repeated until the user asks again. Free some space first.",
        ..BASE
    },
    Code {
        code: 508,
        name: "Loop Detected",
        source: Rfc(5842, "7.2"),
        meaning: "The server stopped because it ran into an endless loop while it went through a folder with all subfolders (WebDAV).",
        causes: &["A WebDAV folder contains a link to a folder above it."],
        retry: No,
        advice: "No, the loop has to be removed first. If the host uses CloudLinux, see the other meaning: a later try can work then.",
        also: &[("hosts with CloudLinux, often with cPanel", "Resource Limit Is Reached", "the account has used up its share of processes; try again later")],
        ..BASE
    },
    Code {
        code: 510,
        name: "Not Extended",
        registration: Obsolete,
        source: Rfc(2774, "7"),
        meaning: "The request lacks an extension that the server requires. Belongs to an experiment that was given up.",
        causes: &["None today."],
        retry: AfterChange,
        advice: "With the extensions that the response asks for.",
        notes: &["Marked as obsolete in the registry: the experiment behind it (RFC 2774) is historic."],
        ..BASE
    },
    Code {
        code: 511,
        name: "Network Authentication Required",
        source: Rfc(6585, "6"),
        meaning: "The network, not the website, wants a login first.",
        causes: &["The login page of a Wi-Fi network in a hotel, airport or train."],
        retry: AfterChange,
        advice: "After logging in to the network. Open any page in a browser to get to the login.",
        cache: Some(Never),
        ..BASE
    },
    // ---- not in the registry ----
    Code {
        code: 419,
        name: "Page Expired",
        used_by: "Laravel",
        source: Page("Laravel source, 419.blade.php", "https://github.com/laravel/framework/blob/master/src/Illuminate/Foundation/Exceptions/views/419.blade.php"),
        meaning: "The protection token (CSRF) of a form is missing or has expired.",
        causes: &["The form was open for too long.", "The @csrf field is missing in the form.", "The session cookie is not sent."],
        retry: AfterChange,
        advice: "After reloading the page, which gives a new token.",
        ..VENDOR
    },
    Code {
        code: 420,
        name: "Enhance Your Calm",
        used_by: "Twitter, in older versions of its API",
        source: Page("Twitter response codes, archived 2019", "https://webarchive.library.unt.edu/web/20190805172319/https://developer.twitter.com/en/docs/basics/response-codes"),
        meaning: "The client sent too many requests. The registered code for this is 429.",
        causes: &["The rate limit was reached."],
        retry: Yes,
        advice: "Yes, after a pause.",
        also: &[("Spring Framework, in older versions", "Method Failure", "a method failed; from an early draft of WebDAV")],
        ..VENDOR
    },
    Code {
        code: 430,
        name: "Shopify Security Rejection",
        used_by: "Shopify",
        source: SHOPIFY,
        meaning: "Shopify refused the request because it looked malicious.",
        causes: &["Many requests from one address, for example by a crawler.", "A request that looks like an attack."],
        retry: AfterChange,
        advice: "Shopify advises to split it into several smaller requests.",
        ..VENDOR
    },
    Code {
        code: 440,
        name: "Login Timeout",
        used_by: "Microsoft Exchange (Outlook on the web) and IIS",
        source: Page("http.dev, 440", "https://http.dev/440"),
        meaning: "The session has expired, and the user has to log in again.",
        causes: &["Too long without activity."],
        retry: AfterChange,
        advice: "After logging in again.",
        ..VENDOR
    },
    Code {
        code: 444,
        name: "No Response",
        other_names: &["Connection Closed Without Response"],
        used_by: "nginx",
        source: Page("nginx, return directive", "https://nginx.org/en/docs/http/ngx_http_rewrite_module.html#return"),
        meaning: "nginx closed the connection without sending anything. The code appears only in the log of the server; the client sees a broken connection.",
        causes: &["A rule in the configuration (return 444) turns away unwanted requests, for example with an unknown host name."],
        retry: No,
        advice: "No, the server refuses such requests on purpose.",
        ..VENDOR
    },
    Code {
        code: 449,
        name: "Retry With",
        used_by: "Microsoft (WebDAV extensions)",
        source: Page("Microsoft MS-WDV, 449", "https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-wdv/83ecf19f-e0f8-4706-aae5-ba618f52f100"),
        meaning: "The request lacks information that the server needs. The client should add it and send the request again.",
        causes: &["The client did not send data about itself that the server wants."],
        retry: AfterChange,
        advice: "With the missing information in the Ms-Echo-Reply header.",
        headers: &[("Ms-Echo-Request", Response, "what the server wants to know; required"), ("Ms-Echo-Reply", Request, "the answer to it")],
        ..VENDOR
    },
    Code {
        code: 460,
        name: "Client Closed Connection",
        used_by: "AWS Application Load Balancer",
        source: AWS,
        meaning: "The client closed the connection before the load balancer could answer. Appears in the log of the load balancer.",
        causes: &["The timeout of the client is shorter than that of the load balancer.", "The application is slow."],
        retry: IfIdempotent,
        advice: "with a longer timeout in the client.",
        notes: &["AWS gives this code no name; the name here is a description."],
        ..VENDOR
    },
    Code {
        code: 463,
        name: "Too Many IP Addresses in X-Forwarded-For",
        used_by: "AWS Application Load Balancer",
        source: AWS,
        meaning: "The X-Forwarded-For header has more than 30 IP addresses.",
        causes: &["Too many proxies in a row, or a loop between proxies."],
        retry: AfterChange,
        advice: "With a shorter X-Forwarded-For header.",
        headers: &[("X-Forwarded-For", Request, "the chain of addresses, at most 30")],
        notes: &["AWS gives this code no name; the name here is a description."],
        ..VENDOR
    },
    Code {
        code: 464,
        name: "Incompatible Protocol Version",
        used_by: "AWS Application Load Balancer",
        source: AWS,
        meaning: "The protocol of the request does not fit the protocol of the servers behind the load balancer.",
        causes: &["An HTTP/1.1 request to a target group for HTTP/2 or gRPC, or the reverse."],
        retry: AfterChange,
        advice: "With the protocol of the target group, or after changing the target group.",
        notes: &["AWS gives this code no name; the name here is a description."],
        ..VENDOR
    },
    Code {
        code: 494,
        name: "Request Header Too Large",
        used_by: "nginx",
        source: NGINX,
        meaning: "The headers or cookies are too large. nginx uses the code internally and in error_page rules. The registered code is 431.",
        causes: &["Too many or too large cookies.", "A low limit in large_client_header_buffers."],
        retry: AfterChange,
        advice: "With smaller headers. In a browser, delete the cookies of the site.",
        ..VENDOR
    },
    Code {
        code: 495,
        name: "SSL Certificate Error",
        used_by: "nginx",
        source: NGINX_SSL,
        meaning: "The certificate that the client sent is not valid.",
        causes: &["The client certificate has expired or is from the wrong issuer."],
        retry: AfterChange,
        advice: "With a valid client certificate.",
        ..VENDOR
    },
    Code {
        code: 496,
        name: "SSL Certificate Required",
        used_by: "nginx",
        source: NGINX_SSL,
        meaning: "The server wants a certificate from the client, and the client sent none.",
        causes: &["No client certificate is installed or selected."],
        retry: AfterChange,
        advice: "With a client certificate.",
        ..VENDOR
    },
    Code {
        code: 497,
        name: "HTTP Request Sent to HTTPS Port",
        used_by: "nginx",
        source: NGINX_SSL,
        meaning: "The client spoke plain HTTP to a port that expects HTTPS.",
        causes: &["http:// instead of https:// in an address with a port, such as http://example.com:443."],
        retry: AfterChange,
        advice: "With https:// in the address.",
        ..VENDOR
    },
    Code {
        code: 498,
        name: "Invalid Token",
        used_by: "Esri ArcGIS",
        source: ESRI,
        meaning: "The access token has expired or is not valid.",
        causes: &["The token is too old.", "The token was made for another address or server."],
        retry: AfterChange,
        advice: "With a new token.",
        ..VENDOR
    },
    Code {
        code: 499,
        name: "Client Closed Request",
        used_by: "nginx, Cloudflare",
        source: NGINX,
        meaning: "The client closed the connection before the server could answer. Appears in the log of the server; the client never sees it.",
        causes: &["The user left the page or pressed stop.", "The timeout of the client or of a load balancer is shorter than the server needs."],
        retry: IfIdempotent,
        advice: "with a longer timeout in the client. The server may have finished the work.",
        also: &[("Esri ArcGIS", "Token Required", "the request needs an access token and has none")],
        ..VENDOR
    },
    Code {
        code: 509,
        name: "Bandwidth Limit Exceeded",
        used_by: "hosts with cPanel",
        source: Page("cPanel, HTTP error codes", "https://docs.cpanel.net/knowledge-base/web-services/http-error-codes-and-quick-fixes/"),
        meaning: "The website has used up the traffic that its hosting plan allows.",
        causes: &["Many visitors or bots, or large downloads."],
        retry: No,
        advice: "Not before the limit starts again, often in the next month, or the operator gets more traffic.",
        ..VENDOR
    },
    Code {
        code: 520,
        name: "Web Server Returned an Unknown Error",
        other_names: &["Web Server Returns an Unknown Error"],
        used_by: "Cloudflare",
        source: CLOUDFLARE,
        meaning: "The server behind Cloudflare sent an empty, unknown or unexpected answer.",
        causes: &["The application crashed.", "The headers of the response are too large.", "A firewall resets the connection."],
        retry: IfIdempotent,
        advice: SERVER_TRIES,
        ..VENDOR
    },
    Code {
        code: 521,
        name: "Web Server Is Down",
        used_by: "Cloudflare",
        source: CLOUDFLARE,
        meaning: "The server behind Cloudflare refuses the connection.",
        causes: &["The web server is not running.", "A firewall blocks the addresses of Cloudflare."],
        retry: IfIdempotent,
        advice: "later. As a visitor you can only wait; the operator has to fix the server.",
        ..VENDOR
    },
    Code {
        code: 522,
        name: "Connection Timed Out",
        used_by: "Cloudflare",
        source: CLOUDFLARE,
        meaning: "Cloudflare could not connect to the server behind it in time.",
        causes: &["The server is overloaded or switched off.", "A firewall drops the packets of Cloudflare.", "The DNS entry has the wrong IP address."],
        retry: IfIdempotent,
        advice: SERVER_TRIES,
        ..VENDOR
    },
    Code {
        code: 523,
        name: "Origin Is Unreachable",
        used_by: "Cloudflare",
        source: CLOUDFLARE,
        meaning: "Cloudflare finds no network route to the server behind it.",
        causes: &["The IP address in the DNS entry is wrong or has changed.", "A routing problem between the networks."],
        retry: IfIdempotent,
        advice: SERVER_TRIES,
        ..VENDOR
    },
    Code {
        code: 524,
        name: "A Timeout Occurred",
        used_by: "Cloudflare",
        source: CLOUDFLARE,
        meaning: "Cloudflare reached the server, but the server did not answer in time (125 seconds unless changed).",
        causes: &["A long report, export or database query.", "The server is overloaded."],
        retry: IfIdempotent,
        advice: "a few times. The server may have finished the work. Long jobs should run in the background.",
        ..VENDOR
    },
    Code {
        code: 525,
        name: "SSL Handshake Failed",
        used_by: "Cloudflare",
        source: CLOUDFLARE,
        meaning: "Cloudflare and the server behind it could not set up an encrypted connection.",
        causes: &["The server has no certificate, or port 443 is closed.", "Both sides have no TLS version or cipher in common."],
        retry: IfIdempotent,
        advice: "later, but it rarely helps. The operator has to fix the TLS setup.",
        ..VENDOR
    },
    Code {
        code: 526,
        name: "Invalid SSL Certificate",
        used_by: "Cloudflare",
        source: CLOUDFLARE,
        meaning: "Cloudflare cannot verify the certificate of the server behind it.",
        causes: &["The certificate has expired, is self-signed or is for another name, and the mode Full (strict) is on."],
        retry: No,
        advice: "No, the operator has to install a valid certificate.",
        ..VENDOR
    },
    Code {
        code: 527,
        name: "Railgun Listener to Origin Error",
        other_names: &["Railgun Error"],
        used_by: "Cloudflare, no longer in use",
        source: Page("http.dev, 527", "https://http.dev/527"),
        meaning: "The connection between Cloudflare and its Railgun software at the server failed. Railgun has been discontinued.",
        causes: &["None today."],
        retry: IfIdempotent,
        advice: SERVER_TRIES,
        ..VENDOR
    },
    Code {
        code: 529,
        name: "Site Is Overloaded",
        used_by: "Qualys SSL Labs, Anthropic API",
        source: Page("SSL Labs API documentation", "https://github.com/ssllabs/ssllabs-scan/blob/master/ssllabs-api-docs-v3.md"),
        meaning: "The service has too much load at the moment, from all users together. The registered code for this is 503.",
        causes: &["High traffic at the service. It is not your own rate limit, which would be 429."],
        retry: IfIdempotent,
        advice: "after a pause, waiting longer before each try. SSL Labs asks for about 30 minutes.",
        ..VENDOR
    },
    Code {
        code: 530,
        name: "Origin DNS Error",
        used_by: "Cloudflare, Shopify",
        source: Page("Cloudflare, error 530", "https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-5xx-errors/error-530/"),
        meaning: "Cloudflare cannot resolve the host name of the server behind it.",
        causes: &["The DNS entry of the server is missing or wrong. The page usually shows a second error number, such as 1016."],
        retry: IfIdempotent,
        advice: "later. The operator has to correct the DNS entry.",
        also: &[("Pantheon", "Site Frozen", "the website was put to sleep because nobody used it")],
        ..VENDOR
    },
    Code {
        code: 540,
        name: "Temporarily Disabled",
        used_by: "Shopify",
        source: SHOPIFY,
        meaning: "This address of the API is switched off for a short time.",
        causes: &["Shopify has disabled the function for now."],
        retry: IfIdempotent,
        advice: "later; the address should come back soon.",
        ..VENDOR
    },
    Code {
        code: 561,
        name: "Unauthorized (Identity Provider Error)",
        used_by: "AWS Application Load Balancer",
        source: AWS,
        meaning: "The login service (identity provider) reported an error when the load balancer tried to log the user in.",
        causes: &["Wrong settings for the login service. The access log has the reason."],
        retry: AfterChange,
        advice: "After correcting the login settings.",
        ..VENDOR
    },
    Code {
        code: 562,
        name: "JWKS Request Failed",
        used_by: "AWS Application Load Balancer",
        source: AWS,
        meaning: "The load balancer could not load the keys (JWKS) that it needs to check a token.",
        causes: &["The address of the keys is wrong, cannot be reached or gives an invalid answer."],
        retry: IfIdempotent,
        advice: "a few times. If it stays, the address of the keys has to be checked.",
        ..VENDOR
    },
    Code {
        code: 599,
        name: "Network Connect Timeout Error",
        used_by: "some proxies and client libraries, such as Tornado",
        source: Page("Tornado source, httpclient.py", "https://github.com/tornadoweb/tornado/blob/master/tornado/httpclient.py"),
        meaning: "There was no answer at all, for example because of a timeout. The program that sent the request makes up this code; no server sent it.",
        causes: &["The server cannot be reached or is too slow.", "The timeout of the client is too short."],
        retry: IfIdempotent,
        advice: SERVER_TRIES,
        ..VENDOR
    },
];

const VENDOR: Code = Code { registration: Unofficial, cache: None, ..BASE };

pub fn find(code: u16) -> Option<&'static Code> {
    CODES.iter().find(|c| c.code == code)
}
