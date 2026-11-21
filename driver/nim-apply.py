#!/usr/bin/env python3
"""nim-apply.py — apply NIM codegen output to the working tree, deterministically.

Input: a file holding the NIM chat output (JSON envelope with a `content`
field, or raw markdown). The model must emit one fenced block per file.
Accepted fence headers (models vary — all three are parsed):

    ```rust filename=vancan/payout/payout.rs
    ```rust=vancan/payout/payout.rs
    ```vancan/payout/payout.rs

and mkdir blocks for directories:

    ```mkdir path=vancan/canner/
    ```

Parsing is span-based: a block runs from its opener to the next file
opener (or EOF); only the LAST fence in the span is stripped, so nested
fences inside file content survive. A trailing ACCEPT line is stripped
from the last block. Edge case: a file whose own content ends with a
fence loses that final fence — acceptable, no deliverable does that.

Rules:
- Only paths under the repo root (or the tricycle app dir, if given) are
  written. Absolute paths outside those roots and `..` are rejected.
- Writes are atomic: temp file in the same directory + os.replace.
  (Never open(w) directly on this filesystem.)
- Every mkdir gets a .gitkeep so git tracks the directory.
- Prints what it wrote. Exit 1 if no blocks found or a path is rejected.
"""
import json
import os
import re
import sys
import tempfile

FENCE_OPEN_RE = re.compile(r"```([^\n`]*)\n")
MKDIR_RE = re.compile(r"```mkdir\s+path=([^\s`]+)\s*```", re.DOTALL)
KNOWN_EXT = (".md", ".json", ".sql", ".rs", ".html", ".geojson", ".py",
             ".toml", ".js", ".ts", ".txt", ".css", ".sh")


def parse_file_path(info):
    """Return the file path from a fence info string, or None."""
    info = info.strip()
    if not info or info.startswith("mkdir"):
        return None
    m = re.search(r"filename=([^\s`]+)", info)
    if m:
        return m.group(1)
    if "=" in info:
        # ```lang=path form (no 'filename=' word)
        _lang, _, path = info.partition("=")
        path = path.strip()
        if path:
            return path
    # Bare path form: must look like a path (slash or known extension).
    if "/" in info or info.endswith(KNOWN_EXT):
        return info
    return None


def strip_trailing_fence_and_accept(span):
    """Drop a trailing ACCEPT line, then the last closing fence, from a span."""
    lines = span.rstrip("\n").split("\n")
    while lines and lines[-1].strip() == "":
        lines.pop()
    if lines and re.match(r"ACCEPT:\s*(PASS|FAIL)", lines[-1].strip()):
        lines.pop()
        while lines and lines[-1].strip() == "":
            lines.pop()
    if lines and lines[-1].strip() == "```":
        lines.pop()
    return "\n".join(lines) + "\n"


def safe_join(root, path):
    if os.path.isabs(path):
        ap = os.path.realpath(path)
        if not ap.startswith(os.path.realpath(root) + os.sep):
            raise ValueError(f"absolute path outside repo root: {path}")
        return ap
    ap = os.path.realpath(os.path.join(root, path))
    if not ap.startswith(os.path.realpath(root) + os.sep):
        raise ValueError(f"path escapes repo root: {path}")
    return ap


def atomic_write(path, content):
    d = os.path.dirname(path)
    os.makedirs(d, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=d, prefix=".nim-apply-")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            f.write(content)
        os.replace(tmp, path)
    except BaseException:
        try:
            os.unlink(tmp)
        except OSError:
            pass
        raise


def main():
    if len(sys.argv) < 2:
        print("usage: nim-apply.py <nim-output-file> [root] [extra-root]")
        return 1
    infile, root = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "."
    extra_root = sys.argv[3] if len(sys.argv) > 3 else None
    roots = [root] + ([extra_root] if extra_root else [])
    with open(infile, encoding="utf-8") as f:
        raw = f.read()
    try:
        text = json.loads(raw).get("content") or ""
    except (ValueError, AttributeError):
        text = raw
    if not text.strip():
        print("nim-apply: empty content")
        return 1
    # Find file-block openers in order.
    openers = []  # (path, content_start_offset)
    for m in FENCE_OPEN_RE.finditer(text):
        path = parse_file_path(m.group(1))
        if path is not None:
            openers.append((path, m.end()))
    wrote, made = [], []
    for i, (fname, start) in enumerate(openers):
        if i + 1 < len(openers):
            # Span ends at the next opener's own fence (the last ``` before
            # the next block's content starts); our closing fence stays in
            # the span and is stripped by strip_trailing_fence_and_accept.
            end = text.rfind("```", start, openers[i + 1][1])
            if end == -1:
                end = openers[i + 1][1]
        else:
            end = len(text)
        span = text[start:end]
        body = strip_trailing_fence_and_accept(span)
        target = None
        for r in roots:
            try:
                target = safe_join(r, fname)
                break
            except ValueError:
                continue
        if target is None:
            print(f"nim-apply: rejected path: {fname}")
            return 1
        atomic_write(target, body)
        wrote.append(os.path.relpath(target, root))
    for dpath in MKDIR_RE.findall(text):
        target = None
        for r in roots:
            try:
                target = safe_join(r, dpath)
                break
            except ValueError:
                continue
        if target is None:
            print(f"nim-apply: rejected mkdir path: {dpath}")
            return 1
        os.makedirs(target, exist_ok=True)
        keep = os.path.join(target, ".gitkeep")
        if not os.path.exists(keep):
            atomic_write(keep, "")
        made.append(os.path.relpath(target, root))
    if not wrote and not made:
        print("nim-apply: no filename= or mkdir blocks found")
        return 1
    for w in wrote:
        print(f"wrote {w}")
    for m in made:
        print(f"mkdir {m}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
