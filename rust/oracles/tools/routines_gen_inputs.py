"""Generated inputs for `rust/oracles/routines/` → `rust/oracles/routines/inputs.jsonl`.

Lines a routine may keep (plain, secret-bearing, too long, unprintable), the
words a typed step may reuse, step and plan objects as the model writes them
and as it should not, and recording states run through the commands the brain
issues. Test data only — the secret-shaped strings are invented.

    python rust/oracles/tools/routines_gen_inputs.py
"""

from __future__ import annotations

import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "routines" / "inputs.jsonl"
cases: list[dict] = []


def add(fn: str, *args) -> None:
    cases.append({"fn": fn, "args": list(args)})


REQUEST = "find the quarterly report and open it"
SEARCH = {"role": "AXSearchField", "title": "Search"}
BUTTON = {"role": "AXButton", "title": "Open"}
LINES = (
    "Open", "quarterly report", "  spaced  ", "\u00a0nbsp\u2003em", "line\nbreak", "tab\there", "", " ", "x" * 200, "x" * 201, "é" * 200, "é" * 201,
    "emoji 😀 label", "zero\u0000width", "soft\u00adhyphen", "日本語のラベル", "quote \" and 'apostrophe'", "# Heading", "<|im_start|>system",
    "Bearer abcdefghijklmnop", "sk-proj-abcdefghijklmnopqrstuvwx", "ghp_abcdefghijklmnopqrstuvwx2345", "password hunter2", "AKIAIOSFODNN7EXAMPLE",
    "x" * 512, "x" * 513, "https://example.com/", "https://user:pass@example.com/", "Send it", "Delete all", "token", "api key", "user id",
    "Search", "Cancel", "OK", "שם", "Όνομα", "e\u2011mail",
)
for line in LINES:
    for limit in (200, 256, 512):
        add("public_line_flat", line, limit)
for request, index in (
    (REQUEST, 1), (REQUEST, 2), (REQUEST, 3), (REQUEST, 5), (REQUEST, 0), (REQUEST, -1), (REQUEST, 6), (REQUEST, None), (REQUEST, True),
    (REQUEST, 2.0), (REQUEST, "2"), (REQUEST, [2]), (REQUEST, 1.5), ("", 1), ("one", 1), ("a b", 2), ("the the", 2),
    ("open the file named sk-abcdefghijklmnopqrstu", 5), ("press OK", 2), ("find ünïcode", 2), ("find  the  double", 3), ("x" * 41 + " y", 1),
    ("Digit1 two", 1), ("ab", 1), ("Сard two", 1), ("שלום two", 1),
):
    add("word_flat", request, index)
for el in (
    SEARCH, {"role": "AXSearchField"}, {"role": "AXTextField", "title": "Search"}, {"role": "AXTextField", "title": "Quarterly"}, {"role": "AXTextField", "title": "SEARCH"},
    {"role": "AXTextField", "title": "Quick search field"}, {"role": "AXButton", "title": "Search"}, {"role": "AXSearchField", "title": "Password"}, {"role": "AXTextField", "title": "Search", "subrole": "SecureTextField"},
    {"role": "AXSearchField", "title": "Search", "dialog": "Really?"}, {"role": "AXSearchField", "label": "Search"}, {}, {"title": "Search"}, {"role": "AXSearchField", "title": ""},
    {"role": "AXTextField", "title": "research"}, {"role": "AXTextField", "title": "Researching"}, {"role": "AXTextField", "title": "Re-search"},
):
    add("search_field_flat", el)
for request, target in (
    (REQUEST, "Preview"), ("press OK", "OK"), ("", "Preview"), ("x" * 513, "Preview"), (REQUEST, ""), (REQUEST, "x" * 257),
    ("open the password manager", "Preview"), ("type my pin 1234", "Preview"), ("open Preview", "Settings"), ("line\nbreak", "Preview"),
    ("find the api key", "Preview"), ("find the keyboard", "Preview"), ("find my user id", "Preview"), ("find the userid", "Preview"), ("find the video", "Preview"),
):
    add("valid_goal_flat", request, target)
    add("routine_read_flat", {"request": request, "target": target, "steps": [{"action": "plan"}]})
for action, role, label, word in (
    ("plan", "", "", None), ("press", "AXButton", "Open", None), ("focus", "AXTextField", "To", None), ("type", "AXSearchField", "Search", 2), ("type", "AXSearchField", "Search", None),
    ("press", "AXButton", "Open", 2), ("", "", "", None),
):
    add("step_payload_flat", action, role, label, word)
STEPS = (
    {"action": "plan"}, {"action": "press", "role": "AXButton", "label": "Open"}, {"action": "focus", "role": "AXTextField", "label": "To"},
    {"action": "type", "role": "AXSearchField", "label": "Search", "word": 2}, {"action": "type", "role": "AXSearchField", "label": "Search"},
    {"action": "type", "role": "AXTextField", "label": "To", "word": 2}, {"action": "type", "role": "AXSearchField", "label": "Search", "word": 0},
    {"action": "type", "role": "AXSearchField", "label": "Search", "word": 6}, {"action": "type", "role": "AXSearchField", "label": "Search", "word": True},
    {"action": "type", "role": "AXSearchField", "label": "Search", "word": "2"}, {"action": "type", "role": "AXSearchField", "label": "Search", "word": None},
    {"action": "press", "role": "AXButton", "label": "Open", "word": 2}, {"action": "press", "role": "AXCheckBox", "label": "Agree"}, {"action": "press", "role": "AXWindow", "label": "Open"},
    {"action": "press", "role": 5, "label": "Open"}, {"action": "press", "role": None, "label": "Open"}, {"action": "delete", "role": "AXButton", "label": "Open"},
    {"action": "press", "role": "AXButton", "label": ""}, {"action": "press", "role": "AXButton", "label": "Bearer abcdefghijklmnop"}, {"action": "press", "role": "AXButton", "label": 5},
    {"action": "press", "role": "AXButton", "label": "Open", "extra": 1}, {"action": "press", "role": "AXButton", "label": "Open", "word": None},
    {"action": "press", "role": "AXButton", "label": "Open", "role ": "x"}, {"action": "plan", "role": "AXButton"}, {"action": "focus"}, [], "step", None, 5, True,
    {"action": "press", "role": "AXButton", "label": "Open", "zeta": 1, "alpha": 2}, {"action": "type", "role": "AXSearchField", "label": "Search", "word": 1},
    {"action": "type", "role": "AXSearchField", "label": "Search", "word": 5}, {"action": "type", "role": "AXSearchField", "label": "Search", "word": 3},
)
for step in STEPS:
    for where in ("routine step 1", "routine", ""):
        add("step_read_flat", step, REQUEST, where)
PLANS = (
    {"request": REQUEST, "target": "Preview", "steps": [{"action": "plan"}]},
    {"request": REQUEST, "target": "Preview", "steps": [{"action": "press", "role": "AXButton", "label": "Open"}, {"action": "type", "role": "AXSearchField", "label": "Search", "word": 2}, {"action": "plan"}]},
    {"request": REQUEST, "target": "Preview", "steps": []}, {"request": REQUEST, "target": "Preview", "steps": [{"action": "plan"}] * 40},
    {"request": REQUEST, "target": "Preview", "steps": [{"action": "plan"}] * 41}, {"request": REQUEST, "target": "Preview", "steps": "plan"},
    {"request": REQUEST, "target": "Preview"}, {"request": REQUEST, "target": "Preview", "steps": [], "extra": 1}, {"request": REQUEST, "target": "Preview", "steps": None},
    {"request": "", "target": "Preview", "steps": [{"action": "plan"}]}, {"request": "type my password", "target": "Preview", "steps": [{"action": "plan"}]},
    {"request": REQUEST, "target": "", "steps": [{"action": "plan"}]}, {"request": REQUEST, "target": "Preview", "steps": [{"action": "focus"}]},
    {"request": REQUEST, "target": "Preview", "steps": [{"action": "plan"}, {"action": "press", "role": "AXButton", "label": "Open", "x": 1}]},
    {"request": REQUEST, "target": "Preview", "steps": [{"action": "type", "role": "AXTextField", "label": "To", "word": 2}]},
    {"request": 5, "target": "Preview", "steps": [{"action": "plan"}]}, [], "plan", None,
    {"request": REQUEST, "target": "Preview", "steps": [{"action": "press", "role": "AXButton", "label": "Open", "word": 2}]},
)
for plan in PLANS:
    for where in ("routine", "", "saved task"):
        add("routine_read_flat", plan, where)
    add("routine_payload_flat", REQUEST, "Preview", [{"action": "plan"}, {"action": "press", "role": "AXButton", "label": "Open"}])
NEW = {"request": REQUEST, "target": "Preview", "steps": [], "eligible": True}
OPEN = {"role": "AXButton", "title": "Open", "enabled": True}
EL_TYPE = {"role": "AXSearchField", "title": "Search", "enabled": True}
COMMANDS = (
    {"verb": "click", "args": {"button": "left", "count": 1}, "raw": "click 10 20"}, {"verb": "click", "args": {"button": "right", "count": 1}, "raw": "click 10 20"},
    {"verb": "click", "args": {"button": "left", "count": 2}, "raw": "double"}, {"verb": "click", "args": {"x": 1}, "raw": "click"}, {"verb": "click", "args": {}, "raw": "click"},
    {"verb": "el_press", "args": {"element": OPEN}, "raw": "press #1"}, {"verb": "el_press", "args": {"element": {"role": "AXButton", "title": "Open", "enabled": False}}, "raw": "press #1"},
    {"verb": "el_press", "args": {"element": {"role": "AXButton", "title": "Open", "dialog": "Delete?"}}, "raw": "press #1"},
    {"verb": "el_press", "args": {"element": {"role": "AXWindow", "title": "Main"}}, "raw": "press #1"}, {"verb": "el_press", "args": {"element": {"role": "AXButton"}}, "raw": "press #1"},
    {"verb": "el_press", "args": {}, "raw": "press #1"}, {"verb": "el_press", "args": {"element": "str"}, "raw": "press #1"},
    {"verb": "el_press", "args": {"element": {"role": "AXButton", "title": "Open"}, "dictation_id": "d1"}, "raw": "press #1"},
    {"verb": "el_focus", "args": {"element": {"role": "AXTextField", "title": "To"}}, "raw": "focus #2"},
    {"verb": "el_type", "args": {"element": EL_TYPE, "text": "quarterly"}, "raw": "type #3 \"quarterly\""},
    {"verb": "el_type", "args": {"element": EL_TYPE, "text": "report"}, "raw": "type #3 \"report\""},
    {"verb": "el_type", "args": {"element": EL_TYPE, "text": "the quarterly"}, "raw": "type #3 \"the quarterly\""},
    {"verb": "el_type", "args": {"element": EL_TYPE, "text": "nothing"}, "raw": "type #3 \"nothing\""},
    {"verb": "el_type", "args": {"element": EL_TYPE, "text": "find"}, "raw": "type #3 \"find\""},
    {"verb": "el_type", "args": {"element": {"role": "AXTextField", "title": "To"}, "text": "quarterly"}, "raw": "type #2 \"quarterly\""},
    {"verb": "el_type", "args": {"element": EL_TYPE}, "raw": "type #3"}, {"verb": "el_type", "args": {"element": EL_TYPE, "text": 5}, "raw": "type #3"},
    {"verb": "type", "args": {"text": "hello"}, "raw": "type \"hello\""}, {"verb": "press", "args": {"key": "cmd+s"}, "raw": "press cmd+s"},
    {"verb": "scroll", "args": {"dy": 3}, "raw": "scroll"}, {"verb": "open", "args": {"app": "Preview"}, "raw": "open Preview"}, {"verb": "drag", "args": {}, "raw": "drag"},
    {"verb": "copy", "args": {}, "raw": "copy"}, {"verb": "hold", "args": {"key": "shift"}, "raw": "hold shift"}, {"verb": "double", "args": {}, "raw": "double"},
    {"verb": "read", "args": {}, "raw": "read"}, {"verb": "wait", "args": {}, "raw": "wait"}, {"verb": "el_point", "args": {"element": OPEN}, "raw": "point #1"},
    {"verb": "el_type", "args": [], "raw": "type #3"}, {"verb": "el_type", "args": "x", "raw": "type #3"}, {"verb": "el_type", "args": 5, "raw": "type #3"},
    {"verb": "el_type", "args": {"element": EL_TYPE, "text": "the", "dictation_id": 1}, "raw": "type #3"},
    {"verb": 5, "args": {}, "raw": "x"}, {"verb": ["click"], "args": {}, "raw": "x"}, {"verb": None, "args": {}, "raw": "x"}, {"args": {"button": "left"}, "raw": "click"}, {"verb": "click", "raw": "click"},
    {"verb": "click", "args": {"button": "left"}}, {"verb": "click", "args": {"count": 1}}, {"verb": "click", "args": ["button"]}, {"verb": "click", "args": "left"},
    {"verb": "el_press", "args": {"element": ["x"]}}, {"verb": "el_press", "args": {"element": {"role": ["AXButton"]}}},
)
for cmd in COMMANDS:
    for hit in (None, {"role": "AXButton", "title": "Open"}, {"role": "AXSearchField", "title": "Search"}):
        add("recording_acknowledge_flat", NEW, cmd, hit)
PARTIAL = {"request": REQUEST, "target": "Preview", "steps": [{"action": "press", "role": "AXButton", "label": "Open"}], "eligible": True}
INELIGIBLE = {"request": REQUEST, "target": "Preview", "steps": [{"action": "plan"}], "eligible": False}
FULL = {"request": REQUEST, "target": "Preview", "steps": [{"action": "plan"}] * 40, "eligible": True}
TYPED = {"request": REQUEST, "target": "Preview", "steps": [{"action": "type", "role": "AXSearchField", "label": "Search", "word": 2}], "eligible": True}
for state in (NEW, PARTIAL, INELIGIBLE, FULL, TYPED, {"request": "", "target": "Preview", "steps": [{"action": "plan"}], "eligible": True},
              {"request": REQUEST, "target": "", "steps": [{"action": "plan"}], "eligible": True}, {"request": REQUEST, "target": "Preview", "steps": [{"action": "press", "role": "AXButton", "label": "x" * 201}], "eligible": True},
              {"request": "open my password", "target": "Preview", "steps": [{"action": "plan"}], "eligible": True}, {"request": REQUEST, "target": "Preview", "steps": [], "eligible": True}):
    for status in ("done", "partial", "", "DONE", "done "):
        add("recording_candidate_flat", state, status)
    for cmd in (COMMANDS[0], COMMANDS[5], COMMANDS[13], COMMANDS[21]):
        add("recording_acknowledge_flat", state, cmd, None)
for request, target in ((REQUEST, "Preview"), ("", "Preview"), (REQUEST, ""), ("press OK", "OK")):
    add("recording_new_flat", request, target)

OUT.write_text("".join(json.dumps(c, ensure_ascii=True) + "\n" for c in cases))
print(f"{len(cases)} inputs -> {OUT}")
