"""The data-only surface of `freefall.open_links` and `freefall.tlds`: the TLD
table behind a function. The two modules themselves sit next to this file,
verbatim but for one import made relative to the copy (`open_links_source.py`,
`tlds_source.py`; test_rust_oracles.py asserts both), so `instant_link` and
`link_error` are exported from the module and recorded against the real code.
"""

from __future__ import annotations

from .open_links_source import instant_link, link_error  # noqa: F401
from .tlds_source import TLDS


def is_tld(label: str) -> bool:
    """True when `label` (lowercased, as `open_links` reads it) is in the IANA root-zone table."""
    return label.lower() in TLDS
