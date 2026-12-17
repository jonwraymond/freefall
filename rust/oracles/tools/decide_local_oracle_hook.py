"""Record the upstream local-decider tests through the oracle module.

Every call the suite makes to `freefall.decide.local.risky`, `imperative` or
`risk_level`, and every `LocalDecider.decide`, is replayed through the oracle's
verbatim copy (`decide_local.local_source`) and the result must agree.

    python -m pytest tests/test_local_decider.py tests/test_risk_word_forms.py \\
        tests/test_local_decider_word_forms.py -p decide_local_oracle_hook ...
    PYTHONPATH=rust/oracles:rust/oracles/tools
"""

from __future__ import annotations

import asyncio
import pathlib
import sys

import freefall.decide.local as live

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from decide_local import local as facade  # noqa: E402
from decide_local import local_source as oracle  # noqa: E402  (the verbatim copy)

_originals = {"risky": live.risky, "imperative": live.imperative, "risk_level": live.risk_level}


def _wrap(name):
    real = _originals[name]

    def call(*args, **kwargs):
        out = getattr(oracle, name)(*args, **kwargs)
        assert out == real(*args, **kwargs), (name, args, kwargs, out)
        return out

    return call


def _install() -> None:
    """Route every module that holds one of the originals to the oracle."""
    for name, real in _originals.items():
        wrapped = _wrap(name)
        for mod in list(sys.modules.values()):
            if getattr(mod, name, None) is real:
                setattr(mod, name, wrapped)


_real_decide = live.LocalDecider.decide
_pending: list[tuple[list[dict], str, list]] = []


async def _decide(self, questions, *, text="", images=(), state=None):
    out = await _real_decide(self, questions, text=text, images=images, state=state)
    flat = [
        {"name": q.name, "kind": q.kind, "instructions": q.instructions, "options": q.options, "levels": q.levels}
        for q in questions
    ]
    # decide_flat runs its own event loop: replay it once this test's loop is gone.
    _pending.append((flat, text, out))
    return out


live.LocalDecider.decide = _decide
_install()


def pytest_collection_finish(session):
    _install()


def pytest_runtest_teardown(item, nextitem):
    while _pending:
        flat, text, out = _pending.pop(0)
        flat_out = facade.decide_flat(flat, text)
        assert [a.choice for a in out] == [a["choice"] for a in flat_out]
        assert [a.probability for a in out] == [a["probability"] for a in flat_out]
        assert [a.probabilities for a in out] == [a["probabilities"] for a in flat_out]
        assert [a.score for a in out] == [a["score"] for a in flat_out]
