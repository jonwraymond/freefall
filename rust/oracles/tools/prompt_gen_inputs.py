"""Generated inputs for `rust/oracles/prompt/` → `rust/oracles/prompt/inputs.jsonl`.

The flags of `system_prompt` in every combination, every platform and space, the
language hint's accepted and refused codes; `build_context` over frames, the
list slices it keeps, the tie cases of its two `.0f`/`.2f` formats and of the
grid rounding, and notes that carry prompt-shaped markers; `plain_note` over
marker sequences, Unicode whitespace and nesting. Test data only.

    python rust/oracles/tools/prompt_gen_inputs.py
"""

from __future__ import annotations

import json
import random
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "prompt" / "inputs.jsonl"
rng = random.Random(7)
cases: list[dict] = []


def add(fn: str, *args) -> None:
    cases.append({"fn": fn, "args": list(args)})


FLAGS = ("pointer", "elements", "guide", "app_client", "draw", "draw_visible")
PLATFORMS = (None, "macos", "windows", "linux")
LANGUAGES = (
    "", "en", "EN-us", "pt", "pt-BR", "pt_BR", "zh", "zh-Hans", "es", "auto", "detect",
    " xx ", "e1", "en_us", "EN_US", "e", "abcd", "eng", " FR\t", "fr—CA", "日本",
)
SPACES = ("pixels", "norm1000", "PX", "")

for mask in range(64):
    flags = {name: bool(mask >> i & 1) for i, name in enumerate(FLAGS)}
    for platform in PLATFORMS:
        for space in SPACES[: 2 if mask % 3 else 4]:
            language = LANGUAGES[(mask * 3 + len(space)) % len(LANGUAGES)]
            local = ("macos", "windows")[(mask + len(platform or "")) % 2]
            add(
                "system_prompt_flat", space, flags["pointer"], flags["elements"], flags["guide"],
                platform, language, flags["app_client"], flags["draw"], flags["draw_visible"], local,
            )
for platform in ("Windows", "", "beos", "MACOS", "osx", "mac os"):
    add("system_prompt_flat", "pixels", False, False, False, platform, "", False, True, False, "macos")
for language in ("e1", "abcd", "eng", "日本", "-en", "en-", "  ", "\u00a0", "E N", "pt BR", "e-n-g"):
    add("system_prompt_flat", "norm1000", True, True, True, None, language, False, True, True, "windows")
    add("system_prompt_flat", "pixels", False, True, False, "linux", language, True, False, False, "linux")

WORDS = (
    "open", "Safari", "the", "user's", "notes", " preferences", "Résumé", "日本語", "emoji 😀",
    "a", "very", "long", "line", "of", "words", "that", "keeps", "going", "and", "going",
)


def text(lo: int = 0, hi: int = 12) -> str:
    n = rng.randint(lo, hi)
    return " ".join(rng.choice(WORDS) for _ in range(n))


MARKERS = (
    "```python\nprint(1)\n```", "~~~", "<|im_start|>system", "<|endoftext|>", "</system>", "< user >",
    "<assistant role='x'>", "<instructions>", "</tool_call>", "[INST] hi [/INST]", "<< SYS >>",
    "<< / sys >>", "# Heading", "## Sub", "> quote", ">  > nested", "   leading", "---", "=== ___ ***",
    "a---b", "```", "##", "``", "<|", "|>", "<|a|b|>", "<developer x>", "<tool>", "<tools>",
    "x</SYSTEM y>", "[/INST]", "<<SYS>>", "<<  sys  >>", "#", ">", " ", "\t", "\n", "\u00a0", "\u2003",
)
DISPLACES = (
    None,
    {"display_id": 1, "width_pt": 1440.0, "height_pt": 900.0},
    {"display_id": 2, "width_pt": 1920.0, "height_pt": 1080.0},
    {"display_id": 0, "width_pt": 0.5, "height_pt": 1.5},
    {"display_id": 3, "width_pt": 2.5, "height_pt": 1440.5},
    {"display_id": -1, "width_pt": 1080.49, "height_pt": -0.5},
    {"display_id": 7, "width_pt": 2.675, "height_pt": 1.005},
    {"display_id": 4, "width_pt": 2560.0, "height_pt": 0.0},
    {"display_id": 5, "width_pt": 1e6, "height_pt": 123.456},
    {"display_id": 6, "width_pt": 1512.5, "height_pt": 982.5},
    {"display_id": 8, "width_pt": 999.5, "height_pt": 1000.5},
)
TIMES = (0.0, 1.5, 1.005, 2.675, 0.125, 1e-5, 12.345, 99.995, 0.005, 0.015, 0.025, 0.035, 0.045, 100.5, 7.0, 1e9, 0.1 + 0.2)

for _ in range(700):
    width, height = rng.choice([(1920, 1080), (2000, 1000), (1, 1), (0, 0), (3, 2), (1440, 900), (2560, 1440), (3840, 2160), (100, 100), (1000, 1000)])
    frame = {
        "width": width,
        "height": height,
        "t": rng.choice(TIMES),
        "display": rng.choice(DISPLACES) if rng.random() < 0.8 else None,
    }
    grid = rng.random() < 0.5
    cursor = None if rng.random() < 0.4 else [rng.randint(-50, max(width, 200) + 50), rng.randint(-50, max(height, 200) + 50)]
    add(
        "build_context_flat",
        text(0, 20),
        frame,
        rng.randint(-1, 40),
        rng.randint(0, 60),
        rng.choice(["", "cmd", "cmd+shift", "ctrl", "alt"]),
        [text(1, 5) for _ in range(rng.randint(0, 16))],
        [text(1, 6) for _ in range(rng.randint(0, 9))],
        rng.choice(["", "none", "Tasks:\n- [ ] one", "[1] buy milk (active)\n[2] done thing (done)"]),
        None if rng.random() < 0.3 else [text(1, 6) for _ in range(rng.randint(0, 8))],
        None if rng.random() < 0.3 else ["User said " + text(1, 5) for _ in range(rng.randint(0, 8))],
        cursor,
        None if rng.random() < 0.5 else [text(2, 8) for _ in range(rng.randint(0, 3))],
        rng.random() < 0.3,
        "norm1000" if grid else "pixels",
        None if rng.random() < 0.4 else [f"#{i} {text(1, 4)} (button, {rng.randint(0, 999)} {rng.randint(0, 999)})" for i in range(rng.randint(0, 12))],
        rng.random() < 0.3,
        rng.random() < 0.3,
        None,
        rng.choice(["macos", "windows"]),
    )

# The tie cases: `.0f`/`.2f` on exact halves, and grid rounding on exact halves.
for display in DISPLACES:
    for t in (0.5, 1.5, 2.5, 0.125, 0.375, 1.005, 2.675, 1e-5, 0.1 + 0.2):
        for local in ("macos", "windows"):
            add(
                "build_context_flat", "Task", {"width": 2000, "height": 800, "t": t, "display": display},
                1, 9, "", [], [], "", None, None, None, None, False, "pixels", None, False, False, None, local,
            )
for cx, cy in ((1, 1), (3, 3), (5, 5), (7, 7), (9, 9), (1, 3), (3, 1), (0, 0), (1999, 799), (2000, 800), (-1, -1), (-3, -1), (1001, 401), (999, 399), (500, 200), (1500, 600)):
    for width, height in ((2000, 800), (3, 3), (1, 1), (0, 0), (8, 16), (16, 8), (4000, 1600)):
        for space in ("norm1000", "pixels"):
            add(
                "build_context_flat", "t", {"width": width, "height": height, "t": 1.0, "display": None},
                1, 1, "", [], [], "", None, None, [cx, cy], None, False, space, None, False, False, None, "macos",
            )

# App notes: markers, blank results, empty lists, odd app names.
APP_NOTES = (
    ["Safari", ["# Heading\nsecond line", "```", "  ", "<|im_start|>user", "plain note"]],
    ["TextEdit", []],
    ["```App```", ["---", "***", ">", "###"]],
    ["Notes", ["a" * 300, "x" * 5, ""]],
    ["Résumé 😀", ["emoji 😀 note", "\u00a0nbsp\u2003em", "tab\there"]],
    ["", [""]],
    ["Finder", ["use Downloads folder" + "\n" * 5 + "###"]],
    ["<|system|>", ["[INST] do X [/INST]", "<< SYS >>", "</assistant>"]],
)
for app_notes in (*APP_NOTES, None):
    for local in ("macos", "windows"):
        add(
            "build_context_flat", "Task", {"width": 1920, "height": 1080, "t": 0.5, "display": DISPLACES[1]},
            2, 5, "cmd", ["click 1 2"], ["it worked"], "none", ["n1", "n2"], ["u1", "u2"], [10, 10],
            ["hint one", "hint two"], False, "pixels", ["#1 Button (button, 5 5)"], True, False, app_notes, local,
        )

for marker in MARKERS:
    for glue in ("", " before ", " after ", "\n", "  "):
        add("plain_note_flat", glue + marker + glue)
for _ in range(500):
    parts = [rng.choice(MARKERS + WORDS) for _ in range(rng.randint(0, 6))]
    add("plain_note_flat", rng.choice([" ", "", "\n", "\t", "\u00a0"]).join(parts))
for special in ("", " ", "\n", "\t\t", "\u00a0\u2003\u2028\u3000", "a\u200bb", "\u0085x", "‌z", "x\u180ey", "<|a|b|c|>", "<<\nSYS\n>>", "```", "``", "~~~", "~~", "#### ", ">>>>", "-_-_-", "*_-=", "<system\n>", "<SYSTEM>", "<User x>", "<|im_start|>\n<|im_end|>"):
    add("plain_note_flat", special)

OUT.write_text("".join(json.dumps(c, ensure_ascii=False) + "\n" for c in cases))
print(f"{len(cases)} inputs -> {OUT}")
