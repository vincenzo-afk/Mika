#!/usr/bin/env python3
"""Validates every schema and each *.example.json against its schema."""
import json, pathlib, sys
try:
    import jsonschema
except ImportError:
    sys.exit("pip install jsonschema (use --break-system-packages on PEP 668 systems)")
root = pathlib.Path(__file__).resolve().parent.parent / "schemas"
ok = True
for sp in sorted(root.glob("*.schema.json")):
    schema = json.loads(sp.read_text())
    jsonschema.Draft202012Validator.check_schema(schema)
    stem = sp.name.replace(".schema.json", "")
    for ex in root.glob(f"{stem}*.example.json"):
        try:
            jsonschema.validate(json.loads(ex.read_text()), schema)
            print("ok  ", ex.name)
        except jsonschema.ValidationError as e:
            ok = False; print("FAIL", ex.name, e.message)
    print("ok  ", sp.name)
sys.exit(0 if ok else 1)
