#!/usr/bin/env python3
"""Fill a *.template.ps1 with KEY=VALUE pairs: render.py TEMPLATE OUT KEY=VALUE..."""
import pathlib, sys
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
for pair in sys.argv[3:]:
    key, value = pair.split("=", 1)
    text = text.replace(f"__{key}__", value)
assert "__" not in text.replace("__relConfig", ""), "unfilled placeholder"
pathlib.Path(sys.argv[2]).write_text(text, encoding="utf-8")
