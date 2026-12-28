//! Evaluator for the request and output syntax described in `model`.

use std::borrow::Cow;

use base64::Engine as _;
use serde_json::Value;

use crate::model::Found;

// ---------------------------------------------------------------- filters

pub fn apply_filter(filter: &str, v: &str) -> String {
    match filter {
        "raw" => v.to_string(),
        "lower" => v.to_lowercase(),
        "upper" => v.to_uppercase(),
        "digits" => v.chars().filter(char::is_ascii_digit).collect(),
        "host" => host(v),
        "domain" => registrable(&host(v)),
        // Label left of the public suffix: `example` in `www.example.co.uk`.
        "sld" => registrable(&host(v)).split('.').next().unwrap_or_default().into(),
        "user" => v.split('@').next().unwrap_or(v).into(),
        "handle" => handle(v),
        "first" => v.split_whitespace().next().unwrap_or_default().into(),
        "last" => v.split_whitespace().last().unwrap_or_default().into(),
        "tail" => v.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or(v).into(),
        "net" => v.split('/').next().unwrap_or(v).into(),
        "plen" => v.split('/').nth(1).unwrap_or("32").into(),
        "md5" => crate::engine::md5_hex(v.trim().to_lowercase().as_bytes()),
        "b64url" => base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(v),
        // Page titles as they appear in wiki links.
        "wiki" => v.replace(' ', "_"),
        "b64" => base64::engine::general_purpose::STANDARD.encode(v),
        "q_ip" => format!("ip=\"{}\"", v.replace('"', "")),
        "q_domain" => format!("domain=\"{}\"", v.replace('"', "")),
        "date" => date(v),
        // Product name in a CPE, or the text itself.
        "cpe_product" => match v.strip_prefix("cpe:2.3:").or(v.strip_prefix("cpe:/")) {
            Some(rest) => rest.split(':').nth(2).unwrap_or(v).into(),
            None => v.replace(' ', "_"),
        },
        // Which digest a hash is, going by its length.
        "hashtype" => match v.trim().len() {
            32 => "md5",
            40 => "sha1",
            _ => "sha256",
        }
        .into(),
        "prev" => step_number(v, -1),
        "next" => step_number(v, 1),
        "coin" => coin(v).0.into(),
        "chain" => coin(v).1.into(),
        "tatum" => if coin(v).0 == "BCH" { "bcash" } else { coin(v).1 }.into(),
        "phrase" => format!("\"{}\"", v.replace('"', "")),
        _ => {
            debug_assert!(false, "unknown filter {filter}");
            v.to_string()
        }
    }
}

pub const FILTERS: &[&str] = &[
    "raw", "lower", "upper", "digits", "host", "domain", "sld", "user", "handle", "first", "last",
    "tail", "net", "plen", "md5", "b64url", "wiki", "b64", "q_ip",
    "q_domain", "date", "cpe_product", "hashtype", "prev", "next", "coin", "chain", "tatum", "phrase",
];

fn step_number(v: &str, by: i64) -> String {
    v.trim().parse::<i64>().map_or_else(|_| v.to_string(), |n| (n + by).max(0).to_string())
}

/// Entity prefix and public chain name of a cryptocurrency entity type.
fn coin(entity: &str) -> (&'static str, &'static str) {
    [("BCH", "bitcoin-cash"), ("Dogecoin", "dogecoin"), ("ETH", "ethereum"), ("LTC", "litecoin")]
        .into_iter()
        .find(|(p, _)| entity.starts_with(p))
        .unwrap_or(("BTC", "bitcoin"))
}

/// Host name of a URL, e-mail address or bare host.
pub fn host(v: &str) -> String {
    let v = v.trim();
    let v = v.split_once("://").map_or(v, |(_, r)| r);
    let v = v.split(['/', '?', '#']).next().unwrap_or(v);
    let v = v.rsplit('@').next().unwrap_or(v);
    // Keep IPv6 literals whole; otherwise drop a port.
    let v = if v.matches(':').count() == 1 { v.split(':').next().unwrap_or(v) } else { v };
    v.trim_matches(['[', ']']).trim_end_matches('.').to_lowercase()
}

/// Two-level public suffixes common enough to matter. A full suffix list
/// would be 200 KB for little gain here.
const SECOND_LEVEL: &[&str] = &["co", "com", "net", "org", "gov", "edu", "ac", "gob", "or", "ne", "go", "mil", "nom"];

pub fn registrable(host: &str) -> String {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host.to_string();
    }
    let labels: Vec<&str> = host.split('.').filter(|l| !l.is_empty()).collect();
    let n = labels.len();
    let take = if n >= 3 && labels[n - 1].len() == 2 && SECOND_LEVEL.contains(&labels[n - 2]) { 3 } else { 2 };
    labels[n.saturating_sub(take)..].join(".")
}

/// User name from `@name`, `name` or a profile URL.
pub fn handle(v: &str) -> String {
    let v = v.trim();
    let v = match v.split_once("://") {
        Some((_, rest)) => {
            let path = rest.split(['?', '#']).next().unwrap_or(rest);
            path.split('/')
                .skip(1)
                .filter(|s| !s.is_empty() && !matches!(*s, "in" | "u" | "user" | "users" | "people" | "profile" | "c" | "channel" | "add" | "company"))
                .next()
                .unwrap_or_default()
        }
        None => v,
    };
    v.trim_start_matches('@').to_string()
}

/// Unix seconds or milliseconds to `YYYY-MM-DD HH:MM:SS` UTC. Anything else
/// passes through unchanged.
fn date(v: &str) -> String {
    let Ok(mut n) = v.parse::<f64>().map(|f| f as i64) else { return v.to_string() };
    if n > 100_000_000_000 {
        n /= 1000;
    }
    if n <= 0 {
        return v.to_string();
    }
    let (days, secs) = (n.div_euclid(86_400), n.rem_euclid(86_400));
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

// ------------------------------------------------------------ JSON paths

#[derive(Debug, PartialEq)]
enum Seg<'a> {
    Key(&'a str),
    Each,
    Keys,
    Index(usize),
    Where(&'a str, &'a str),
}

fn parse_path(path: &str) -> Result<Vec<Seg<'_>>, String> {
    let mut out = Vec::new();
    for part in path.trim().split('.') {
        let mut rest = part;
        let end = rest.find(['[', '{']).unwrap_or(rest.len());
        if end > 0 {
            out.push(Seg::Key(&rest[..end]));
        }
        rest = &rest[end..];
        while !rest.is_empty() {
            if let Some(r) = rest.strip_prefix("{}") {
                out.push(Seg::Keys);
                rest = r;
                continue;
            }
            let close = rest.find(']').filter(|_| rest.starts_with('[')).ok_or_else(|| format!("bad path {path:?}"))?;
            let inner = &rest[1..close];
            out.push(if inner.is_empty() {
                Seg::Each
            } else if let Ok(i) = inner.parse() {
                Seg::Index(i)
            } else if let Some((k, v)) = inner.split_once('=') {
                Seg::Where(k, v)
            } else {
                return Err(format!("bad selector [{inner}] in {path:?}"));
            });
            rest = &rest[close + 1..];
        }
    }
    Ok(out)
}

fn select<'v>(root: &Cow<'v, Value>, path: &str) -> Vec<Cow<'v, Value>> {
    if path.trim() == "." {
        return vec![root.clone()];
    }
    let segs = parse_path(path).unwrap_or_default();
    let mut cur = vec![root.clone()];
    for seg in &segs {
        let mut next = Vec::new();
        for v in &cur {
            step(v, seg, &mut next);
        }
        cur = next;
    }
    cur
}

fn step<'v>(v: &Cow<'v, Value>, seg: &Seg, out: &mut Vec<Cow<'v, Value>>) {
    if *seg == Seg::Keys {
        if let Some(o) = v.as_object() {
            out.extend(o.keys().map(|k| Cow::Owned(Value::String(k.clone()))));
        }
        return;
    }
    // Children borrow from the document when possible.
    match v {
        Cow::Borrowed(b) => out.extend(children(b, seg).into_iter().map(Cow::Borrowed)),
        Cow::Owned(o) => out.extend(children(o, seg).into_iter().cloned().map(Cow::Owned)),
    }
}

fn children<'a>(x: &'a Value, seg: &Seg) -> Vec<&'a Value> {
    match seg {
        Seg::Key(k) => x.get(k).into_iter().collect(),
        Seg::Index(i) => x.get(i).into_iter().collect(),
        Seg::Each => each(x),
        Seg::Where(k, want) => filter(x, k, want),
        Seg::Keys => Vec::new(),
    }
}

fn each(x: &Value) -> Vec<&Value> {
    match x {
        Value::Array(a) => a.iter().collect(),
        Value::Object(o) => o.values().collect(),
        _ => Vec::new(),
    }
}
fn filter<'a>(x: &'a Value, k: &str, want: &str) -> Vec<&'a Value> {
    // On an object that has the field, test the object itself.
    let candidates = if x.get(k).is_some() { vec![x] } else { each(x) };
    candidates.into_iter().filter(|e| e.get(k).is_some_and(|v| texts(v).iter().any(|t| t == want))).collect()
}

/// Scalar text of a value; arrays give one entry per element.
fn texts(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.trim().to_string()],
        Value::Number(n) => vec![n.to_string()],
        Value::Bool(b) => vec![if *b { "yes".into() } else { "no".into() }],
        Value::Array(a) => a.iter().filter(|x| !x.is_array()).flat_map(texts).collect(),
        _ => Vec::new(),
    }
}

/// Evaluate a path or quoted template, with an optional trailing ` ~filter`.
fn eval(root: &Cow<Value>, expr: &str) -> Vec<String> {
    let (expr, filters) = match expr.split_once(" ~") {
        Some((e, f)) => (e.trim(), f.split('|').map(str::trim).collect()),
        None => (expr.trim(), Vec::new()),
    };
    let raw = match expr.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
        Some(template) => fill_template(root, template).into_iter().collect(),
        None => select(root, expr).iter().flat_map(|v| texts(v)).collect::<Vec<_>>(),
    };
    raw.into_iter()
        .map(|s| filters.iter().fold(s, |s, f| apply_filter(f, &s)))
        .filter(|s| !s.is_empty())
        .collect()
}

/// Text that is the same whatever the service answers.
fn is_fixed(expr: &str) -> bool {
    !expr.contains('{')
}

/// `None` when it has placeholders and none had a value.
fn fill_template(root: &Cow<Value>, template: &str) -> Option<String> {
    let (mut out, mut rest, mut any) = (String::new(), template, false);
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let close = rest[open..].find('}')? + open;
        if let Some(v) = select(root, &rest[open + 1..close]).iter().flat_map(|v| texts(v)).next() {
            any |= !v.is_empty();
            out.push_str(&v);
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    (any || is_fixed(template)).then(|| out.split_whitespace().collect::<Vec<_>>().join(" "))
}

// ----------------------------------------------------------- output rules

#[derive(Debug)]
pub struct Rule<'a> {
    base: Option<&'a str>,
    value: &'a str,
    pub entity: &'a str,
    pub props: Vec<(&'a str, &'a str)>,
}

pub fn parse_rules(output: &str) -> Result<Vec<Rule<'_>>, String> {
    output
        .split(" ; ")
        .map(|r| {
            let mut parts = r.split(" | ");
            let head = parts.next().unwrap_or_default();
            let (lhs, entity) = head.rsplit_once("->").ok_or_else(|| format!("no -> in {r:?}"))?;
            let (base, value) = match lhs.split_once(" : ") {
                Some((b, v)) => (Some(b.trim()), v.trim()),
                None => (None, lhs.trim()),
            };
            let props = parts
                .map(|p| p.split_once('=').map(|(k, v)| (k.trim(), v.trim())).ok_or_else(|| format!("no = in {p:?}")))
                .collect::<Result<Vec<_>, _>>()?;
            for e in base.into_iter().chain([value]).chain(props.iter().map(|p| p.1)) {
                check(e)?;
            }
            Ok(Rule { base, value, entity: entity.trim(), props })
        })
        .collect()
}

fn check(expr: &str) -> Result<(), String> {
    let (e, f) = expr.split_once(" ~").unwrap_or((expr, ""));
    for f in f.split('|').filter(|f| !f.is_empty()) {
        if !FILTERS.contains(&f.trim()) {
            return Err(format!("unknown filter {f}"));
        }
    }
    let e = e.trim();
    if let Some(t) = e.strip_prefix('\'') {
        let t = t.strip_suffix('\'').ok_or_else(|| format!("unclosed quote in {expr:?}"))?;
        if t.matches('{').count() != t.matches('}').count() {
            return Err(format!("unbalanced braces in {expr:?}"));
        }
        return Ok(());
    }
    if e.is_empty() {
        return Err("empty expression".into());
    }
    parse_path(e).map(|_| ())
}

pub fn extract(doc: &Value, output: &str) -> Result<Vec<Found>, String> {
    let mut found = Vec::new();
    for rule in parse_rules(output)? {
        let root = Cow::Borrowed(doc);
        let scopes = match rule.base {
            Some(b) => select(&root, b),
            None => vec![root],
        };
        for scope in &scopes {
            let props: Vec<(String, String)> = rule
                .props
                .iter()
                .map(|(k, e)| (k.to_string(), eval(scope, e).join(", ")))
                .filter(|(_, v)| !v.is_empty())
                .collect();
            // A fixed label such as the source's name is not a finding.
            let bare = !rule.props.iter().any(|(k, e)| !(e.starts_with('\'') && is_fixed(e)) && props.iter().any(|p| p.0 == *k));
            for value in eval(scope, rule.value) {
                // An annotation without details says nothing.
                if rule.entity == crate::model::SELF && bare {
                    continue;
                }
                found.push(Found { entity: rule.entity.into(), value, properties: props.clone(), bare });
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn paths_bases_and_templates() {
        let doc = json!({
            "data": [
                {"id": "a.example", "t": "A", "attr": {"n": 1, "tags": ["x", "y"]}},
                {"id": "b.example", "t": "MX", "attr": {"n": 2, "tags": []}},
            ],
            "ports": {"80": {}, "443": {}},
        });
        let got = extract(&doc, "data[] : id -> DNSName | Tags=attr.tags | N=attr.n ; ports{} -> Port ; data[t=MX].id -> MXRecord").unwrap();
        assert_eq!(got[0], Found::new("DNSName", "a.example").with("Tags", "x, y").with("N", "1"));
        assert_eq!(got[1], Found::new("DNSName", "b.example").with("N", "2"));
        assert_eq!(got.iter().filter(|f| f.entity == "Port").count(), 2);
        assert_eq!(got.last().unwrap().value, "b.example");
        let t = extract(&doc, "data[] : 'https://h/{id}' -> URL").unwrap();
        assert_eq!(t[0].value, "https://h/a.example");
        // Fixed labels are kept, but do not count as something found.
        let t = extract(&doc, "data[] : id -> DNSName | Source='Here' ; data[] : 'x' -> @self | Source='Here' ; data[0] : 'x' -> @self | T=t").unwrap();
        assert_eq!(t.len(), 3);
        assert!(t[0].bare && t[0].properties == [("Source".to_string(), "Here".to_string())]);
        assert_eq!((t[2].entity.as_str(), t[2].value.as_str(), t[2].bare), ("@self", "x", false));
        // No data, no result.
        assert!(extract(&json!({}), "data[] : 'https://h/{id}' -> URL ; '{a} {b}' -> Person").unwrap().is_empty());
    }

    #[test]
    fn filters() {
        assert_eq!(apply_filter("domain", "https://www.shop.example.co.uk:8080/x"), "example.co.uk");
        assert_eq!(apply_filter("domain", "bob@mail.example.com"), "example.com");
        assert_eq!(apply_filter("sld", "www.example.com"), "example");
        assert_eq!(apply_filter("domain", "10.1.2.3"), "10.1.2.3");
        assert_eq!(apply_filter("host", "[2001:db8::1]"), "2001:db8::1");
        assert_eq!(apply_filter("handle", "https://www.linkedin.com/in/some-one/?x=1"), "some-one");
        assert_eq!(apply_filter("handle", "@someone"), "someone");
        assert_eq!(apply_filter("date", "1700000000"), "2023-11-14 22:13:20");
        assert_eq!(apply_filter("date", "1700000000000"), "2023-11-14 22:13:20");
        assert_eq!(apply_filter("date", "2020-01-01"), "2020-01-01");
        assert_eq!(apply_filter("plen", "10.0.0.0/8"), "8");
        assert_eq!(apply_filter("cpe_product", "cpe:2.3:a:apache:log4j:2.14.1:*"), "log4j");
        assert_eq!(apply_filter("cpe_product", "cpe:/a:apache:http_server:2.4.7"), "http_server");
        assert_eq!(apply_filter("chain", "BCHAddress"), "bitcoin-cash");
        assert_eq!(apply_filter("next", "99"), "100");
        assert_eq!(apply_filter("hashtype", "d41d8cd98f00b204e9800998ecf8427e"), "md5");
    }
}
