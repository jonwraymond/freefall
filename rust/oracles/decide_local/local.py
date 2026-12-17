"""The data-only surface of `LocalDecider` (the module next to this file,
verbatim): `decide` over questions given as their fields, with the clock left
out. The module's pure functions (`normalize`, `strip_marks`, `readings`,
`risky`, `imperative`, `risk_level`) are exported from the module itself.
"""

from __future__ import annotations

import asyncio

from freefall.decide.base import Question

from . import local_source as _src


def decide_flat(questions: list[dict], text: str) -> list[dict]:
    """`LocalDecider().decide(questions, text=text)` with `latency_ms` left out.
    A question is its fields: name, kind, instructions, options, levels."""
    qs = [
        Question(
            name=q["name"],
            kind=q["kind"],
            instructions=q.get("instructions", ""),
            options=q.get("options"),
            levels=q.get("levels"),
        )
        for q in questions
    ]
    answers = asyncio.run(_src.LocalDecider().decide(qs, text=text))
    return [
        {
            "name": a.name,
            "kind": a.kind,
            "probability": a.probability,
            "choice": a.choice,
            "probabilities": a.probabilities,
            "score": a.score,
            "backend": a.backend,
        }
        for a in answers
    ]


def decider_name() -> str:
    """`LocalDecider.name`."""
    return _src.LocalDecider.name
