//! Differential test: the Rust `urlsplit`, `unquote` and `ip_address` against
//! Python's, on the fixture `gen_fixture.py` writes from Python itself
//! (`rust/oracles/tools/pyurl_gen_fixture.py`). The split, host, port, every refusal
//! and every decoding must be the same.

use freefall_pyurl::{
    IpKind, ip_address, ipv4_is_loopback, ipv6_loopback_and_mapped, unquote, urlsplit,
};
use serde_json::Value;

fn fixture() -> Value {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/urllib_cases.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn urlsplit_matches_python() {
    let f = fixture();
    let mut checked = 0;
    for c in f["urlsplit"].as_array().unwrap() {
        let url = c["url"].as_str().unwrap();
        let got = urlsplit(url);
        if let Some(err) = c.get("error").and_then(Value::as_str) {
            assert!(
                got.is_err(),
                "{url:?}: Python raises {err:?}, Rust split {:?}",
                got.unwrap()
            );
            assert_eq!(got.unwrap_err(), err, "{url:?}: a different ValueError");
        } else {
            let u = got.unwrap_or_else(|e| panic!("{url:?}: Rust raises {e:?}, Python splits"));
            let want: Vec<&str> = c["split"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            assert_eq!(
                [
                    u.scheme.as_str(),
                    u.netloc.as_str(),
                    u.path.as_str(),
                    u.query.as_str(),
                    u.fragment.as_str()
                ],
                want.as_slice(),
                "{url:?}"
            );
            match c.get("hostname") {
                Some(Value::Null) => assert!(u.hostname().is_none(), "{url:?}: hostname"),
                Some(Value::String(h)) => assert_eq!(
                    u.hostname().as_deref(),
                    Some(h.as_str()),
                    "{url:?}: hostname"
                ),
                _ => {}
            }
            if c.get("hostname_error").is_some() {
                // hostname never raises in Python; the fixture carries no such case.
                panic!("{url:?}: unexpected hostname_error in fixture");
            }
            match c.get("port") {
                Some(Value::Null) => assert_eq!(u.port().unwrap(), None, "{url:?}: port"),
                Some(p) => assert_eq!(
                    u.port().unwrap(),
                    Some(p.as_u64().unwrap()),
                    "{url:?}: port"
                ),
                None => {}
            }
            if let Some(e) = c.get("port_error").and_then(Value::as_str) {
                assert_eq!(
                    u.port().unwrap_err(),
                    e,
                    "{url:?}: a different port ValueError"
                );
            } else {
                assert!(
                    u.port().is_ok(),
                    "{url:?}: Rust raises on the port, Python does not"
                );
            }
        }
        checked += 1;
    }
    assert!(
        checked > 150,
        "the fixture shrank: {checked} urlsplit cases"
    );
}

#[test]
fn unquote_matches_python() {
    let f = fixture();
    let mut checked = 0;
    for c in f["unquote"].as_array().unwrap() {
        let s = c["in"].as_str().unwrap();
        let want = c["out"].as_str().unwrap();
        assert_eq!(unquote(s), want, "{s:?}");
        checked += 1;
    }
    assert!(checked > 80, "the fixture shrank: {checked} unquote cases");
}

#[test]
fn ip_address_matches_python() {
    let f = fixture();
    let mut checked = 0;
    for c in f["ip_address"].as_array().unwrap() {
        let a = c["in"].as_str().unwrap();
        let got = ip_address(a);
        match c["kind"].as_str() {
            Some("IPv6Address") => assert_eq!(got, Ok(IpKind::Ipv6), "{a:?}"),
            Some("IPv4Address") => assert_eq!(got, Ok(IpKind::Ipv4), "{a:?}"),
            _ => {
                let err = c["error"].as_str().unwrap_or_default();
                assert!(
                    got.is_err(),
                    "{a:?}: Python refuses ({err:?}), Rust accepts"
                );
            }
        }
        checked += 1;
    }
    assert!(
        checked > 80,
        "the fixture shrank: {checked} ip_address cases"
    );
}

#[test]
fn ip_loopback_and_mapped_match_python() {
    let f = fixture();
    let mut checked = 0;
    for c in f["ip_address"].as_array().unwrap() {
        let a = c["in"].as_str().unwrap();
        let Some(loopy) = c.get("loopback") else {
            continue;
        };
        let mapped = c["mapped"].as_str().map(str::to_string);
        match c["kind"].as_str().unwrap() {
            "IPv4Address" => {
                assert_eq!(ipv4_is_loopback(a), Some(loopy.as_bool().unwrap()), "{a:?}");
                assert_eq!(ipv6_loopback_and_mapped(a), None, "{a:?} is not IPv6");
            }
            "IPv6Address" => {
                let (loopback, got_mapped) = ipv6_loopback_and_mapped(a).unwrap();
                assert_eq!(loopback, loopy.as_bool().unwrap(), "{a:?}");
                // the fixture carries the mapped address as Python prints it (dotted)
                let want = mapped.as_deref().map(|m| {
                    let o: Vec<u32> = m.split('.').map(|x| x.parse().unwrap()).collect();
                    (o[0] << 24) | (o[1] << 16) | (o[2] << 8) | o[3]
                });
                assert_eq!(got_mapped, want, "{a:?}");
                assert_eq!(ipv4_is_loopback(a), None, "{a:?} is not IPv4");
            }
            _ => {}
        }
        checked += 1;
    }
    assert!(checked >= 20, "fixture carries {checked} loopback cases");
}
