"""Generated inputs for `rust/oracles/fastpath/` → `rust/oracles/fastpath/inputs.jsonl`.

Field names the fast path may read (plain, sensitive stems in several
languages, digits, one letter, scripts the lists do not cover, Latin mixed
with Cyrillic), and the element dicts the gate builds around them. Test data only.

    python rust/oracles/tools/fastpath_gen_inputs.py
"""

from __future__ import annotations

import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "fastpath" / "inputs.jsonl"
cases: list[dict] = []


def add(fn: str, *args) -> None:
    cases.append({"fn": fn, "args": list(args)})


NAMES = (
    "Search", "To", "Subject", "Message body", "First name", "Last name", "Email", "Street address", "Quantity", "Note", "Title", "Comment",
    "Website", "Filter", "A", "x", "1", "Digit 1", "One-time code", "Password", "password", "PASSWORD FIELD", "Passwort", "Пароль", "карта",
    "Card", "Сard", "Καρτά", "User name", "username", "user id", "User ID", "user-id", "ids", "PIN", "pin code", "OTP", "otp", "DOB",
    "pass", "pwd", "login", "log in", "api key", "API Key", "secret", "token", "cvv", "ssn", "account", "Delete", "Send", "send_button",
    "Confirm payment", "Buy now", "a1", "X9", "", "  ", "_", "ab", "a b", "ᵃᵇ", "Ⅻ", "e-mail", "e‑mail", "Re‑enter", "Full name",
    "ユーザー名", "名前", "이름", "اسم المستخدم", "उपयोगकर्ता नाम", "שם", "Όνομα", "ชื่อ", "Тема", "Код", "Поща", "номер", "телефон",
    "passé", "café", "İD", "ıd", "ｕｓｅｒ", "key 2", "id_2", "Identifier", "video", "kid", "provide", "paid", "doorknob",
)
for text in NAMES:
    add("fast_name_ok_flat", text)
    add("sensitive_field_flat", text)


def el(**fields) -> dict:
    return fields


ROLES = ("AXTextField", "AXSearchField", "AXButton", "AXTextArea", "AXSecureTextField", "textfield", "", None, 5, ["AXTextField"])
SUBROLES = (None, "", "AXSecureTextField", "secure", "Secure", "AXSearchField")
for role in ROLES:
    for subrole in SUBROLES:
        for name in ("Search", "Password", "To", "", None, "  ", "Digit 1", "Сard"):
            e = el(role=role)
            if subrole is not None:
                e["subrole"] = subrole
            if name is not None:
                e["title"] = name
            add("fast_field_flat", e)
            add("element_name_flat", e)
            add("element_names_flat", e)
            add("element_dialog_flat", e)
for e in (
    el(role="AXTextField", label="Label only", placeholder="Type here"), el(role="AXTextField", help="Tooltip", id="search-field"),
    el(role="AXTextField", title="Search", id="delete-button"), el(role="AXTextField", title="", label="Send"),
    el(role="AXSearchField", ancestor="Toolbar"), el(role="AXTextField", dialog='Delete "Report 12"? This cannot be undone.'),
    el(role="AXTextField", dialog="   "), el(role="AXTextField", dialog=None), el(role="AXTextField", dialog=5), el(role="AXTextField", dialog=["x"]),
    el(role="AXTextField", title=5, label="Falls through"), el(role="AXTextField", title=True), el(role="AXTextField", title=["Search"]),
    el(role="AXTextField", title="Search", subrole=True), el(role="AXTextField", title="Search", subrole=[]), el(role="AXTextField", subrole={}),
    el(role=True, title="Search"), el(role=0, title="Search"), el(role="AXTextField "), el(role="axtextfield"), el(), el(title="Search"),
    el(role="AXTextField", title="Search", label="Password"), el(role="AXTextField", title="To", label="Cc", placeholder="Bcc", help="Body", id="compose"),
    el(role="AXTextField", title="Search", ancestor="Delete"), el(role="AXTextField", ancestor="  "), el(role="AXTextField", ancestor=None),
    el(role="AXTextField", title="\u00a0Search\u00a0"), el(role="AXTextField", title="Search\n"), el(role="AXTextField", title="Пароль"),
    el(role="AXTextField", title="ｕｓｅｒ"), el(role="AXTextField", title="Search", subrole="SecureTextField"),
):
    for fn in ("fast_field_flat", "element_name_flat", "element_names_flat", "element_dialog_flat"):
        add(fn, e)

OUT.write_text("".join(json.dumps(c, ensure_ascii=True) + "\n" for c in cases))
print(f"{len(cases)} inputs -> {OUT}")
