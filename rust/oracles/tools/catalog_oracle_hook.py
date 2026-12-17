"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's directory* (`rust/oracles/catalog/`), so the live tests must call the
oracle. Tests only call the live functions; the tracer then records the exact
arguments the tests produced.

    PYTHONPATH=rust/oracles:rust/oracles/tools pytest -p catalog_oracle_hook \\
        tests/test_catalog_cache_rows.py tests/test_catalog_tested_metadata.py ...

Every wrapped call runs the live function first, then the flat oracle on the same
arguments, and asserts the results agree — a raised error's type and message
included.
"""

from __future__ import annotations

from dataclasses import asdict

import freefall.catalog as _live
from catalog import catalog as _oracle

LIVE = {
    "parse": _live.parse,
    "valid": _live._valid_cached_model,
    "to_json": _live.to_json,
}


def _both(flat, live):
    """Run both: equal results, or the same error (type and message)."""
    try:
        got = live()
    except Exception as exc:  # noqa: BLE001
        try:
            flat_got = flat()
        except Exception as flat_exc:  # noqa: BLE001
            # CatalogError is a RuntimeError: the flat surface raises the base class, same message.
            assert (type(flat_exc) is type(exc) or isinstance(exc, RuntimeError) and type(flat_exc) is RuntimeError) and str(flat_exc) == str(exc), (exc, flat_exc)
        else:
            raise AssertionError(f"oracle returned {flat_got!r} where the live module raises: {exc}") from exc
        raise exc
    return got, flat()


def wrap_parse(vendor: str, body) -> list:
    got, flat_got = _both(lambda: _oracle.parse_flat(vendor, body), lambda: LIVE["parse"](vendor, body))
    assert flat_got == [asdict(m) for m in got], (got, flat_got)
    return got


def wrap_valid(row) -> bool:
    got, flat_got = _both(lambda: _oracle.valid_cached_model_flat(row), lambda: LIVE["valid"](row))
    assert flat_got is got, (got, flat_got)
    return got


def wrap_to_json(cat, models) -> dict:
    got, flat_got = _both(
        lambda: _oracle.to_json_flat(cat.vendor, cat.fetched_at, cat.source, [asdict(m) for m in models]),
        lambda: LIVE["to_json"](cat, models),
    )
    assert flat_got == got, (got, flat_got)
    return got


def wrap_filtered(self, *, vision: bool = False, tools: bool = False) -> list:
    got, flat_got = _both(
        lambda: _oracle.filtered_flat([asdict(m) for m in self.models], vision, tools),
        lambda: LIVE["filtered"](self, vision=vision, tools=tools),
    )
    assert flat_got == [asdict(m) for m in got], (got, flat_got)
    return got


def wrap_drives(self) -> bool:
    got, flat_got = _both(lambda: _oracle.drives_freefall_flat(asdict(self)), lambda: LIVE["drives"](self))
    assert flat_got is got, (got, flat_got)
    return got


def pytest_configure(config):  # noqa: ANN001
    LIVE["filtered"] = _live.Catalog.filtered
    LIVE["drives"] = _live.Model.drives_freefall
    _live.parse = wrap_parse
    _live._valid_cached_model = wrap_valid
    _live.to_json = wrap_to_json
    _live.Catalog.filtered = wrap_filtered
    _live.Model.drives_freefall = wrap_drives
