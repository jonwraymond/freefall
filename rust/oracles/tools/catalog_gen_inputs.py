"""Generated inputs for `rust/oracles/catalog/` → `rust/oracles/catalog/inputs.jsonl`.

Both vendors' entries as they arrive and as they arrive broken: missing or
falsy ids, architectures and modality lists that are None, empty, strings or
the wrong type, context lengths that are numbers, numeric strings or junk;
whole answers with no list in them and unknown vendors (a JSON body cannot carry
Infinity or an integer past 64 bits, so neither is generated); cached rows and models
for the filters and the JSON shape; fetch times for the date line. Test data only.

    python rust/oracles/tools/catalog_gen_inputs.py
"""

from __future__ import annotations

import json
import math
import random
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "catalog" / "inputs.jsonl"
rng = random.Random(11)
cases: list[dict] = []


def codec(value):
    """JSON values as the recorder writes them: a non-finite float as `{"$num": ...}`."""
    if isinstance(value, float) and not math.isfinite(value):
        return {"$num": "NaN" if math.isnan(value) else ("Infinity" if value > 0 else "-Infinity")}
    if isinstance(value, list):
        return [codec(v) for v in value]
    if isinstance(value, dict):
        return {k: codec(v) for k, v in value.items()}
    return value


def add(fn: str, *args) -> None:
    cases.append({"fn": fn, "args": [codec(a) for a in args]})


MAYBE = (None, "", 0, False, [], {}, "text", "image", "tools", 5, 1.5, True, [1], {"a": 1}, "xxx", -7)
IDS = ("gpt-4o", "anthropic/claude-3.5-sonnet", "openai/gpt-4o-mini", "a", "", 0, None, [], {}, 5, 1.5, True, "  ", "x y", "日本語", "1e5", -1)
NAMES = ("GPT-4o", None, "", 0, [], "Claude 3.5 Sonnet", "日本語モデル", False, 3.25, {}, "a" * 200)
CONTEXTS = (None, 0, 128000, "4096", "1_024", " 12 ", "+5", 1.5, -3, True, False, "abc", "", "1.0", "0x10", [], {}, [1], 2**40, -(2**40), 2**62)

for _ in range(900):
    vendor = rng.choice(("openrouter", "vercel"))
    entry = {
        "id": rng.choice(IDS),
        "name": rng.choice(NAMES),
        "architecture": rng.choice(MAYBE) if vendor == "openrouter" else None,
        "input_modalities": rng.choice(MAYBE),
        "output_modalities": rng.choice(MAYBE),
        "supported_parameters": rng.choice(MAYBE),
        "context_length": rng.choice(CONTEXTS),
        "type": rng.choice(MAYBE),
        "tags": rng.choice(MAYBE),
        "modalities": rng.choice(MAYBE),
        "context_window": rng.choice(CONTEXTS),
    }
    entry = {k: v for k, v in entry.items() if rng.random() < 0.75}
    add("parser_flat", vendor, entry)
    if rng.random() < 0.25:
        add("parser_flat", rng.choice(("openai", "", "OPENROUTER", "vercel ")), entry)

ENTRIES = (
    {"id": "b/model", "name": "B", "architecture": {"input_modalities": ["image", "text"], "output_modalities": ["text"]}, "supported_parameters": ["tools"], "context_length": 200000},
    {"id": "a/model", "architecture": {"input_modalities": ["text"], "output_modalities": ["text"]}, "supported_parameters": [], "context_length": None},
    {"id": "c/vision-only", "architecture": {"input_modalities": ["image"], "output_modalities": ["image", "text"]}, "context_length": "8192"},
    {"id": "d/emb", "architecture": {"input_modalities": ["text"], "output_modalities": ["embeddings"]}},
    {"id": "", "name": "no id"},
    {"name": "missing id", "architecture": {}},
    {"id": 0},
    {"id": "e/badctx", "architecture": {}, "context_length": "abc"},
    {"id": "f/badarch", "architecture": "text", "context_length": 1},
    {"id": "g/strmods", "architecture": {"input_modalities": "image", "output_modalities": "text"}, "supported_parameters": "tools"},
    {"id": "h/vercel", "type": "language", "tags": ["vision", "tool-use"], "modalities": {"input": ["image"], "output": ["text"]}, "context_window": 128000},
    {"id": "i/vercel-emb", "type": "embedding", "tags": ["vision"]},
    {"id": "j/vercel-nomods", "type": "language", "supported_parameters": ["tools"]},
    {"id": "k/vercel-badtype", "type": None, "tags": "vision", "modalities": []},
    {"id": "l/vercel-listmods", "type": "language", "modalities": ["x"]},
    {"id": "m/floatctx", "architecture": None, "context_length": 1.5},
    {"id": "m/boolctx", "architecture": [], "context_length": True},
    {"id": "n/strname", "name": "", "architecture": {}, "supported_parameters": "tools"},
)
for vendor in ("openrouter", "vercel"):
    for entry in ENTRIES:
        add("parser_flat", vendor, entry)
    add("parse_flat", vendor, {"data": list(ENTRIES)})
    add("parse_flat", vendor, {"data": []})
    add("parse_flat", vendor, {"data": [1, "x", None, [], {"id": ""}, {"id": "z"}]})
    add("parse_flat", vendor, {"data": None})
    add("parse_flat", vendor, {})
    add("parse_flat", vendor, [])
    add("parse_flat", vendor, None)
    add("parse_flat", vendor, "data")
    add("parse_flat", vendor, {"data": {"id": "x"}})
    add("parse_flat", vendor, {"data": [ENTRIES[14], ENTRIES[15]]})
for vendor in ("openai", "", "OPENROUTER", None, "vercel ", 5):
    add("parse_flat", vendor, {"data": list(ENTRIES)})

ROWS = (
    {"id": "x", "name": "X", "vision": True, "tools": False, "context": 0, "tested": True},
    {"id": " x ", "name": "X", "vision": True, "tools": True, "context": -1},
    {"id": "", "name": "X", "vision": "false", "tools": True, "context": 0},
    {"id": "  ", "name": "X", "vision": True, "tools": True, "context": 0},
    {"id": "x", "name": None, "vision": True, "tools": True, "context": 0},
    {"id": "x", "name": "X", "vision": 1, "tools": True, "context": 0},
    {"id": "x", "name": "X", "vision": True, "tools": True, "context": True},
    {"id": "x", "name": "X", "vision": True, "tools": True, "context": 1.0},
    {"id": "x", "name": "X", "vision": True, "tools": True, "context": 2**40},
    {"id": 5, "name": "X", "vision": True, "tools": True, "context": 0},
    {"id": "x", "name": "X", "vision": True, "tools": True},
    {"name": "X", "vision": True, "tools": True, "context": 0},
    [1], "x", None, 5, True, [],
)
for row in ROWS:
    add("valid_cached_model_flat", row)
for _ in range(150):
    add("valid_cached_model_flat", {k: rng.choice(MAYBE + (True, False, 0, 2**62)) for k in ("id", "name", "vision", "tools", "context") if rng.random() < 0.8})

MODELS = (
    {"id": "a", "name": "A", "vision": True, "tools": True, "context": 1, "tested": False},
    {"id": "b", "name": "B", "vision": True, "tools": False, "context": 0, "tested": True},
    {"id": "c", "name": "C", "vision": False, "tools": True, "context": 0, "tested": False},
    {"id": "d", "name": "D", "vision": False, "tools": False, "context": 0, "tested": False},
)
for vision in (False, True):
    for tools in (False, True):
        add("filtered_flat", list(MODELS), vision, tools)
        add("filtered_flat", [], vision, tools)
for m in MODELS + ({"id": "x", "name": "X", "vision": 1, "tools": 0, "context": 0}, {"id": "x", "name": "X", "vision": True, "tools": True}):
    add("drives_freefall_flat", m)
for fetched_at in (0.0, 1.5, 101.0, 1e9, 1700000000.25, 1700000000.999, -1.0, -0.5, -86400.0, 4102444800.0, 253402300799.0, 1e12, 1e300, -1e300, float("inf"), float("-inf"), float("nan"), 0.1 + 0.2, 86399.999999, 86400.000001, 1e15, 1e16, 0.4999999, 0.5, 1.4999995, -0.0000005):
    add("catalog_date_flat", fetched_at)
for vendor in ("openrouter", "vercel", "", "x"):
    add("to_json_flat", vendor, 1700000000.0, "network", list(MODELS))
    add("to_json_flat", vendor, 101.0, "cache", [])
    add("to_json_flat", vendor, 1.5, "stale cache", [MODELS[0], {"id": "y", "name": "Y", "vision": True, "tools": True, "context": 2, "tested": True}])
add("to_json_flat", "openrouter", 1700000000.0, "network", [{"id": "z"}])

OUT.write_text("".join(json.dumps(c, ensure_ascii=False) + "\n" for c in cases))
print(f"{len(cases)} inputs -> {OUT}")
