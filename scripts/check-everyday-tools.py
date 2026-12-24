#!/usr/bin/env python3
"""Check the everyday tools against answers this repo's code did not produce.

Every slug in tools/generator/checked-tools.txt needs at least one case here.
Expected values come from Python's standard library, ffprobe, or are worked out
by hand; none are copied from a tool's own output.

Usage: check-everyday-tools.py path/to/gizza
"""
import base64
import csv
import datetime as dt
import difflib
import hashlib
import hmac
import io
import json
import re
import subprocess
import sys
import tempfile
import urllib.parse
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GIZZA = str(Path(sys.argv[1]).resolve())
TMP = Path(tempfile.mkdtemp(prefix="everyday-"))
CASES = []


def case(slug):
    def add(fn):
        CASES.append((slug, fn))
        return fn
    return add


def run(slug, _out=None, **args):
    cmd = [GIZZA, "tool", slug, "--json", json.dumps(args)]
    if _out:
        cmd += ["--out", str(_out)]
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=120, cwd=TMP)
    if p.returncode:
        raise AssertionError(f"{slug} failed: {(p.stderr or p.stdout).strip()[-300:]}")
    return p.stdout.strip()


def same(got, want):
    if got != want:
        raise AssertionError(f"got {got!r}, want {want!r}")


def number(text):
    return float(re.search(r"-?\d[\d,]*\.?\d*(?:e-?\d+)?", text).group().replace(",", ""))


def close(got, want, tol=1e-6):
    if abs(got - want) > tol * max(1, abs(want)):
        raise AssertionError(f"got {got}, want {want}")


def media(*args):
    subprocess.run(["ffmpeg", "-v", "error", "-y", *map(str, args)], check=True)


def probe(path):
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "stream=codec_name,width,height:format=duration", "-of", "json", str(path)],
        capture_output=True, text=True, check=True).stdout
    d = json.loads(out)
    s = d["streams"][0]
    return s["codec_name"], s["width"], s["height"], float(d["format"].get("duration", 0))


def photo():
    p = TMP / "photo.png"
    if not p.exists():
        media("-f", "lavfi", "-i", "testsrc2=size=640x480,noise=alls=12", "-frames:v", "1", p)
    return p


@case("image-compress")
def _():
    jpg = TMP / "photo.jpg"
    media("-i", photo(), "-q:v", "2", jpg)
    for src in (jpg, ROOT / "tests/fixtures/photo-512.png"):
        out = TMP / f"small{src.suffix}"
        run("image-compress", _out=out, url=str(src))
        same(probe(out)[1:3], probe(src)[1:3])
        if out.stat().st_size >= src.stat().st_size:
            raise AssertionError(f"{src.suffix}: the result is not smaller")


@case("image-resize")
def _():
    out = TMP / "resized.png"
    run("image-resize", _out=out, url=str(photo()), width=320)
    same(probe(out)[1:3], (320, 240))


@case("image-convert")
def _():
    for fmt, codec in (("jpeg", "mjpeg"), ("webp", "webp"), ("png", "png")):
        out = TMP / f"converted.{fmt}"
        run("image-convert", _out=out, url=str(photo()), format=fmt)
        same(probe(out)[:3], (codec, 640, 480))


@case("video-compress")
def _():
    src, out = TMP / "clip.mp4", TMP / "clip-small.mp4"
    media("-f", "lavfi", "-i", "testsrc2=size=320x240:rate=15:duration=2", "-crf", "5", "-pix_fmt", "yuv420p", src)
    run("video-compress", _out=out, url=str(src), crf=32)
    _, w, h, seconds = probe(out)
    same((w, h), (320, 240))
    close(seconds, 2, 0.1)
    if out.stat().st_size >= src.stat().st_size:
        raise AssertionError("the result is not smaller")


@case("json-beautify")
def _():
    value = {"b": [1, 2.5, None, True], "a": {"é": "x\"y"}, "big": 12345678901234567890}
    same(run("json-beautify", json=json.dumps(value, ensure_ascii=False)), json.dumps(value, indent=2, ensure_ascii=False))
    same(run("json-beautify", json='{"a":[1]}', indent=4), json.dumps({"a": [1]}, indent=4))


@case("password-generator")
def _():
    seen = {json.loads(run("password-generator", length=24, symbols=False))["value"] for _ in range(3)}
    same(len(seen), 3)
    for p in seen:
        if not re.fullmatch(r"[A-Za-z0-9]{24}", p):
            raise AssertionError(f"not 24 letters and digits: {p!r}")


@case("calculator")
def _():
    for expr, want in (("2+2*3", 8), ("(1+2)*3/4", 2.25), ("2^10", 1024), ("-5+3", -2), ("0.1+0.2", 0.3), ("sqrt(2)", 2 ** 0.5)):
        close(number(run("calculator", expr=expr)), want)


@case("unit-converter")
def _():
    for value, a, b, want in ((26.2, "mi", "km", 26.2 * 1.609344), (100, "c", "f", 212), (1, "lb", "kg", 0.45359237), (1, "in", "cm", 2.54)):
        out = run("unit-converter", value=value, **{"from": a, "to": b})
        close(number(out.split("=")[-1]), want, 1e-4)


@case("percentage-calculator")
def _():
    for args, want in (
        (dict(mode="percent_of", percent=15, base=80), 12),
        (dict(mode="what_percent", part=30, whole=120), 25),
        (dict(mode="change", **{"from": 80, "to": 100}), 25),
    ):
        out = run("percentage-calculator", **args)
        found = [float(n.replace(",", "")) for n in re.findall(r"-?\d[\d,]*\.?\d*", out)]
        if not any(abs(n - want) < 1e-9 for n in found):
            raise AssertionError(f"{args}: {want} is not in {out!r}")


@case("word-count")
def _():
    text = "The quick brown fox.\nIt jumps over 2 dogs!\n\nNew paragraph"
    out = run("word-count", text=text).lower()
    for label, want in (("words", len(text.split())), ("characters", len(text))):
        m = re.search(rf"{label}\W+(\d+)|(\d+)\s+{label}", out)
        same(m and int(m.group(1) or m.group(2)), want)


@case("text-diff")
def _():
    a, b = "one\ntwo\nthree\n", "one\n2\nthree\nfour\n"
    want = [l for l in difflib.unified_diff(a.splitlines(), b.splitlines(), lineterm="") if l[:1] in "+-" and l[:3] not in ("+++", "---")]
    got = [l for l in run("text-diff", left=a, right=b).splitlines() if l[:1] in "+-" and l[:3] not in ("+++", "---")]
    same(got, want)


@case("json-diff")
def _():
    out = run("json-diff", left='{"a":1,"b":2,"same":[1,2]}', right='{"same":[1,2],"b":3,"c":4}')
    for key in ("a", "b", "c"):
        if not re.search(rf'["/.\s]{key}\b', out):
            raise AssertionError(f"{key} is missing from {out!r}")
    if "same" in out:
        raise AssertionError(f"reports an unchanged key: {out!r}")


@case("csv-cleaner")
def _():
    out = run("csv-cleaner", data='name,note\n Ada ,"x, y"\n\nAda,"x, y"\nBob,"say ""hi"""\n')
    same(list(csv.reader(io.StringIO(out))), [["name", "note"], ["Ada", "x, y"], ["Bob", 'say "hi"']])


@case("unix-timestamp-converter")
def _():
    for secs in (0, 1766534400, 951782400):
        want = dt.datetime.fromtimestamp(secs, dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S")
        if want not in run("unix-timestamp-converter", value=str(secs), mode="to-date").replace(" ", "T"):
            raise AssertionError(f"{secs}: no {want}")
    if "1709164800" not in run("unix-timestamp-converter", value="2024-02-29T00:00:00Z", mode="to-timestamp"):
        raise AssertionError("2024-02-29 is wrong")


@case("url-encode")
def _():
    text = "a b&c=d/é?100%"
    want = urllib.parse.quote(text, safe="!'()*")
    same(run("url-encode", text=text), want)
    same(run("url-encode", text=want, mode="decode"), text)


@case("jwt-decode")
def _():
    enc = lambda b: base64.urlsafe_b64encode(b).rstrip(b"=")
    head = enc(json.dumps({"alg": "HS256", "typ": "JWT"}).encode())
    body = enc(json.dumps({"sub": "user-42", "name": "Zoë", "exp": 1766534400}).encode())
    sig = enc(hmac.new(b"k", head + b"." + body, hashlib.sha256).digest())
    out = run("jwt-decode", token=b".".join((head, body, sig)).decode())
    for want in ("HS256", "user-42", "Zoë", "1766534400"):
        if want not in out:
            raise AssertionError(f"{want} is missing")


@case("regex-tester")
def _():
    text, pattern = "ada@example.com, bob@test.org", r"(\w+)@(\w+)\.\w+"
    out = run("regex-tester", text=text, pattern=pattern)
    for m in re.finditer(pattern, text):
        for want in (m.group(), *m.groups()):
            if want not in out:
                raise AssertionError(f"{want} is missing from {out!r}")


@case("cron-next-runs")
def _():
    # Weekdays at 09:30, from Friday 25 December 2026: Mon 28, Tue 29, Wed 30.
    out = run("cron-next-runs", expression="30 9 * * 1-5", after="2026-12-25T10:00:00Z", count=3)
    same(re.findall(r"2026-12-\d\d[T ]\d\d:\d\d", out.replace("T", " "))[-3:], ["2026-12-28 09:30", "2026-12-29 09:30", "2026-12-30 09:30"])


@case("hash-text")
def _():
    text = "héllo\nworld"
    for algorithm, name in (("md5", "md5"), ("sha1", "sha1"), ("sha256", "sha256"), ("sha512", "sha512"), ("sha3-256", "sha3_256"), ("blake2b-512", "blake2b")):
        want = hashlib.new(name, text.encode()).hexdigest()
        if want not in run("hash-text", text=text, algorithm=algorithm):
            raise AssertionError(f"{algorithm} is wrong")


@case("generate-uuid")
def _():
    ids = json.loads(run("generate-uuid", count=5))["uuids"]
    same(len(set(ids)), 5)
    for i in ids:
        same(uuid.UUID(i).version, 4)
    want = str(uuid.uuid5(uuid.NAMESPACE_DNS, "example.com"))
    if want not in run("generate-uuid", version="5", namespace="dns", name="example.com"):
        raise AssertionError("version 5 is wrong")


def main():
    listed = [l.strip() for l in (ROOT / "tools/generator/checked-tools.txt").read_text().splitlines()]
    listed = [l for l in listed if l and not l.startswith("#")]
    missing = sorted(set(listed) ^ {slug for slug, _ in CASES})
    failed = [f"{s}: in only one of checked-tools.txt and this script" for s in missing]
    for slug, fn in CASES:
        try:
            fn()
            print(f"ok   {slug}")
        except Exception as e:  # report every tool, not just the first
            failed.append(f"{slug}: {e}")
            print(f"FAIL {slug}: {e}")
    print(f"{len(CASES)} tools, {len(failed)} problems")
    sys.exit(bool(failed))


main()
