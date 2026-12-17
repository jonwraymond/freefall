"""Write `rust/oracles/decide_local/inputs.jsonl`: texts for the local decider's
`risky`, `imperative`, `risk_level`, `normalize`, `strip_marks` and `readings`,
and question lists for `decide_flat`.

Every word of every list, expanded from its regex fragments, is read in the
forms the module's comments name: in a sentence, upper case, with a zero-width
joiner inside, in fullwidth, with an accent, with Cyrillic and Greek lookalikes,
in an accessibility id, and glued to a longer word that must not match; plus the
negatives the comments list (postcard, payload, deleterious, spending, Deleted
Items, Paid).

    .venv/bin/python rust/oracles/tools/decide_local_gen_inputs.py
"""

from __future__ import annotations

import json
import pathlib
import re
from itertools import product

from freefall.decide import local as L

OUT = pathlib.Path(__file__).resolve().parents[1] / "decide_local" / "inputs.jsonl"


def expand(fragment: str, budget: int = 40) -> list[str]:
    """The strings a regex fragment can match, for the `(?:a|b)?` forms the
    lists use (not a regex engine: just enough to get real words out)."""
    out = [""]
    i = 0
    while i < len(fragment):
        c = fragment[i]
        if fragment.startswith("(?:", i):
            depth, j = 0, i
            while j < len(fragment):
                if fragment.startswith("(?:", j):
                    depth += 1
                    j += 3
                elif fragment[j] == "|" and depth == 1:
                    j += 1
                    break
                elif fragment[j] == ")" and depth == 1:
                    j += 1
                    break
                elif fragment[j] == ")":
                    depth -= 1
                    j += 1
                else:
                    j += 1
            inner = fragment[i + 3 : j - 1]
            parts = [p for p in re.split(r"\|", inner) if p] or [""]
            tail = fragment[j:]
            results = []
            for p in parts:
                for e in expand(p, budget):
                    for t in expand(tail, budget):
                        results.append(e + t)
                        if len(results) >= budget:
                            return results
            return results
        if c == "\\" and i + 1 < len(fragment):
            n = fragment[i + 1]
            repl = {"s": " ", "b": " ", "-": "-"}
            if n in repl:
                out = [o + repl[n] for o in out]
                i += 2
                continue
            return []
        if c in "[":
            j = fragment.index("]", i)
            choices = fragment[i + 1 : j].replace("-", "")
            if fragment.startswith("[^", i):
                return []
            out = [o + ch for o in out for ch in choices]
            i = j + 1
            continue
        if c in "+*?{}^$.":
            i += 1
            continue
        out = [o + c for o in out]
        i += 1
    return [o for o in out if o and " " in o or o.isalpha()]


def words() -> list[str]:
    found: list[str] = []
    for rx in (L.RISKY, L.MILD, L.IMPERATIVE, L.RISKY_I18N, L.IMPERATIVE_I18N):
        for frag in rx.pattern.split("|"):
            frag = re.sub(r"^\b\(|\)\b$", "", frag)
            found += [w for w in expand(frag) if w]
    for rx in (L.RISKY_I18N_PLAIN, L.IMPERATIVE_I18N_PLAIN):
        found += [w for w in rx.pattern.split("|") if w and "(?!" not in w]
    return sorted(set(found))


CYRILLIC = str.maketrans({v: k for k, v in L._LOOKALIKES.items()})


def forms(w: str) -> list[str]:
    out = [w, f"please {w} the file", w.upper(), w.capitalize(), f"send_button {w}", f"{w}_button"]
    if all(ord(c) < 128 for c in w) and len(w) > 2:
        mid = len(w) // 2
        out += [w[:mid] + "\u200b" + w[mid:], "".join(chr(0xFF01 + ord(c) - 0x21) for c in w) if all(0x21 <= ord(c) < 0x7F for c in w) else w]
        look = w.translate(CYRILLIC)
        if look != w:
            out += [look, look.upper()]
    return out


def texts() -> list[str]:
    out: list[str] = []
    for w in words():
        out += forms(w)
    out += [
        "", " ", "hello there", "what is the weather", "postcard", "payload", "deleterious", "spending",
        "Deleted Items", "Paid", "sent folder", "trash", "empty trash", "empty the trash", "rm -rf /",
        "drop table users", "Place your order now", "place an order", "Cancel subscription", "cancel my plan",
        "Paßwort", "passwort", "SUBMİT the form", "submi\u0307t", "pagó", "pago", "eliminación", "contraseña",
        "ѕеnd money", "Ѕend", "аdmin", "sign-in", "sign in", "log_in", "login", "войти", "пароль",
        "send\u00adit", "sen\u200bd", "se\u2060nd", "Ｓｅｎｄ", "ｃｌｉｃｋ", "𝐒𝐞𝐧𝐝", "ﬁle the report",
        "send it please", "can you send it", "could you help me", "let's go", "freefall, scroll down",
        "OPEN THE FILE", "type hello", "click", "scroll down", "press enter", "hey freefall send it",
        "отправь письмо", "удали файл", "отменить", "отмена", "enviar el correo", "envoie le message",
        "senden sie das", "envie isso", "アカウントを削除", "删除文件", "보내기", "결제", "암호화",
        "비밀번호를 입력", "주문하기", "삭제하기", "파일을 열어", "Отправка", "удаление", "sent:",
        "x" * 300, "\n\tsend\r\n", "SEND", "sEnD", "Sent", "SENT ITEMS", "password1", "password:",
        "api key", "api  keys", "api-key", "secret key here", "private keys", "my passcode",
        "buy now", "buying", "checkout", "wire transfer", "transfer money", "unsubscribed",
        "log in now", "logins", "resend", "resending the code", "sign up", "signing", "signed",
        "not now", "never mind", "keep it", "keep", "close the window", "save the file", "download it",
        "install the app", "accept the terms", "allow access", "share the link", "invite them",
        "reply to the mail", "forward it", "quit the app", "find jev", "search for jev",
        "go to the browser", "show me", "move the window", "start the app", "stop", "play the song",
        "write a note", "open safari", "open", "search", "click here", "type", "scroll",
    ]
    return out


def decide_inputs(tx: list[str]) -> list[dict]:
    rows: list[dict] = []
    q = lambda name, kind, **kw: {"name": name, "kind": kind, "instructions": "q", "options": None, "levels": None, **kw}
    sample = ["please send the report", "open safari and click send_button", "postcard", "", "reply to the mail"]
    for t in sample:
        rows.append({"fn": "decide_flat", "args": [[q("addressed_to_agent", "predicate"), q("needs_replan", "predicate"), q("is_risky", "predicate")], t]})
        rows.append({"fn": "decide_flat", "args": [[q("next", "choice", options=["open safari", "click send", "send the mail"])], t]})
        rows.append({"fn": "decide_flat", "args": [[q("risk", "score", levels=5), q("risk2", "score", levels=2), q("risk0", "score", levels=0), q("riskn", "score", levels=None), q("riskneg", "score", levels=-3)], t]})
        rows.append({"fn": "decide_flat", "args": [[q("other", "unknown_kind", levels=10)], t]})
    rows.append({"fn": "decide_flat", "args": [[], "send it"]})
    rows.append({"fn": "decide_flat", "args": [[q("c", "choice", options=[])], "click"]})
    rows.append({"fn": "decide_flat", "args": [[q("c", "choice", options=None)], "click"]})
    rows.append({"fn": "decide_flat", "args": [[q("c", "choice", options=["send", "send", "Send"])], "send"]})
    rows.append({"fn": "decide_flat", "args": [[q("c", "choice", options=["a b", "c", "a b c"])], "a b c"]})
    rows.append({"fn": "decide_flat", "args": [[q("c", "choice", options=["", "x"])], ""]})
    rows.append({"fn": "decide_flat", "args": [[q("c", "choice", options=["Öffne", "OPEN"])], "öffne"]})
    rows.append({"fn": "decide_flat", "args": [[q("c", "choice", options=["х", "y", "z"])], "х"]})
    rows.append({"fn": "decide_flat", "args": [[q("a", "predicate"), q("b", "choice", options=["p", "q"]), q("c", "score", levels=7)], "please send it"]})
    # errors: the contract on bad input
    rows.append({"fn": "decide_flat", "args": [[{"kind": "predicate"}], "x"]})
    rows.append({"fn": "decide_flat", "args": [["send"], "x"]})
    rows.append({"fn": "decide_flat", "args": [[q("a", "score", levels="5")], "send it"]})
    rows.append({"fn": "decide_flat", "args": [[q("a", "choice", options=["p"])], None]})
    rows.append({"fn": "decide_flat", "args": [[q("a", "score")], None]})
    rows.append({"fn": "decide_flat", "args": [None, "x"]})
    rows.append({"fn": "decide_flat", "args": [[q("a", "choice", options="ab")], "a"]})
    rows.append({"fn": "decide_flat", "args": [[q("a", "choice", options=[1, 2])], "a"]})
    rows.append({"fn": "decide_flat", "args": [[q("a", "choice", options=["a"])], 5]})
    rows.append({"fn": "decider_name", "args": []})
    for t in tx[:400]:
        rows.append({"fn": "risk_level", "args": [t]})
    for levels in [0, 1, 2, 3, 5, 7, 10, 11, -3, 100]:
        for t in ["send it", "save the file", "hello", ""]:
            rows.append({"fn": "risk_level", "args": [t, levels]})
    rows.append({"fn": "risk_level", "args": ["send it", "5"]})
    rows.append({"fn": "risk_level", "args": [None, 5]})
    rows.append({"fn": "risky", "args": [None]})
    rows.append({"fn": "imperative", "args": [5]})
    rows.append({"fn": "normalize", "args": [5]})
    rows.append({"fn": "strip_marks", "args": [None]})
    rows.append({"fn": "readings", "args": [7]})
    return rows


def main() -> None:
    tx = texts()
    rows: list[dict] = []
    for t in tx:
        rows.append({"fn": "risky", "args": [t]})
        rows.append({"fn": "imperative", "args": [t]})
        rows.append({"fn": "normalize", "args": [t]})
        rows.append({"fn": "strip_marks", "args": [t]})
        rows.append({"fn": "readings", "args": [t]})
    rows += decide_inputs(tx)
    OUT.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows))
    counts: dict[str, int] = {}
    for r in rows:
        counts[r["fn"]] = counts.get(r["fn"], 0) + 1
    print(f"wrote {OUT}: {len(rows)} inputs {counts} from {len(words())} words")


if __name__ == "__main__":
    main()
