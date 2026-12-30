"""Fail closed on unknown binaries and scan both the work tree and release."""
import os
from pathlib import Path
import re
import subprocess
import sys

root = Path.cwd()
registry = ('source = "registry+https:' + '/' * 2 + 'github.com/rust-lang/crates.io-index"')
rules = {
    "absolute URL": r"(?i)(?:[a-z][a-z0-9+.-]*:[/\\]{2}|(?:mailto|tel):|(?<![:/])//[\w-]+(?:\.[\w-]+)+[/:\s])",
    "local path": r"(?i)(?:[a-z]:[\\/]|(?:^|[\\/])(?:users|home|private|mnt|volumes|documents and settings|tmp|var/tmp|opt|root|workspace|workspaces|runner|desktop|appdata|\.cargo|\.rustup)[\\/]|\\\\[a-z0-9.-]+\\)",
    "email": r"(?i)[\w.%+-]+@[\w.-]+\.[a-z]{2,}",
    "IP address": r"(?<![\d.])(?:\d{1,3}\.){3}\d{1,3}(?![\d.])",
    "phone": r"(?<!\d)(?:\+82[- .]?1[016789]|01[016789])[- .]?\d{3,4}[- .]?\d{4}(?!\d)",
    "identity number": r"(?<!\d)\d{6}-[1-8]\d{6}(?!\d)",
    "secret": (r"(?i)(?:gh[pousr]_[a-z0-9]{20,}|github_pat_[a-z0-9_]{20,}|"
               r"sk-[a-z0-9_-]{20,}|(?:AKIA|ASIA)[A-Z0-9]{16}|xox[baprs]-[\w-]{10,}|"
               r"-----BEGIN (?:[A-Z0-9]+ )?PRIVATE KEY-----|"
               r"(?:password|api[_-]?key|access[_-]?token|secret)\s*[:=]\s*['\"]?[\w./+-]{8,})"),
}


def scan(name, text):
    if name == "Cargo.lock":
        text = "\n".join(line for line in text.splitlines() if line != registry)
    if name == "dist/sun-fit.js":
        text = text.replace('Original error:' + r'\n", e);', "")
    for label, pattern in rules.items():
        match = re.search(pattern, text, re.MULTILINE)
        if match:
            line = text.count("\n", 0, match.start()) + 1
            raise ValueError(f"{label} at line {line}")


def check_gif(data):
    """Walk the entire container, rejecting comments, plain text and metadata."""
    pos = 0

    def take(n):
        nonlocal pos
        pos += n
        if pos > len(data):
            raise ValueError("truncated GIF")
        return data[pos-n:pos]

    def palette(flags):
        if flags & 128:
            take(6 << (flags & 7))

    if take(6) not in (b"GIF87a", b"GIF89a"):
        raise ValueError("bad GIF header")
    palette(take(7)[4])
    frames = 0
    while True:
        tag = take(1)
        if tag == b";" and pos == len(data) and frames:
            return
        if tag == b",":
            frames += 1
            palette(take(9)[8])
            if not 2 <= take(1)[0] <= 8:
                raise ValueError("bad GIF compression")
            while size := take(1)[0]:
                take(size)
        elif tag == b"!":
            kind = take(1)
            if kind == b"\xf9" and take(1) == b"\x04":
                take(4)
            elif kind == b"\xff" and take(13) == b"\x0bNETSCAPE2.0\x03":
                if take(1) != b"\x01":
                    raise ValueError("bad GIF loop")
                take(2)
            else:
                raise ValueError("GIF metadata extension")
            if take(1) != b"\0":
                raise ValueError("extra GIF metadata")
        else:
            raise ValueError("bad GIF or trailing data")


def inspect(path):
    name = path.as_posix()
    scan("", name)
    if path.is_symlink() or not path.is_file():
        raise ValueError("unexpected link or non-file")
    data = path.read_bytes()
    if name == "docs/demo.gif":
        check_gif(data)
    elif name == "dist/sun-fit_bg.wasm":
        if not data.startswith(b"\0asm\x01\0\0\0"):
            raise ValueError("invalid WASM header")
        scan(name, data.decode("latin1"))
        for offset in (0, 1):
            scan(name, data[offset:].decode("utf-16-le", errors="ignore"))
    else:
        text = data.decode("utf-8-sig")
        if re.search(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]", text):
            raise ValueError("unexpected binary")
        scan(name, text)


files = subprocess.check_output([
    "git", "-c", "safe.directory=" + root.as_posix(),
    "ls-files", "-z", "--cached", "--others", "--exclude-standard",
])
paths = {Path(os.fsdecode(p)) for p in files.split(b"\0") if p}
dist = Path("dist")
required = {"index.html", "style.css", "boot.js", "sun-fit.js", "sun-fit_bg.wasm"}
if dist.is_symlink() or not all((dist / n).is_file() for n in required):
    sys.exit("Missing release assets. Run trunk build --release first.")
paths.update(p for p in dist.rglob("*") if p.is_symlink() or not p.is_dir())
errors = 0
for path in sorted(paths):
    try:
        inspect(path)
    except (OSError, ValueError) as error:
        print(f"FAIL {path.as_posix()} – {error}", file=sys.stderr)
        errors += 1
if errors:
    sys.exit(1)
print(f"Privacy check passed for {len(paths)} source and release files.")
