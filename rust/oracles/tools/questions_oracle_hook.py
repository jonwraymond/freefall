"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's directory* (`rust/oracles/questions/`), so the live tests must call
the oracle. Tests only call the live constructors; the tracer then records the
exact arguments the tests produced.

    PYTHONPATH=rust/oracles:rust/oracles/tools pytest -p questions_oracle_hook \
        tests/test_local_decider.py ...

Every wrapped call runs the live constructor first, then the flat oracle on the
same arguments, and asserts the question's fields agree. Modules that bound the
constructors by name are rebound too.
"""

from __future__ import annotations

import sys
from dataclasses import asdict

import freefall.decide.base as _live
from questions import questions as _oracle

LIVE = {name: getattr(_live, name) for name in ("addressed_to_agent", "target", "step_done", "risk", "needs_replan")}


def _wrap(name):
    def wrapper(*args, **kwargs):
        got = LIVE[name](*args, **kwargs)
        flat = getattr(_oracle, f"{name}_flat")(*(list(a) if isinstance(a, (list, tuple)) and name == "target" else a for a in args), **kwargs)
        assert flat == asdict(got), (got, flat)
        return got

    return wrapper


def pytest_configure(config):  # noqa: ANN001
    wrapped = {name: _wrap(name) for name in LIVE}
    for name, fn in wrapped.items():
        setattr(_live, name, fn)
    for mod in list(sys.modules.values()):
        for name, fn in wrapped.items():
            if getattr(mod, name, None) is LIVE[name]:
                setattr(mod, name, fn)
