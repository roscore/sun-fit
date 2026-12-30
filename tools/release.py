"""Trunk post-build hook. Remove machine-specific panic source prefixes."""
import os
from pathlib import Path
import re

stage = Path(os.environ["TRUNK_STAGING_DIR"])
wasm = stage / "sun-fit_bg.wasm"
data = wasm.read_bytes()
# Only replace known build roots immediately before Rust source tree markers.
# Padding preserves the size of each static string and every Wasm offset.
roots = {
    Path.home() / ".cargo": b"registry",
    Path.home() / ".rustup": b"toolchains",
    Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")): b"registry",
    Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup")): b"toolchains",
    Path.cwd(): b"src",
}
for root, marker in roots.items():
    for name in {str(root.resolve()), root.resolve().as_posix()}:
        for sep in (b"/", b"\\"):
            prefix = name.encode() + sep + marker + sep
            data = data.replace(prefix, b"_" * (len(prefix) - 1) + b"/")
wasm.write_bytes(data)

# wasm-bindgen includes an informational MDN comment. Drop only that line.
js = stage / "sun-fit.js"
note = ("// https:" + "/" * 2 + "developer.mozilla.org/en-US/docs/Web/JavaScript/"
        "Reference/Operators/typeof#description")
lines = js.read_text(encoding="utf-8").splitlines(keepends=True)
js.write_text("".join(line for line in lines if line.strip() != note), encoding="utf-8")

# With script injection disabled Trunk may leave its inert Rust build link.
index = stage / "index.html"
html = index.read_text(encoding="utf-8")
html = re.sub(r'<link data-trunk rel="rust" [^>]*>', "", html)
index.write_text(html, encoding="utf-8")
