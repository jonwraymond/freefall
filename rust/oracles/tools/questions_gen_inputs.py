"""Generated inputs for `rust/oracles/questions/` → `rust/oracles/questions/inputs.jsonl`.

The option lists `target` takes (empty, one, many, repeated, non-ASCII) and the
score levels `risk` takes, as the brain passes them and as it never should. Test
data only.

    python rust/oracles/tools/questions_gen_inputs.py
"""

from __future__ import annotations

import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "questions" / "inputs.jsonl"
cases = [{"fn": "addressed_to_agent_flat", "args": []}, {"fn": "step_done_flat", "args": []}, {"fn": "needs_replan_flat", "args": []}]
OPTIONS = (
    [], ["#1 Button (button, 5 5)"], ["a", "b"], ["Send", "Cancel", "Close"], ["x"] * 12,
    ["same", "same"], ["日本語", "Résumé 😀", "quote \" and 'apostrophe'"], ["", " "], ["multi\nline", "tab\there"],
    ["#12 (button, \"Send\")", "#13 (textfield, \"To\")"], ["a" * 500, "b" * 500], ["{name}", "%s", "%d"],
)
for options in OPTIONS:
    cases.append({"fn": "target_flat", "args": [options]})
for levels in (2, 3, 5, 10, 0, 1, -1, 11, 100, 2**40, 7):
    cases.append({"fn": "risk_flat", "args": [levels]})

OUT.write_text("".join(json.dumps(c, ensure_ascii=False) + "\n" for c in cases))
print(f"{len(cases)} inputs -> {OUT}")
