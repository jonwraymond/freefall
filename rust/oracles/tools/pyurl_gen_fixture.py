"""Write `rust/pyurl/tests/fixtures/urllib_cases.json` from Python's own `urllib.parse`
and `ipaddress`, for the Rust port's parity test (`cargo test` in `rust/pyurl`).

    .venv/bin/python rust/oracles/tools/pyurl_gen_fixture.py

Every case holds what Python returns for one input; the Rust test requires the same.
"""

from __future__ import annotations

import ipaddress
import json
import pathlib
import sys
from urllib.parse import unquote, urlsplit

OUT = pathlib.Path(__file__).resolve().parents[2] / "pyurl" / "tests" / "fixtures" / "urllib_cases.json"

URLS = [
    "", "http://example.org", "https://example.org:8080/a/b?c=d#e", "http://x:1", "http://x:0/", "http://x:65535",
    "http://x:65536/", "http://x:99999/", "http://x:abc/", "http://x:1.0/", "http://x: 1/", "http://x:1 /",
    "http://x /", "http://x/", "http://x", "http://", "http:", "http:/", "HTTP://EXAMPLE.ORG/Path",
    "mailto:me@example.org?subject=Hi%20there&body=Hello", "mailto:a@b", "mailto:", "mailto:a@b#x",
    "MAILTO:A@B.CC", "hTTps://ExAmPlE.OrG/PaTh", "file:///tmp/test", "ftp://example.org", "custom:abc",
    "data:text/plain,hello", "javascript:alert(1)", "chrome://settings", "x-apple-reminderkit://x",
    "ms-settings:", "ms-word:", "about:blank", "1http://x", "+http://x", ".http://x", "tel:+1", "sms:+1",
    "https://example.org?", "https://example.org#", "https://example.org?#", "https://example.org#?",
    "https://example.org/a?b#c?d", "https://example.org/a#b?c", "http://example.org:80:", "http://example.org:",
    "http://user@example.org", "http://a:b@c:1/", "http://a@b@c", "http://@example.org/", "http://:@/",
    "http://:1/", "http://::1", "http://[::1]", "http://[::1]:8/", "http://[::1]:8080/x", "http://[::1]:",
    "http://[::1", "http://::1]", "http://[]", "http://[]:1", "http://[::]", "http://[::]:1/", "http://[v1.x]",
    "http://[v1.a]", "http://[v.x]", "http://[vx.a]", "http://[v1]", "http://[v1.]", "http://[V1.A]:1",
    "http://[1.2.3.4]/", "http://[::ffff:1.2.3.4]/", "http://[::ffff:001.2.3.4]/", "http://[fe80::1%eth0]/",
    "http://[fe80::1%25eth0]/", "http://[fe80::1%]/", "http://[::1].", "http://[::1]x", "http://x[::1]",
    "http://[::1]:80x", "http://[::1]::80", "http://[2001:db8::1]:443/", "http://[1:2:3:4:5:6:7:8]/",
    "http://[1:2:3:4:5:6:7:8:9]/", "http://[1:2:3:4:5:6:7]/", "http://[1::2::3]/", "http://[:1:2:3:4:5:6:7]",
    "http://[1:2:3:4:5:6:7:]/", "http://[12345]/", "http://[g]/", "http://[1:2:3:4:5:6:1.2.3.4]/",
    "http://[1:2:3:4:5:6:1.2.3]/", "http://[1:2:3:4:5:6:300.2.3.4]/", "http://[1:2:3:4:5::1.2.3.4]/",
    "http://[::1.2.3.4]/", "http://[::01.2.3.4]/", "http://[a:b:c:d:e:f:0:0]/", "http://[A-B]/",
    "http://[::ffff]/", "http://[0:0:0:0:0:0:0:0]/", "http://[::0001]/", "http://[1:2:3:4:5:6:7:8:]/",
    "http://[١:2]/", "http://[1:2:3:4:5:6:7:8]", "http://[a\nb]/", "http://[v1.a\n]/", "http://[v1.a]/\n",
    "http://éxample.org/", "http://éxample.org:1/", "http://ｅxample.org/", "http://example。org/",
    "http://example﹕org/", "http://x．y/", "http://＠x/", "http://x＠y/", "http://x＃y/", "http://x／y/",
    "http://x？y/", "http://\u2100/", "http://\uff10/", "http://xn--x/", "http://XN--55QX5D/",
    "http://x\ty/", "http://x\ny/", "http://x\ry/", "http://\tx/\ty", " \t\n\rhttp://x/ ", "\x00http://x/",
    "\x1f http://x/", " http://x/", "http://x/ ", "http://x/\x00", "http://x/\x1f", "http://x/\x7f",
    "http://x/\x80", "http://x/\xa0", "http://example.org/path(a)", "http://example.org/p)a",
    "http://example.org/a'b", 'http://example.org/a"b', "http://example.org/a<b", "http://example.org/a>b",
    "http://example.org/a\\b", "http://example.org/%", "http://example.org/%41", "http://example.org/%ff",
    "http://example.org/%C3", "http://example.org/%C3%A9", "http://example.org/%c3%a9", "http://example.org/%2",
    "http://example.org/%2G", "http://example.org/%g2", "http://example.org/%%", "http://example.org/%%41",
    "http://example.org/%4", "http://example.org/a%", "http://%25/", "http://%2f/", "http://%2F/",
    "http://%41./", "http://%2541/", "http://example.org/%ED%A0%80", "http://example.org/%F0%80%80%80",
    "http://example.org/%F0%9F%98%80", "http://example.org/\U0001F600", "http://example.org/%F0%9F",
    "http://example.org/%E2%82", "http://example.org/%E2%82AC", "http://example.org/%C0%80",
    "http://example.org/%F4%90%80%80", "http://example.org/%F8", "http://example.org/%FE%FF",
    "http://a%41b/", "http://%/", "http://%/x", "http://x%/", "http://x%y/", "http://[::1]:١/",
    "http://x:+1/", "http://x:-1/", "http://x:１/", "http://x:1a/", "http://x:a1/", "http://X.Y.Z.",
    "http://x..y", "http://.x", "http://x.", "http://..", "http://...", "http://x:/", "http://x://",
    "http:////x", "http:///x", "http://x//y", "http://x/?/", "http://x/#/", "http://x/?#",
    "http://example.org.", "http://EXAMPLE.ORG/", "http://ExAmPlE.OrG/", "http://ıx/", "http://İx/",
    "http://ΣΊΣΥΦΟΣ/", "http://σίσυφος/", "http://ſx/", "http://K/", "http://x:00080/",
    "http://x:000000000000000000000000000000000000000000000000000000000000000000000080/",
    "a:b:c", "a:b/c", "a:/b", "a://b", "a:b?c#d", ":x", "a:", ":", "::", "a::", "a:b::", "a+b-c.d://x",
    "a@b://x", "a b://x", "a'b://x", "é://x", "1a://x", "-a://x", "+a://x", "a\\b://x",
]

QUOTES = [
    "", "abc", "%", "%%", "a%", "%a", "%4", "%41", "%41%42", "%ff", "%FF", "%c3%a9", "%C3%A9", "%C3",
    "%c3%a", "%C3%A9x", "é", "%é", "é%41", "%41é", "%41é%42", "%ED%A0%80", "%F0%80%80%80", "%F0%9F%98%80",
    "%F0%9F", "%E2%82", "%E2%82AC", "%C0%80", "%F4%90%80%80", "%F8", "%FE%FF", "%80", "%bf", "%c2",
    "%c2%41", "%e0%80%80", "%e0%80", "%f0%82%82%ac", "%f0%82%82", "%f0%9f", "%f4%8f%bf%bf", "%f4%90%80%80",
    "%fb%bf%bf%bf", "%fc%84%80%80%80", "%fd", "%fe", "%ff", "%fe%ff%ff", "%00", "%0a", "%09", "%25",
    "%2525", "%2f", "%2F", "%2Fx", "a%2Fb", "%3F", "%23", "%20", "%7E", "%7e", "%gg", "%0g", "%g0", "%0",
    "%00%00", "%c3%28", "%a0%80", "%e1%80", "%f0%28%8c%28", "%f0%90%8c%28", "%c0%af", "%e0%80%af",
    "%f0%80%80%af", "%f8%80%80%80%af", "%fc%80%80%80%80%af", "%ed%a0%80%ed%b0%80", "%ef%bf%be",
    "%ef%bf%bf", "%f7%bf%bf%bf", "%f0%9f%98", "%f0%9f", "%f0", "%f0%9f%98%80x", "x%f0%9f%98%80",
    "é%f0%9f%98%80", "%f0%9f%98%80é", "%ff%fe%fd", "%c3%a9%c3", "%c3%c3%a9", "a%41%42b%c3%a9c",
]

IPS = [
    "", "1.2.3.4", "01.2.3.4", "1.02.3.4", "1.2.3.04", "0.0.0.0", "255.255.255.255", "256.1.1.1",
    "1.2.3", "1.2.3.4.5", "1.2.3.", ".1.2.3.4", "1..2.3", "1.2.3.4/24", "1.2.3.4%x", "a.b.c.d", "1.2.3.4.",
    "1.2.3.４", "١.2.3.4", "1.2.3.-1", "+1.2.3.4", "1.2.3.4 ", " 1.2.3.4", "1.2.3.4\n", "999.1.1.1",
    "1000.1.1.1", "0001.1.1.1", "::", "::1", "1::", "1::1", "::ffff:1.2.3.4", "::ffff:01.2.3.4",
    "::ffff:1.2.3", "::ffff:256.2.3.4", "1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7", "1:2:3:4:5:6:7:8:9",
    "1:2:3:4:5:6:7:8::", "::1:2:3:4:5:6:7:8", "1::2::3", ":1:2:3:4:5:6:7", "1:2:3:4:5:6:7:", ":::",
    "1:::2", "12345::", "g::", "::g", "G::", "FFFF::", "ffff::", "::FFFF", "ABCDEF::", "1:2:3:4:5:6:1.2.3.4",
    "1:2:3:4:5:6:1.2.3", "1:2:3:4:5:6:300.2.3.4", "1:2:3:4:5::1.2.3.4", "::1.2.3.4", "::01.2.3.4",
    "1:2:3:4:5:6:7:1.2.3.4", "fe80::1%eth0", "fe80::1%", "fe80::1%a%b", "%", "fe80%eth0", "1.2.3.4%x",
    "/", "::/128", "1:2:3:4:5:6:7:", ":", "1:", ":1", "1:2", "١::", "1::٢", "::١", "1:2:3:4:5:6:7:8:9:10",
    "1:2:3:4:5:6:7:8:9:10:11", "::ffff:0.0.0.0", "::ffff:255.255.255.255", "0:0:0:0:0:0:0:0",
    "00:00:00:00:00:00:00:00", "0000:0000:0000:0000:0000:0000:0000:0000", "00000::", "1:2:3:4:5:6:7:8\n",
    "\n1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7:8 ", "1:2:3:4:5:6:7:8/64", "1:2:3:4:5:6:7:8/128/1",
    "a" * 46, "1:" * 23, "::" + ":1" * 8, "v1.a", "v1.a\nb", "vx.a", "v.x", "v1", "v1.", "V1.A", "v1.a:b",
    "vff.abc", "v1.@", "v1.a@b", "::1%", "fe80::%eth", "1:2:3:4:5:6:7:1.2.3.4%z", "1.2.3.4%eth0",
]


def split_case(url: str) -> dict:
    case = {"url": url}
    try:
        u = urlsplit(url)
    except ValueError as e:
        case["error"] = str(e)
        return case
    case["split"] = [u.scheme, u.netloc, u.path, u.query, u.fragment]
    try:
        case["hostname"] = u.hostname
    except ValueError as e:
        case["hostname_error"] = str(e)
    try:
        case["port"] = u.port
    except ValueError as e:
        case["port_error"] = str(e)
    return case


# Addresses config._is_loopback decides on (rust/egress-rs): every loopback form
# Python knows, the mapped IPv4 range both ways, and nearby non-loopback addresses.
LOOPBACK_IPS = [
    "127.0.0.1", "127.1.2.3", "127.255.255.254", "126.255.255.255", "128.0.0.0", "0.0.0.0", "10.0.0.5", "192.168.1.1",
    "::1", "::", "0:0:0:0:0:0:0:1", "0:0:0:0:0:0:1:0", "::2", "fe80::1", "::ffff:127.0.0.1", "::ffff:127.1.2.3",
    "::ffff:10.0.0.1", "::ffff:0.0.0.0", "0:0:0:0:0:ffff:7f00:1", "::ffff:0:127.0.0.1", "64:ff9b::1.2.3.4",
]


def main() -> None:
    ip_cases = []
    for a in IPS + LOOPBACK_IPS:
        try:
            ip = ipaddress.ip_address(a)
        except ValueError as e:
            ip_cases.append({"in": a, "kind": None, "error": str(e)})
            continue
        # what config._is_loopback reads: is_loopback, and an IPv6 address's ipv4_mapped
        mapped = getattr(ip, "ipv4_mapped", None)
        ip_cases.append({"in": a, "kind": "IPv6Address" if ip.version == 6 else "IPv4Address", "loopback": ip.is_loopback, "mapped": str(mapped) if mapped is not None else None})
    cases = {
        "python": sys.version.split()[0],
        "urlsplit": [split_case(u) for u in URLS],
        "unquote": [{"in": q, "out": unquote(q)} for q in QUOTES],
        "ip_address": ip_cases,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(cases, ensure_ascii=False, indent=1) + "\n")
    print(f"wrote {OUT}: {len(cases['urlsplit'])} urlsplit, {len(cases['unquote'])} unquote, {len(ip_cases)} ip_address")


if __name__ == "__main__":
    main()
