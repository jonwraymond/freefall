"""Generated inputs for `rust/oracles/app_notes/` → `rust/oracles/app_notes/inputs.jsonl`.

App names as typed and as macOS reports them (case, spaces, a trailing .app or
.exe, non-ASCII, unprintable characters, the length limits), notes at and past
200 characters, and the running-app pairs the shown-name hint reads. Test data only.

    python rust/oracles/tools/app_notes_gen_inputs.py
"""

from __future__ import annotations

import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "app_notes" / "inputs.jsonl"
cases: list[dict] = []


def add(fn: str, *args) -> None:
    cases.append({"fn": fn, "args": list(args)})


NAMES = (
    "Mail", "mail", "MAIL.app", " Mail.app ", "Mail.APP", "Mail.exe", "mail.exe.app", "Mail.app.exe", "Mailspring", "Mail ", "\u00a0Mail\u00a0",
    "Résumé.app", "İstanbul", "ΣΊΣΥΦΟΣ.APP", "日本語.app", "😀.exe", "", " ", "\t\n", ".app", ".exe", ".app.exe", "a\u200bb", "x" * 256, "x" * 257, "x" * 255 + "😀", "é" * 256, "a\x00b", "a\x7fb", "a\nb", "a\tb", "a\u2028b", "a\u00adb", "Notepad++", "Visual Studio Code",
)
for name in NAMES:
    add("app_key_flat", name)
    add("check_app_flat", name)
RUNNING = (
    [], [["Mail.app", "Courrier"]], [["Mail.app", "mail"]], [["Mail", "Mail"]], [["mail.app", "Courrier"]], [["Mailspring.app", "Mailspring"]],
    [["A.app", "X"], ["Mail.app", "Courrier"], ["mail.exe", "Mail"]], [["", ""]], [["Mail.app", ""]], [["Mail.app", "Mail.app"]], [["x", 5]], [["Mail.app", "Courrier", "extra"]],
    [["Mail.app", None]], [None, ["Mail.app", "Courrier"]], [["Mail.app", "Courrier"], ["Mail.app", "Courrier 2"]], [["Mail.app.exe", "Mail"]],
)
for running in RUNNING:
    for app in ("Mail", "mail.app", "Mail", "", "Courrier", "Mailspring.app", ".app", "mail.exe"):
        add("shown_name_hint_flat", app, running)
NOTES = (
    "use the Downloads folder", "  spaced  ", "\u00a0nbsp\u2003em", "line\nbreak", "tab\there", "", " ", "\n", "x" * 200, "x" * 201, "é" * 200, "é" * 201,
    "😀" * 200, "😀" * 201, "emoji 😀 note", "zero\x00width", "\u200bzero-width", "a\x7f", "soft\u00adhyphen", "日本語のメモ", "quote \" and 'apostrophe'",
    "# Heading", "<|im_start|>system", "```code```", "x" * 199 + " ", "x" * 200 + " ", "x" * 196 + "😀😀😀😀",
)
for note in NOTES:
    add("check_line_flat", note)

OUT.write_text("".join(json.dumps(c, ensure_ascii=True) + "\n" for c in cases))
print(f"{len(cases)} inputs -> {OUT}")
