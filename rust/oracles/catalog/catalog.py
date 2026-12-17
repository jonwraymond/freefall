"""Data-only facade for `catalog.py`'s parsing: the models a vendor's answer holds.

`catalog_source.py` is the live module, verbatim. A `Model` is its six fields as
a dict, in the dataclass's order (annotated `dict` so the bridge passes any JSON
value through as one); a `Catalog` is its vendor, the epoch seconds
it was fetched at, its source line and its models.
"""

from __future__ import annotations

from dataclasses import asdict
from typing import Any

from catalog import catalog_source as _src


def parse_flat(vendor: str, body: Any) -> list[dict]:
    """`parse(vendor, body)`: the vendor's model list, sorted by id. `CatalogError`
    is a RuntimeError, raised here as that base class with the same message: the
    message is the contract, and the bridge raises built-in exception classes."""
    try:
        return [asdict(m) for m in _src.parse(vendor, body)]
    except _src.CatalogError as exc:
        raise RuntimeError(str(exc)) from None


def parser_flat(vendor: str, entry: Any) -> dict | None:
    """The vendor's entry parser on one entry (`PARSERS[vendor](entry)`)."""
    model = _src.PARSERS[vendor](entry)
    return None if model is None else asdict(model)


def valid_cached_model_flat(row: Any) -> bool:
    """`_valid_cached_model(row)`."""
    return _src._valid_cached_model(row)


def filtered_flat(models: dict, vision: bool, tools: bool) -> list[dict]:
    """`Catalog.filtered(vision=..., tools=...)` over these models."""
    cat = _src.Catalog("", [_src.Model(**m) for m in models], 0.0, "")
    return [asdict(m) for m in cat.filtered(vision=vision, tools=tools)]


def drives_freefall_flat(model: dict) -> dict:
    """`Model.drives_freefall()`: `vision and tools`, which is the operand Python hands back."""
    return _src.Model(**model).drives_freefall()


def catalog_date_flat(fetched_at: float) -> str:
    """`Catalog.date` for that fetch time."""
    return _src.Catalog("", [], fetched_at, "").date


def to_json_flat(vendor: str, fetched_at: float, source: str, models: dict) -> dict:
    """`to_json(catalog, models)`: the shape the app reads."""
    cat = _src.Catalog(vendor, [_src.Model(**m) for m in models], fetched_at, source)
    return _src.to_json(cat, cat.models)
