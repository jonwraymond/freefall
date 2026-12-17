//! `urllib.parse.urlsplit`, `urllib.parse.unquote` and `ipaddress.ip_address`
//! as Python 3.12 reads them.
//!
//! The freefall brain's `open_links` (which addresses `open` may go to) and
//! `redact` (which cuts URLs to their origin) are written on these, refusals
//! included, so the Rust ports keep their behaviour. This is a port of the
//! standard library's code, read with Python's own `str` tables
//! (`freefall_pycompat`), not a URL parser of its own.
//!
//! `tests/fixtures/urllib_cases.json` is written by
//! `../oracles/tools/pyurl_gen_fixture.py` from Python itself; `tests/parity.rs`
//! requires the same split, host, port, refusal and decoding.

#![forbid(unsafe_code)]

use freefall_pycompat::text::{lower, repr};
use unicode_normalization::UnicodeNormalization;

/// What `url.split(sep)` is to Python: the text before, the separator and the text after.
pub fn partition(s: &str, sep: char) -> (&str, &str, &str) {
    match s.find(sep) {
        Some(i) => (&s[..i], &s[i..i + sep.len_utf8()], &s[i + sep.len_utf8()..]),
        None => (s, "", ""),
    }
}

/// `s.rpartition(sep)`.
pub fn rpartition(s: &str, sep: char) -> (&str, &str, &str) {
    match s.rfind(sep) {
        Some(i) => (&s[..i], &s[i..i + sep.len_utf8()], &s[i + sep.len_utf8()..]),
        None => ("", "", s),
    }
}

/// A `urllib.parse.SplitResult`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SplitUrl {
    pub scheme: String,
    pub netloc: String,
    pub path: String,
    pub query: String,
    pub fragment: String,
}

/// `_WHATWG_C0_CONTROL_OR_SPACE`: every C0 control and the space.
fn is_c0_or_space(c: char) -> bool {
    (c as u32) <= 0x20
}

const SCHEME_CHARS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+-.";

/// `_splitnetloc(url, start)`: the netloc runs to the first `/`, `?` or `#` after `start`.
fn splitnetloc(url: &str, start: usize) -> (&str, &str) {
    let delim = ['/', '?', '#']
        .iter()
        .filter_map(|c| url[start..].find(*c).map(|i| start + i))
        .min()
        .unwrap_or(url.len());
    (&url[start..delim], &url[delim..])
}

/// `urllib.parse.urlsplit(url)`: `ValueError` where Python raises it.
pub fn urlsplit(url: &str) -> Result<SplitUrl, String> {
    // Only lstrip url as some applications rely on preserving trailing space.
    let mut url = url.trim_start_matches(is_c0_or_space).to_string();
    // `\t`, `\r` and `\n` are removed wherever they are.
    url = url.replace(['\t', '\r', '\n'], "");

    let mut scheme = String::new();
    if let Some(i) = url.find(':')
        && i > 0
        && url.as_bytes()[0].is_ascii_alphabetic()
    {
        let head = url[..i].to_string();
        if head.bytes().all(|c| SCHEME_CHARS.as_bytes().contains(&c)) {
            scheme = head.to_ascii_lowercase();
            url = url[i + 1..].to_string();
        }
    }

    let mut netloc = String::new();
    if url.starts_with("//") {
        let (n, rest) = splitnetloc(&url, 2);
        netloc = n.to_string();
        url = rest.to_string();
        // (The first two characters are not copied: they are the `//`.)
        let (open, close) = (netloc.contains('['), netloc.contains(']'));
        if open != close {
            return Err("Invalid IPv6 URL".into());
        }
        if open {
            check_bracketed_netloc(&netloc)?;
        }
    }

    let mut fragment = String::new();
    if let Some(i) = url.find('#') {
        fragment = url[i + 1..].to_string();
        url = url[..i].to_string();
    }
    let mut query = String::new();
    if let Some(i) = url.find('?') {
        query = url[i + 1..].to_string();
        url = url[..i].to_string();
    }
    checknetloc(&netloc)?;
    Ok(SplitUrl {
        scheme,
        netloc,
        path: url,
        query,
        fragment,
    })
}

/// `_checknetloc`: a non-ASCII netloc is refused when NFKC reads a `/`, `?`,
/// `#`, `@` or `:` into it (characters like U+2100 that expand to `a/c`).
fn checknetloc(netloc: &str) -> Result<(), String> {
    if netloc.is_empty() || netloc.is_ascii() {
        return Ok(());
    }
    let n: String = netloc
        .chars()
        .filter(|c| !matches!(c, '@' | ':' | '#' | '?'))
        .collect();
    let normalized: String = n.nfkc().collect();
    if n == normalized {
        return Ok(());
    }
    if normalized.contains(['/', '?', '#', '@', ':']) {
        return Err(format!(
            "netloc '{netloc}' contains invalid characters under NFKC normalization"
        ));
    }
    Ok(())
}

/// `_check_bracketed_netloc(netloc)`.
fn check_bracketed_netloc(netloc: &str) -> Result<(), String> {
    // This must mirror the splitting done in `hostinfo`.
    let (_, _, host_and_port) = rpartition(netloc, '@');
    let (before, open, bracketed) = partition(host_and_port, '[');
    let hostname;
    if !open.is_empty() {
        // No data is allowed before a bracket.
        if !before.is_empty() {
            return Err("Invalid IPv6 URL".into());
        }
        let (h, _, port) = partition(bracketed, ']');
        hostname = h;
        // No data is allowed after the bracket but before the port delimiter.
        if !port.is_empty() && !port.starts_with(':') {
            return Err("Invalid IPv6 URL".into());
        }
    } else {
        let (h, _, _) = partition(host_and_port, ':');
        hostname = h;
    }
    check_bracketed_host(hostname)
}

/// `_check_bracketed_host`: an IPvFuture address (`v...`) by its pattern, else
/// an IPv6 address (an IPv4 address in brackets is refused).
fn check_bracketed_host(hostname: &str) -> Result<(), String> {
    if hostname.starts_with('v') {
        // `\Av[a-fA-F0-9]+\..+\Z`
        let mut chars = hostname.chars();
        chars.next(); // the `v`
        let mut hex = 0;
        for c in chars.by_ref() {
            if c.is_ascii_hexdigit() {
                hex += 1;
            } else {
                if c != '.' {
                    return Err("IPvFuture address is invalid".into());
                }
                break;
            }
        }
        if hex == 0 || chars.next().is_none() {
            return Err("IPvFuture address is invalid".into());
        }
        // `.+` in Python without DOTALL stops at a line feed.
        if hostname.contains('\n') {
            return Err("IPvFuture address is invalid".into());
        }
        return Ok(());
    }
    match ip_address(hostname)? {
        IpKind::Ipv6 => Ok(()),
        IpKind::Ipv4 => Err("An IPv4 address cannot be in brackets".into()),
    }
}

impl SplitUrl {
    /// `_hostinfo`: `(hostname, port)` as read off the netloc.
    fn hostinfo(&self) -> (&str, Option<&str>) {
        let (_, _, hostinfo) = rpartition(&self.netloc, '@');
        let (_, open, bracketed) = partition(hostinfo, '[');
        let (hostname, port) = if !open.is_empty() {
            let (h, _, p) = partition(bracketed, ']');
            let (_, _, p) = partition(p, ':');
            (h, p)
        } else {
            let (h, _, p) = partition(hostinfo, ':');
            (h, p)
        };
        (hostname, if port.is_empty() { None } else { Some(port) })
    }

    /// `SplitResult.hostname`: lowercased, `None` when empty. A scoped IPv6
    /// address keeps its zone as written.
    pub fn hostname(&self) -> Option<String> {
        let h = self.hostinfo().0;
        if h.is_empty() {
            return None;
        }
        let (host, percent, zone) = partition(h, '%');
        Some(lower(host) + percent + zone)
    }

    /// `SplitResult.port`: `ValueError` where Python raises it.
    pub fn port(&self) -> Result<Option<u64>, String> {
        match self.hostinfo().1 {
            None => Ok(None),
            Some(p) => {
                // `port.isdigit() and port.isascii()`: the ASCII digits.
                if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) {
                    match p.parse::<u64>() {
                        Ok(v) if v <= 65535 => Ok(Some(v)),
                        _ => Err("Port out of range 0-65535".into()),
                    }
                } else {
                    Err(format!("Port could not be cast to integer value as '{p}'"))
                }
            }
        }
    }
}

/// `urllib.parse.unquote(string)`: `%xx` escapes decoded, each run of ASCII
/// read as UTF-8 with invalid sequences replaced; non-ASCII text as it is.
pub fn unquote(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut ascii: Vec<u8> = Vec::new();
    for c in s.chars() {
        if c.is_ascii() {
            ascii.push(c as u8);
        } else {
            flush_run(&mut ascii, &mut out);
            out.push(c);
        }
    }
    flush_run(&mut ascii, &mut out);
    out
}

fn flush_run(ascii: &mut Vec<u8>, out: &mut String) {
    if ascii.is_empty() {
        return;
    }
    let decoded = unquote_bytes(ascii);
    out.push_str(&String::from_utf8_lossy(&decoded));
    ascii.clear();
}

/// `_unquote_impl` on bytes: split on `%`; a `%` followed by two hex digits is
/// that byte, any other `%` stays.
fn unquote_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut parts = bytes.split(|&b| b == b'%');
    out.extend_from_slice(parts.next().unwrap_or(&[]));
    for item in parts {
        let hex = item.len() >= 2 && item[0].is_ascii_hexdigit() && item[1].is_ascii_hexdigit();
        if hex {
            out.push((hex_val(item[0]) << 4) | hex_val(item[1]));
            out.extend_from_slice(&item[2..]);
        } else {
            out.push(b'%');
            out.extend_from_slice(item);
        }
    }
    out
}

fn hex_val(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        _ => b - b'A' + 10,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpKind {
    Ipv4,
    Ipv6,
}

/// `ipaddress.ip_address(address)` on a str: which kind it is, `Err` with the
/// one `ValueError` Python raises when neither class reads it.
pub fn ip_address(address: &str) -> Result<IpKind, String> {
    if parse_ipv4(address).is_some() {
        return Ok(IpKind::Ipv4);
    }
    if parse_ipv6(address).is_ok() {
        return Ok(IpKind::Ipv6);
    }
    Err(format!(
        "{} does not appear to be an IPv4 or IPv6 address",
        repr(address)
    ))
}

/// `IPv4Address.is_loopback`: the first octet is 127. None when `address` is
/// not an IPv4 address (Python's `ip_address` would raise or read an IPv6 one).
pub fn ipv4_is_loopback(address: &str) -> Option<bool> {
    parse_ipv4(address).map(|ip| ip >> 24 == 127)
}

/// `IPv6Address.is_loopback` and `IPv6Address.ipv4_mapped`: the mapped IPv4
/// address (the last 32 bits when the address is `::ffff:a.b.c.d`, as the IPv4
/// integer) and the loopback answer Python 3.12 gives — a mapped address is a
/// loopback address when its IPv4 address is, otherwise only `::1` is. None
/// when `address` is not an IPv6 address.
pub fn ipv6_loopback_and_mapped(address: &str) -> Option<(bool, Option<u32>)> {
    let ip = parse_ipv6(address).ok()?;
    let mapped = (ip >> 32 == 0xffff).then_some((ip & 0xffff_ffff) as u32);
    let loopback = match mapped {
        Some(v4) => v4 >> 24 == 127,
        None => ip == 1,
    };
    Some((loopback, mapped))
}

/// `IPv4Address._ip_int_from_string` (after the `/` check in `__init__`).
fn parse_ipv4(s: &str) -> Option<u32> {
    if s.contains('/') {
        return None;
    }
    if s.is_empty() {
        return None;
    }
    let octets: Vec<&str> = s.split('.').collect();
    if octets.len() != 4 {
        return None;
    }
    let mut ip = 0u32;
    for o in octets {
        // `_parse_octet`: non-empty ASCII decimal digits, at most 3, no
        // leading zeros (glibc's inet_pton), at most 255.
        if o.is_empty() || o.len() > 3 || !o.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if o != "0" && o.starts_with('0') {
            return None;
        }
        let v: u32 = o.parse().ok()?;
        if v > 255 {
            return None;
        }
        ip = (ip << 8) | v;
    }
    Some(ip)
}

const HEXTET_COUNT: usize = 8;

/// `IPv6Address` on a str: `_split_scope_id`, then `_ip_int_from_string`.
fn parse_ipv6(s: &str) -> Result<u128, String> {
    if s.contains('/') {
        return Err(format!("Unexpected '/' in '{s}'"));
    }
    // `_split_scope_id`
    let (addr, sep, scope) = partition(s, '%');
    if !sep.is_empty() && (scope.is_empty() || scope.contains('%')) {
        return Err(format!("Invalid IPv6 address: \"'{s}'\""));
    }
    ip_int_from_string_v6(addr)
}

/// `IPv6Address._ip_int_from_string`.
fn ip_int_from_string_v6(ip_str: &str) -> Result<u128, String> {
    if ip_str.is_empty() {
        return Err("Address cannot be empty".into());
    }
    if ip_str.chars().count() > 45 {
        return Err(format!("At most 45 characters expected in '{ip_str}'"));
    }
    // We want to allow more parts than the max to be 'split' to preserve the
    // correct error message when there are too many parts combined with '::'.
    let max_parts = HEXTET_COUNT + 1;
    let mut parts: Vec<String> = ip_str
        .splitn(max_parts + 1, ':')
        .map(str::to_string)
        .collect();
    // An IPv6 address needs at least 2 colons (3 parts).
    if parts.len() < 3 {
        return Err(format!("At least 3 parts expected in '{ip_str}'"));
    }
    // If the address has an IPv4-style suffix, convert it to hexadecimal.
    if parts[parts.len() - 1].contains('.') {
        let last = parts.pop().unwrap_or_default();
        let ipv4_int = parse_ipv4(&last)
            .ok_or_else(|| format!("'{last}' does not appear to be an IPv4 or IPv6 address"))?;
        parts.push(format!("{:x}", (ipv4_int >> 16) & 0xFFFF));
        parts.push(format!("{:x}", ipv4_int & 0xFFFF));
    }
    // An IPv6 address can't have more than 8 colons (9 parts).
    if parts.len() > max_parts {
        return Err(format!(
            "At most {max_parts} colons permitted in '{ip_str}'"
        ));
    }
    // Disregarding the endpoints, find '::' with nothing in between.
    let mut skip_index: Option<usize> = None;
    for (i, part) in parts
        .iter()
        .enumerate()
        .skip(1)
        .take(parts.len().saturating_sub(2))
    {
        if part.is_empty() {
            if skip_index.is_some() {
                return Err(format!("At most one '::' permitted in '{ip_str}'"));
            }
            skip_index = Some(i);
        }
    }
    let (parts_hi, parts_lo, parts_skipped);
    if let Some(skip) = skip_index {
        // If we found a '::', then check if it also covers the endpoints.
        let mut hi = skip;
        let mut lo = parts.len() - skip - 1;
        if parts[0].is_empty() {
            hi = hi.saturating_sub(1);
            if hi != 0 {
                return Err(format!(
                    "Leading ':' only permitted as part of '::' in '{ip_str}'"
                ));
            }
        }
        if parts[parts.len() - 1].is_empty() {
            lo = lo.saturating_sub(1);
            if lo != 0 {
                return Err(format!(
                    "Trailing ':' only permitted as part of '::' in '{ip_str}'"
                ));
            }
        }
        let skipped = HEXTET_COUNT as i64 - (hi + lo) as i64;
        if skipped < 1 {
            return Err(format!(
                "Expected at most {} other parts with '::' in '{ip_str}'",
                HEXTET_COUNT - 1
            ));
        }
        parts_hi = hi;
        parts_lo = lo;
        parts_skipped = skipped as usize;
    } else {
        // Otherwise, allocate the entire address to parts_hi. The endpoints
        // could still be empty, but _parse_hextet() will check for that.
        if parts.len() != HEXTET_COUNT {
            return Err(format!(
                "Exactly {HEXTET_COUNT} parts expected without '::' in '{ip_str}'"
            ));
        }
        if parts[0].is_empty() {
            return Err(format!(
                "Leading ':' only permitted as part of '::' in '{ip_str}'"
            ));
        }
        if parts[parts.len() - 1].is_empty() {
            return Err(format!(
                "Trailing ':' only permitted as part of '::' in '{ip_str}'"
            ));
        }
        parts_hi = parts.len();
        parts_lo = 0;
        parts_skipped = 0;
    }
    // Now, parse the hextets into a 128-bit integer.
    let mut ip_int: u128 = 0;
    for p in parts.iter().take(parts_hi) {
        ip_int <<= 16;
        ip_int |= parse_hextet(p)? as u128;
    }
    // (`ip_int` is 0 when nothing was parsed, so the skipped hextets' shift
    // can be left out: `::` skips all 128 bits.)
    if parts_hi > 0 {
        ip_int <<= 16 * parts_skipped;
    }
    for p in parts.iter().skip(parts.len() - parts_lo) {
        ip_int <<= 16;
        ip_int |= parse_hextet(p)? as u128;
    }
    Ok(ip_int)
}

/// `IPv6Address._parse_hextet`: ASCII hex digits only, at most 4.
fn parse_hextet(hextet: &str) -> Result<u16, String> {
    if hextet.is_empty() || !hextet.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("Only hex digits permitted in '{hextet}'"));
    }
    if hextet.len() > 4 {
        return Err(format!("At most 4 characters permitted in '{hextet}'"));
    }
    u16::from_str_radix(hextet, 16).map_err(|e| e.to_string())
}
