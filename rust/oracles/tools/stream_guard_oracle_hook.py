"""Record the upstream stream-guard tests through the data-only oracle.

Every `StreamGuard.feed` the test suite makes is replayed through
`oracles.stream_guard.guard.feed(state, chunk)` with the guard's real state
before the call; the oracle's result must agree with the real one (the
recorder then has the real flows as cases).

    python -m pytest tests/test_stream_repeats.py -p stream_guard_oracle_hook ...
    PYTHONPATH=rust/oracles
"""

from __future__ import annotations

import pathlib
import sys

import freefall.brain.stream_guard as live

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from stream_guard import guard as oracle  # noqa: E402  (rust/oracles/stream_guard)


def _state(g) -> dict:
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


_real_feed = live.StreamGuard.feed


def _feed(self, chunk):
    before = _state(self)
    if isinstance(chunk, live.Delta):
        as_json = {"text": str(chunk), "offset": chunk.offset, "attempt": chunk.attempt}
    else:
        as_json = chunk
    out = oracle.feed(before, as_json)
    real = _real_feed(self, chunk)
    after = _state(self)
    assert out["emit"] == real, (out["emit"], real)
    assert out["text"] == after["text"] and out["got"] == after["got"] and out["diverged"] == after["diverged"], (out, after)
    assert out["repeats"] == after["repeats"] and out["reordered"] == after["reordered"] and out["restarts"] == after["restarts"]
    return real


live.StreamGuard.feed = _feed
