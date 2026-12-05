"""Build a single-file Translationum explorer for offline use."""

import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    output = parser.parse_args().output
    web = Path(__file__).resolve().parent
    reports = {
        name: json.loads((web / "examples" / f"bnf-{name}.json").read_text(encoding="utf-8"))
        for name in ("camus", "kafka")
    }
    examples = json.dumps(reports, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")
    css = (web / "style.css").read_text(encoding="utf-8")
    js = (web / "explorer.js").read_text(encoding="utf-8")
    html = (web / "index.html").read_text(encoding="utf-8")
    html = html.replace('<link rel="stylesheet" href="style.css">', f"<style>{css}</style>")
    html = html.replace('<script src="explorer.js" defer></script>', "")
    html = html.replace(
        "</body>",
        f'<script id="bundled-examples" type="application/json">{examples}</script>\n'
        f"<script>{js}</script>\n</body>",
    )
    output.write_text(html, encoding="utf-8")


if __name__ == "__main__":
    main()
