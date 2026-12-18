"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's directory* (`rust/oracles/fastpath/`), so the live tests must call
the oracle. Tests only call the live functions and the live gate; the tracer
then records the exact arguments the tests produced.

    PYTHONPATH=rust/oracles:rust/oracles/tools pytest -p fastpath_oracle_hook tests/test_gate_fast_path.py

Every wrapped call runs the live function first, then the flat oracle on the
same arguments, and asserts the results agree. `gate.py` bound the element
helpers by name at import, so those bindings are rebound too.
"""

from __future__ import annotations

import sys

import freefall.commands as _cmd
import freefall.safety.gate as _gate
from fastpath import fastpath as _oracle


def _wrap(name, live):
    def wrapper(*args, **kwargs):
        got = live(*args, **kwargs)
        flat = getattr(_oracle, f"{name}_flat")(*args, **kwargs)
        assert flat == got, (name, args, got, flat)
        return got

    return wrapper


def pytest_configure(config):  # noqa: ANN001
    # `fast_field` is a staticmethod: rebind it as one, or it gains an implicit first argument.
    pairs = {
        "fast_name_ok": _gate.fast_name_ok,
        "element_name": _cmd.element_name,
        "element_names": _cmd.element_names,
        "element_dialog": _cmd.element_dialog,
    }
    wrapped = {name: _wrap(name, live) for name, live in pairs.items()}
    wrapped["fast_field"] = _wrap("fast_field", _gate.SafetyGate.fast_field)
    _gate.fast_name_ok = wrapped["fast_name_ok"]
    _gate.SafetyGate.fast_field = staticmethod(wrapped["fast_field"])
    for name in ("element_name", "element_names", "element_dialog"):
        setattr(_cmd, name, wrapped[name])
    for mod in list(sys.modules.values()):
        for name, live in pairs.items():
            if getattr(mod, name, None) is live:
                setattr(mod, name, wrapped[name])
