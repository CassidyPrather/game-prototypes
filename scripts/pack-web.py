#!/usr/bin/env python3
"""Pack one built prototype into a single page that opens on a phone, offline.

    ./scripts/build-web.sh windfall
    ./scripts/pack-web.py windfall        # -> dist/windfall.html

For showing somebody a game before it is deployed. Sounds a game fetches at
runtime (Lantern Line's) are left out.
"""

import base64
import re
import sys
from pathlib import Path

if len(sys.argv) != 2:
    sys.exit(__doc__)
slug = sys.argv[1]
root = Path(__file__).resolve().parent.parent
web = root / "dist" / "web"
page = (web / "index.html").read_text()
style = re.search(r"<style>.*?</style>", page, re.S)[0]
wasm = base64.b64encode((web / f"{slug}.wasm").read_bytes()).decode()


def script(name: str) -> str:
    text = (web / name).read_text().replace("</script", "<\\/script")
    return f"<script>{text}</script>"


# The order web/index.html documents.
plugins = ["gl.js", "audio.js", "sapp_jsutils.js", "quad-storage.js"]
html = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{slug}</title>
{style}
</head>
<body>
<div id="status" class="center loading">loading</div>
<canvas id="glcanvas" tabindex="1"></canvas>
{"".join(script(name) for name in plugins)}
<script id="wasm" type="text/plain">{wasm}</script>
<script>
"use strict";
const status_ = document.getElementById("status");
window.addEventListener("error", (e) => {{ status_.textContent = "Something broke: " + e.message; }});
document.getElementById("glcanvas").addEventListener("contextmenu", (e) => e.preventDefault());
const text = atob(document.getElementById("wasm").textContent);
const bytes = Uint8Array.from(text, (c) => c.charCodeAt(0));
// gl.js fetches its wasm; hand it the bytes that are already here.
WebAssembly.compileStreaming = undefined;
window.fetch = () => Promise.resolve({{ arrayBuffer: () => Promise.resolve(bytes.buffer) }});
load("{slug}.wasm");
// See-through drawing lets the page show through the canvas, so take the
// status line away and put black behind it once the game is drawing.
const canvas_ = document.getElementById("glcanvas");
const waiting = setInterval(() => {{
    if (typeof wasm_exports !== "undefined" && wasm_exports) {{
        clearInterval(waiting);
        status_.remove();
        canvas_.style.background = "#000";
    }}
}}, 100);
</script>
</body>
</html>
"""
out = root / "dist" / f"{slug}.html"
out.write_text(html)
print(f"{out.relative_to(root)}: {len(html)} bytes")
