"""Data-only facade for `decide/base.py`'s five standard questions.

`base_source.py` is the live module, verbatim. A `Question` is its five fields as
a dict, in the dataclass's order (`options` and `levels` are None unless set).
"""

from __future__ import annotations

from dataclasses import asdict

from questions import base_source as _src


def addressed_to_agent_flat() -> dict:
    """`addressed_to_agent()`."""
    return asdict(_src.addressed_to_agent())


def target_flat(options: list[str]) -> dict:
    """`target(options)`."""
    return asdict(_src.target(list(options)))


def step_done_flat() -> dict:
    """`step_done()`."""
    return asdict(_src.step_done())


def risk_flat(levels: int) -> dict:
    """`risk(levels)`."""
    return asdict(_src.risk(levels))


def needs_replan_flat() -> dict:
    """`needs_replan()`."""
    return asdict(_src.needs_replan())
