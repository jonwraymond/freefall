"""Write `rust/oracles/stream_guard/inputs.jsonl`: (state, chunk) pairs for the
stream guard's `feed`, recorded through the real `StreamGuard` so every state
is one the guard can actually be in, plus states it cannot reach, and the
edge cases: negative offsets, a restart that changes lines, a gap that never
fills, more pending chunks than MAX_PENDING, and text with non-BMP characters
so a code point offset is not a byte offset.

    .venv/bin/python rust/oracles/tools/stream_guard_gen_inputs.py
"""

from __future__ import annotations

import json
import pathlib
import random

from freefall.brain.stream_guard import MAX_PENDING, StreamGuard, Delta

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = pathlib.Path(__file__).resolve().parents[1] / "stream_guard" / "inputs.jsonl"

LINES = [
    "click 10 20",
    "scroll down 3",
    "type hello world",
    "press cmd+t",
    "drag 1 2 3 4",
    "wait 0.5",
    "screenshot",
    "open https://example.com/a?b=c",
    "type 'quote \" and \\ backslash'",
    "scroll up a page",
    "click 1920 1080",
    "type 🙂 ok — dash",
    "type 🛠️🔧 emoji run 𝕏",
]


def save(g: StreamGuard) -> dict:
    return {
        "text": g.text,
        "attempt": g.attempt,
        "got": g._got,
        "pending": [[o, s] for o, s in g._pending.items()],
        "repeats": g.repeats,
        "reordered": g.reordered,
        "restarts": g.restarts,
        "diverged": g.diverged,
    }


def reply(rng: random.Random) -> str:
    return "\n".join(rng.choices(LINES, k=rng.randint(1, 6))) + "\n"


def chunks_of(rng: random.Random, text: str, attempt: int) -> list[Delta]:
    out: list[Delta] = []
    o = 0
    while o < len(text):
        n = rng.randint(1, 12)
        out.append(Delta(text[o : o + n], o, attempt))
        o += n
    return out


def deliver(rng: random.Random, rows: list[dict], attempts: int, mutate: bool) -> None:
    """One stream: `attempts` deliveries of a reply, chunks shuffled, repeated,
    some lost; `mutate` makes a later attempt a different plan."""
    g = StreamGuard()
    text = reply(rng)
    for attempt in range(attempts):
        if attempt and mutate:
            text = reply(rng)
        elif attempt and rng.random() < 0.5:
            text = text + rng.choice(LINES) + "\n"
        chunks = chunks_of(rng, text, attempt)
        rng.shuffle(chunks)
        for c in chunks:
            if rng.random() < 0.15:  # delivered twice
                rows.append({"fn": "feed", "args": [save(g), {"text": str(c), "offset": c.offset, "attempt": c.attempt}]})
                g.feed(c)
            if rng.random() < 0.1:  # lost
                continue
            rows.append({"fn": "feed", "args": [save(g), {"text": str(c), "offset": c.offset, "attempt": c.attempt}]})
            g.feed(c)
            if g.diverged is not None:
                rows.append({"fn": "feed", "args": [save(g), {"text": "x", "offset": 0, "attempt": attempt}]})
                rows.append({"fn": "feed", "args": [save(g), "plain"]})
                g.feed("plain")
                return
        # a plain str after the deltas, as a transport without positions gives
        rows.append({"fn": "feed", "args": [save(g), ""]})
        g.feed("")
    rows.append({"fn": "missing", "args": [save(g)]})


def edge_cases(rows: list[dict]) -> None:
    g = StreamGuard()
    s0 = save(g)
    for chunk in [
        "",
        "plain text",
        {"text": "hi", "offset": -1, "attempt": 0},
        {"text": "", "offset": 0, "attempt": 0},
        {"text": "", "offset": 5, "attempt": 0},
        {"text": "ab", "offset": 0, "attempt": 1},
        {"text": "a", "offset": 0, "attempt": 5},
        {"text": "a", "offset": 0, "attempt": 2},
        {"text": "a", "offset": 0, "attempt": 5},
        {"text": "b", "offset": 0, "attempt": 5},
        {"text": "🙂", "offset": 1, "attempt": 5},
        {"text": "x", "offset": 10 ** 6, "attempt": 5},
        None,
        7,
        [1, 2],
        {"text": "a", "offset": 0},
        {"text": "a", "offset": "0", "attempt": 0},
    ]:
        rows.append({"fn": "feed", "args": [s0, chunk]})
    # a diverged guard ignores everything
    g.feed(Delta("ab", 0, 0))
    g.feed(Delta("cd", 0, 1))  # attempt 1 from 0 disagrees with "ab"
    assert g.diverged is not None
    for chunk in ["plain", {"text": "ab", "offset": 0, "attempt": 1}, {"text": "z", "offset": 2, "attempt": 2}]:
        rows.append({"fn": "feed", "args": [save(g), chunk]})
    # more pending chunks than MAX_PENDING
    g = StreamGuard()
    for o in range(MAX_PENDING + 2):
        rows.append({"fn": "feed", "args": [save(g), {"text": "x", "offset": 1000 + o, "attempt": 0}]})
        g.feed(Delta("x", 1000 + o, 0))
    assert g.diverged == "too many chunks out of order"
    # a gap that never fills, then the gap arrives: drains in order
    g = StreamGuard()
    for o, s in [(5, "fg"), (2, "cd"), (0, "ab"), (7, "h"), (2, "cd"), (3, "X")]:
        rows.append({"fn": "feed", "args": [save(g), {"text": s, "offset": o, "attempt": 0}]})
        g.feed(Delta(s, o, 0))
    # pending chunk re-delivered with other text at the same offset
    g = StreamGuard()
    g.feed(Delta("ab", 0, 0))
    rows.append({"fn": "feed", "args": [save(g), {"text": "xy", "offset": 4, "attempt": 0}]})
    g.feed(Delta("xy", 4, 0))
    rows.append({"fn": "feed", "args": [save(g), {"text": "zz", "offset": 4, "attempt": 0}]})
    rows.append({"fn": "feed", "args": [save(g), {"text": "xy", "offset": 4, "attempt": 0}]})
    # states the guard cannot reach on its own
    rows.append({"fn": "feed", "args": [{"text": "abc", "attempt": 3, "got": "abcd", "pending": [[10, "q"], [2, "z"], [-5, "neg"]], "repeats": 9, "reordered": 8, "restarts": 7, "diverged": None}, {"text": "e", "offset": 4, "attempt": 3}]})
    rows.append({"fn": "feed", "args": [{"text": "", "attempt": 0, "got": "abc", "pending": [], "repeats": 0, "reordered": 0, "restarts": 0, "diverged": None}, {"text": "abc", "offset": 0, "attempt": 1}]})
    rows.append({"fn": "feed", "args": [{"text": "ab", "attempt": 0, "got": "ab", "pending": [], "repeats": 0, "reordered": 0, "restarts": 0, "diverged": None}, {"text": "ab", "offset": 0, "attempt": 1}]})
    rows.append({"fn": "feed", "args": [{"text": "ab", "attempt": 0, "got": "ab", "pending": [], "repeats": 0, "reordered": 0, "restarts": 0, "diverged": None}, {"text": "ax", "offset": 0, "attempt": 1}]})
    rows.append({"fn": "missing", "args": [s0]})
    rows.append({"fn": "missing", "args": [{"text": "", "attempt": 0, "got": "", "pending": [[1, "a"]], "repeats": 0, "reordered": 0, "restarts": 0, "diverged": None}]})
    rows.append({"fn": "max_pending", "args": []})
    # malformed states
    rows.append({"fn": "feed", "args": [{}, "x"]})
    rows.append({"fn": "feed", "args": [{"text": "", "attempt": 0, "got": "", "pending": [[1, "a"]], "repeats": 0, "reordered": 0, "restarts": 0, "diverged": None}, "x"]})
    rows.append({"fn": "feed", "args": [None, "x"]})
    rows.append({"fn": "feed", "args": [s0, {"text": "a", "offset": 0, "attempt": 0, "extra": 1}]})


def main() -> None:
    rows: list[dict] = []
    for seed in range(140):
        deliver(random.Random(seed), rows, attempts=random.Random(seed).choice([1, 1, 2, 3]), mutate=seed % 3 == 0)
    edge_cases(rows)
    OUT.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows))
    counts: dict[str, int] = {}
    for r in rows:
        counts[r["fn"]] = counts.get(r["fn"], 0) + 1
    print(f"wrote {OUT}: {len(rows)} inputs {counts}")


if __name__ == "__main__":
    main()
