#!/usr/bin/env python3
"""Robustness smoke test: call tools with hostile input and fail on crashes.

Usage:
  scripts/smoke-tools.py <slug>...        # build a CLI with only these tools, test them
  scripts/smoke-tools.py --bin <gizza> [<slug>...]   # use an existing CLI (default: all its tools)

A tool may reject any of this input; it may not trap, hang, or claim success
with output that is not what it promised. Per tool, every parameter at once is
set to: nothing, defaults, empty, negative, the largest allowed value, an
invalid enum / over-max number, and a Unicode string. Then the main text
parameter alone gets 200 KB of prose, 200 KB without a space, and the Unicode
string, and tools with a `json` output mode must emit parseable JSON.

Tools that fetch their input (`url`, `ref`, ...) or need the network are skipped:
they would test the network, not the tool. Expected values are out of scope;
that is what each tool's own tests are for.
"""
import argparse
import json
import os
import select
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CALL_TIMEOUT = 20
BOOT_TIMEOUT = 300
# The search for random primes takes from a second to about a minute.
SLOW_TOOLS = {"generate-rsa-key-pair": 180, "dkim-generate": 180}
FETCHING_PARAMS = {"url", "ref", "urls", "refs", "sources", "files"}
NETWORK_TOOLS = {
    "css-select-extract", "ffmpeg", "graphql-introspect", "http-request", "image-background-remove-ai",
    "image-fetch", "imagine", "password-pwned-check", "recipe-extract", "weather-forecast", "web-fetch",
}
UNICODE = 'é😀\u0301\u202e\ufeff\t\r\n"\\\'<>{}[] 🇳🇿 ß İ ǆ \u0000 a\u0300'
PROSE = 'Lorem ipsum, dolor-sit 42 3.14 2024-01-31 {"a":[1,2]} <b>x</b>; \n' * 3000
UNBROKEN = "A" * 200_000
KINDS = ["none", "defaults", "empty", "negative", "maximum", "invalid", "unicode"]
TRAPS = ("WASM handle error", "WASM error", "wasm `unreachable`", "wasm 'unreachable'")


def value(p, kind):
    """A value of the parameter's declared type for this kind of call."""
    t, enum = p.get("type"), p.get("enum")
    if t == "array":
        return []
    if t == "object":
        return {}
    if kind == "defaults":
        if "default" in p:
            return p["default"]
        if enum:
            return enum[0]
        return {"boolean": False, "string": "test 123"}.get(t, max(1, p.get("minimum", 1)))
    if t == "boolean":
        return kind in ("negative", "maximum", "unicode")
    if enum:
        return {"maximum": enum[-1], "invalid": "zzz-not-an-enum"}.get(kind, enum[0])
    if t in ("integer", "number"):
        big = 9007199254740993 if t == "integer" else 1e308
        return {
            "empty": 0,
            "negative": -1,
            "maximum": p.get("maximum", big),
            "invalid": p["maximum"] + 1 if "maximum" in p else 4294967296,
            "unicode": 1.5,
        }[kind]
    return {"empty": "", "negative": "-1", "maximum": "9" * 26, "invalid": "x", "unicode": UNICODE}[kind]


class Gizza:
    """One long-lived `gizza mcp` process, restarted after a hang or crash."""

    def __init__(self, binary):
        self.binary, self.proc, self.id = str(binary), None, 0
        self.cwd = tempfile.TemporaryDirectory(prefix="gizza-smoke-")
        self.start()

    def stop(self):
        if self.proc:
            self.proc.kill()
            self.proc.wait()

    def start(self):
        self.stop()
        self.buf = b""
        env = {**os.environ, "TMPDIR": self.cwd.name}
        self.proc = subprocess.Popen(
            [self.binary, "mcp"], cwd=self.cwd.name, env=env,
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        )
        hello = {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "smoke", "version": "0"}}
        if "result" not in self.rpc("initialize", hello, BOOT_TIMEOUT, restart=False):
            sys.exit(f"error: {self.binary} mcp did not start")
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def send(self, message):
        self.proc.stdin.write((json.dumps(message) + "\n").encode())
        self.proc.stdin.flush()

    def rpc(self, method, params, timeout, restart=True):
        self.id += 1
        failure = None
        try:
            self.send({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params})
        except BrokenPipeError:
            failure = "process died"
        end = time.monotonic() + timeout
        while not failure:
            while b"\n" in self.buf:
                line, self.buf = self.buf.split(b"\n", 1)
                try:
                    reply = json.loads(line)
                except ValueError:
                    continue
                if isinstance(reply, dict) and reply.get("id") == self.id:
                    return reply
            left = end - time.monotonic()
            if left <= 0:
                failure = f"no answer in {timeout}s"
            elif select.select([self.proc.stdout], [], [], left)[0]:
                chunk = os.read(self.proc.stdout.fileno(), 1 << 20)
                if not chunk:
                    failure = "process died"
                self.buf += chunk
        if restart:
            self.start()
        return {"failure": failure}

    def call(self, tool, args):
        """(problem or None, succeeded, text)"""
        r = self.rpc("tools/call", {"name": tool, "arguments": args}, SLOW_TOOLS.get(tool, CALL_TIMEOUT))
        if "failure" in r:
            return r["failure"], False, ""
        result = r.get("result", {})
        text = " ".join(c.get("text", "") for c in result.get("content", []) if isinstance(c, dict))
        text = text or json.dumps(r.get("error", ""))
        failed = "error" in r or bool(result.get("isError"))
        # Only an error can be a trap: a tool may legitimately print these words.
        crashed = failed and any(t in text for t in TRAPS)
        return ("crashed (wasm trap)" if crashed else None), not failed, text


def smoke(gizza, tool):
    """Yield (severity, case, problem) for one tool."""
    schema = tool["inputSchema"]
    props, required = schema.get("properties", {}), schema.get("required") or []
    name = tool["name"]

    for kind in KINDS:
        args = {} if kind == "none" else {k: value(p, kind) for k, p in props.items()}
        problem, _, _ = gizza.call(name, args)
        if problem:
            # Work factors at their documented maximum may be slow, not broken.
            slow = kind == "maximum" and problem.startswith("no answer")
            yield ("warning" if slow else "error"), kind, problem

    free_text = lambda k: props[k].get("type") == "string" and not props[k].get("enum")
    main = next(filter(free_text, [k for k in required if k in props]), None) or next(filter(free_text, props), None)
    base = {k: value(p, "defaults") for k, p in props.items() if k in required or "default" in p}
    if main:
        for label, text in (("200 KB prose", PROSE), ("200 KB unbroken", UNBROKEN), ("unicode", UNICODE)):
            problem, _, _ = gizza.call(name, {**base, main: text})
            if problem:
                yield "error", f"{main}={label}", problem

    for k, p in props.items():
        if "json" not in (p.get("enum") or []) or not any(w in k for w in ("output", "format", "mode", "style")):
            continue
        for kind in ("defaults", "unicode"):
            args = {**{n: value(q, kind) for n, q in props.items()}, k: "json"}
            problem, ok, text = gizza.call(name, args)
            if ok and k in ("output", "output_format"):
                try:
                    json.loads(text, parse_constant=lambda c: (_ for _ in ()).throw(ValueError(f"{c} is not JSON")))
                except ValueError as e:
                    yield "error", f"{k}=json, {kind}", f"output is not valid JSON: {e}"


def build(slugs):
    env = {**os.environ, "GIZZA_BLOCKS": " ".join(slugs)}
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "cli/target"))
    # Release: an unoptimised interpreter is slow enough to look like a hang.
    print(f"building a CLI with {len(slugs)} tool(s)...", flush=True)
    subprocess.run(["cargo", "build", "-q", "--release", "--manifest-path", str(ROOT / "cli/Cargo.toml")], env=env, check=True)
    return target / "release/gizza"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--bin", type=Path, help="existing gizza binary to test instead of building one")
    ap.add_argument("slugs", nargs="*")
    a = ap.parse_args()
    if not a.bin and not a.slugs:
        ap.error("name at least one tool, or pass --bin")
    gizza = Gizza(a.bin.resolve() if a.bin else build(a.slugs))
    tools = {t["name"]: t for t in gizza.rpc("tools/list", {}, BOOT_TIMEOUT)["result"]["tools"]}
    missing = [s for s in a.slugs if s not in tools]
    if missing:
        sys.exit(f"error: not in this CLI: {', '.join(missing)}")

    errors = tested = 0
    for name in a.slugs or sorted(tools):
        props = tools[name]["inputSchema"].get("properties", {})
        if name in NETWORK_TOOLS or FETCHING_PARAMS & set(props):
            print(f"skip  {name} (fetches its input)")
            continue
        tested += 1
        found = list(smoke(gizza, tools[name]))
        for severity, case, problem in found:
            errors += severity == "error"
            print(f"{severity}: {name}: {case}: {problem}", flush=True)
        if a.slugs and not found:
            print(f"ok    {name}")
    gizza.stop()
    print(f"{tested} tool(s) tested, {errors} error(s)")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
