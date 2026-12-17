"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's files*. Upstream's tests reach `open_links` through
`freefall.instant` (which binds `instant_link` and `link_error` at import), so
this plugin rebinds those two names to the oracle's wrappers. The wrappers
only call the real functions; the tracer then records the exact arguments the
test suite produces.

    PYTHONPATH=rust/oracles/tools:rust/oracles/links pytest -p oracle_hook tests/test_open_links.py ...
"""

import freefall.instant as _instant
from links import open_links_source as _oracle  # rust/oracles/links/open_links_source.py (the live module, verbatim)


def pytest_configure(config):
    _instant.instant_link = _oracle.instant_link
    _instant.link_error = _oracle.link_error
