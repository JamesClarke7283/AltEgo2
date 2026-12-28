//! DNS gadgets. Record lookups go through DNS over HTTPS (dns.google), so
//! they work without a resolver library; plain address lookups use the
//! system resolver, and zone transfers talk to the name servers directly.

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use futures::StreamExt;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, lookup_host};
use tokio::time::timeout;

use super::Res;
use crate::engine::{Ctx, encode, send};
use crate::expr::{host, registrable};
use crate::model::Found;

pub async fn doh(ctx: &Ctx<'_>, name: &str, kind: &str) -> Result<Vec<String>, String> {
    let url = format!("https://dns.google/resolve?name={}&type={kind}", encode(name));
    let doc = send("dns.google", ctx.client.get(url)).await?;
    let want = match kind {
        "A" => 1, "NS" => 2, "CNAME" => 5, "SOA" => 6, "PTR" => 12, "MX" => 15, "TXT" => 16, "AAAA" => 28, "SRV" => 33, "CAA" => 257, _ => 0,
    };
    let answers = doc.get("Answer").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(answers
        .iter()
        .filter(|a| a.get("type").and_then(Value::as_u64) == Some(want))
        .filter_map(|a| a.get("data")?.as_str().map(|s| s.trim().to_string()))
        .collect())
}

async fn addresses(name: &str) -> Vec<IpAddr> {
    match timeout(Duration::from_secs(6), lookup_host((name, 80u16))).await {
        Ok(Ok(it)) => it.map(|a| a.ip()).collect::<BTreeSet<_>>().into_iter().collect(),
        _ => Vec::new(),
    }
}

fn ip_found(ip: IpAddr) -> Found {
    Found::new(if ip.is_ipv4() { "IPv4Address" } else { "IPv6Address" }, ip.to_string())
}

pub async fn resolve(ctx: &Ctx<'_>) -> Res {
    Ok(addresses(&host(ctx.value())).await.into_iter().map(ip_found).collect())
}

pub async fn records(ctx: &Ctx<'_>, kind: &str) -> Res {
    let name = host(ctx.value());
    let mut out = Vec::new();
    match kind {
        "SPF" => {
            for txt in doh(ctx, &name, "TXT").await? {
                let txt = txt.trim_matches('"').replace("\" \"", "");
                if txt.to_lowercase().starts_with("v=spf1") {
                    out.extend(spf(&txt));
                }
            }
        }
        "DMARC" => {
            for txt in doh(ctx, &format!("_dmarc.{name}"), "TXT").await? {
                out.push(Found::new("Phrase", txt.trim_matches('"')).with("Source", "DMARC"));
                out.extend(super::text::emails(&txt).into_iter().map(|e| Found::new("EmailAddress", e).with("Source", "DMARC")));
            }
        }
        _ => {
            for data in doh(ctx, &name, kind).await? {
                let words: Vec<&str> = data.split_whitespace().collect();
                match (kind, words.as_slice()) {
                    ("MX", [prio, mx]) if *mx != "." => {
                        out.push(Found::new("MXRecord", *mx).with("Priority", *prio).with("Domain", &name))
                    }
                    ("NS", [ns]) => out.push(Found::new("NSRecord", *ns).with("Domain", &name)),
                    ("CNAME", [target]) => out.push(Found::new("DNSName", *target).with("Record Type", "CNAME")),
                    ("SOA", [primary, mailbox, ..]) => {
                        out.push(Found::new("NSRecord", *primary).with("Notes", "Primary name server (SOA)"));
                        // hostmaster.example.com. means hostmaster@example.com
                        if let Some((user, domain)) = mailbox.trim_end_matches('.').split_once('.') {
                            out.push(Found::new("EmailAddress", format!("{user}@{domain}")).with("Source", "SOA"));
                        }
                    }
                    ("SRV", [_, _, port, target]) => out.push(Found::new("DNSName", *target).with("Notes", format!("SRV port {port}"))),
                    ("TXT", _) => out.push(Found::new("Phrase", data.trim_matches('"')).with("Source", "DNS TXT")),
                    ("CAA", [.., issuer]) => out.push(Found::new("Phrase", issuer.trim_matches('"')).with("Source", "DNS CAA")),
                    _ => {}
                }
            }
        }
    }
    Ok(out)
}

fn spf(txt: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for term in txt.split_whitespace().skip(1) {
        let term = term.trim_start_matches(['+', '-', '~', '?']);
        let Some((k, v)) = term.split_once([':', '=']) else { continue };
        let f = match k.to_lowercase().as_str() {
            "ip4" if v.contains('/') => Found::new("Netblock", v),
            "ip4" => Found::new("IPv4Address", v),
            "ip6" if v.contains('/') => Found::new("Netblock", v),
            "ip6" => Found::new("IPv6Address", v),
            "mx" => Found::new("MXRecord", v),
            "include" | "redirect" | "a" | "exists" if !v.contains('%') => Found::new("DNSName", v),
            _ => continue,
        };
        out.push(f.with("Notes", format!("SPF {k}")));
    }
    out
}

pub async fn reverse(ctx: &Ctx<'_>) -> Res {
    let ip: IpAddr = ctx.value().parse().map_err(|_| "This is not an IP address.")?;
    let name = match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            format!("{}.{}.{}.{}.in-addr.arpa", o[3], o[2], o[1], o[0])
        }
        IpAddr::V6(v) => {
            let hex: String = v.octets().iter().map(|b| format!("{b:02x}")).collect();
            hex.chars().rev().flat_map(|c| [c, '.']).collect::<String>() + "ip6.arpa"
        }
    };
    Ok(doh(ctx, &name, "PTR").await?.into_iter().map(|n| Found::new("DNSName", n)).collect())
}

// --------------------------------------------------------- name guessing

const COMMON: &[&str] = &[
    "www", "mail", "webmail", "smtp", "pop", "imap", "mx", "mx1", "mx2", "ns", "ns1", "ns2", "ns3", "dns", "ftp", "sftp",
    "vpn", "remote", "gateway", "gw", "firewall", "proxy", "api", "app", "apps", "dev", "test", "staging", "stage", "uat",
    "demo", "beta", "prod", "admin", "portal", "intranet", "extranet", "login", "sso", "auth", "id", "accounts", "my",
    "secure", "shop", "store", "pay", "blog", "news", "forum", "community", "support", "help", "docs", "wiki", "kb",
    "status", "monitor", "grafana", "git", "gitlab", "jenkins", "ci", "jira", "confluence", "db", "sql", "mysql",
    "postgres", "redis", "elastic", "search", "cdn", "static", "assets", "img", "images", "media", "video", "files",
    "download", "upload", "backup", "cloud", "autodiscover", "autoconfig", "exchange", "owa", "lync", "sip", "voip",
    "crm", "erp", "hr", "m", "mobile", "old", "new", "web", "server", "host", "office", "calendar", "chat", "meet",
];
const SCHEMAS: &[(&str, &[&str])] = &[
    ("planets", &["mercury", "venus", "earth", "mars", "jupiter", "saturn", "uranus", "neptune", "pluto"]),
    ("greek letters", &["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "sigma", "omega"]),
    ("gods", &["zeus", "hera", "apollo", "athena", "hermes", "ares", "artemis", "poseidon", "hades", "thor", "odin", "loki"]),
    ("colours", &["red", "blue", "green", "yellow", "orange", "purple", "black", "white", "silver", "gold"]),
    ("animals", &["lion", "tiger", "bear", "wolf", "eagle", "falcon", "hawk", "shark", "panda", "fox"]),
    ("elements", &["hydrogen", "helium", "carbon", "nitrogen", "oxygen", "neon", "iron", "copper", "mercury", "titanium"]),
    ("phonetic alphabet", &["bravo", "charlie", "echo", "foxtrot", "golf", "juliet", "kilo", "lima", "oscar", "papa", "romeo", "sierra", "tango", "victor", "whiskey", "zulu"]),
];

/// Resolve many names at once; keep those that exist.
async fn existing(names: Vec<String>) -> Vec<(String, Vec<IpAddr>)> {
    futures::stream::iter(names.into_iter().map(|n| async move {
        let ips = addresses(&n).await;
        (n, ips)
    }))
    .buffered(32)
    .filter(|(_, ips)| std::future::ready(!ips.is_empty()))
    .collect()
    .await
}

fn dns_found(name: String, ips: &[IpAddr], note: &str) -> Found {
    let list = ips.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
    Found::new("DNSName", name).with("Value", list).with("Notes", note)
}

/// Addresses a wildcard record answers with, so guesses that only hit the
/// wildcard can be dropped.
async fn wildcard(domain: &str) -> Vec<IpAddr> {
    addresses(&format!("altego-no-such-name-7f3a.{domain}")).await
}

pub async fn brute(ctx: &Ctx<'_>, which: &str) -> Res {
    let domain = host(ctx.value());
    let wild = wildcard(&domain).await;
    let words: Vec<(&str, &str)> = if which == "schema" {
        SCHEMAS.iter().flat_map(|(s, w)| w.iter().map(move |w| (*w, *s))).collect()
    } else {
        COMMON.iter().map(|w| (*w, "")).collect()
    };
    let hits = existing(words.iter().map(|(w, _)| format!("{w}.{domain}")).collect()).await;
    Ok(hits
        .into_iter()
        .filter(|(_, ips)| wild.is_empty() || ips != &wild)
        .map(|(n, ips)| {
            let first = n.split('.').next().unwrap_or_default();
            let schema = words.iter().find(|(w, _)| *w == first).map_or("", |(_, s)| *s);
            dns_found(n.clone(), &ips, schema)
        })
        .collect())
}

/// web1.example.com → web0…web20
pub async fn enumerate(ctx: &Ctx<'_>) -> Res {
    let name = host(ctx.value());
    let (label, rest) = name.split_once('.').ok_or("This is not a full host name.")?;
    let start = label.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (stem, digits) = label.split_at(start);
    let n: u32 = if digits.is_empty() { 0 } else { digits.parse().map_err(|_| "The number in this name is too large.")? };
    let width = digits.len();
    let names = (n.saturating_sub(10)..=n + 20).map(|i| format!("{stem}{i:0width$}.{rest}")).collect();
    Ok(existing(names).await.into_iter().map(|(n, ips)| dns_found(n, &ips, "")).collect())
}

pub async fn dyndns(ctx: &Ctx<'_>) -> Res {
    const ZONES: &[&str] = &[
        "dyndns.org", "duckdns.org", "ddns.net", "hopto.org", "zapto.org", "sytes.net", "servegame.com", "myftp.org",
        "no-ip.org", "no-ip.biz", "dynu.net", "freeddns.org", "mooo.com", "chickenkiller.com", "homeip.net", "dnsalias.com",
        "synology.me", "myqnapcloud.com", "selfip.com", "gotdns.com",
    ];
    let user: String = ctx.value().trim_start_matches('@').chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    if user.is_empty() {
        return Err("This alias cannot be a host name.".into());
    }
    let mut names = Vec::new();
    for z in ZONES {
        if wildcard(z).await.is_empty() {
            names.push(format!("{user}.{z}"));
        }
    }
    Ok(existing(names).await.into_iter().map(|(n, ips)| dns_found(n, &ips, "Dynamic DNS")).collect())
}

pub async fn quick_site(ctx: &Ctx<'_>) -> Res {
    let d = host(ctx.value());
    let hits = existing(vec![format!("www.{d}"), d]).await;
    Ok(hits.into_iter().map(|(n, _)| Found::new("Website", n.clone()).with("URL", format!("https://{n}/"))).collect())
}

pub async fn web_ports(ctx: &Ctx<'_>) -> Res {
    let h = host(ctx.value());
    let mut out = Vec::new();
    for (port, scheme) in [(443u16, "https"), (80, "http"), (8443, "https"), (8080, "http"), (8000, "http"), (8888, "http")] {
        if matches!(timeout(Duration::from_secs(4), TcpStream::connect((h.as_str(), port))).await, Ok(Ok(_))) {
            let shown = if matches!(port, 80 | 443) { h.clone() } else { format!("{h}:{port}") };
            out.push(Found::new("Website", shown.clone()).with("URL", format!("{scheme}://{shown}/")).with("Status", format!("Port {port} open")));
        }
    }
    Ok(out)
}

// ------------------------------------------------------------ lookalikes

pub async fn twist(ctx: &Ctx<'_>) -> Res {
    let domain = registrable(&host(ctx.value()));
    let names: Vec<String> = permutations(&domain).into_iter().take(1500).collect();
    Ok(existing(names)
        .await
        .into_iter()
        .map(|(n, ips)| {
            let list = ips.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
            Found::new("Domain", n).with("Notes", format!("Looks like {domain}; resolves to {list}"))
        })
        .collect())
}

fn permutations(domain: &str) -> BTreeSet<String> {
    let Some((name, tld)) = domain.split_once('.') else { return BTreeSet::new() };
    let c: Vec<char> = name.chars().collect();
    let join = |v: &[char]| v.iter().collect::<String>();
    let mut out = BTreeSet::new();
    const NEAR: &[(char, &str)] = &[
        ('a', "qsz"), ('b', "vgn"), ('c', "xvd"), ('d', "sfe"), ('e', "wr3"), ('f', "dgr"), ('g', "fht"), ('h', "gjy"),
        ('i', "uo1l"), ('j', "hku"), ('k', "jli"), ('l', "k1io"), ('m', "n"), ('n', "bm"), ('o', "ip0"), ('p', "o"),
        ('q', "wa"), ('r', "et"), ('s', "adz5"), ('t', "ry"), ('u', "yiv"), ('v', "cbu"), ('w', "qe"), ('x', "zc"),
        ('y', "tu"), ('z', "xs2"), ('0', "o"), ('1', "li"), ('5', "s"),
    ];
    for i in 0..c.len() {
        let (mut omit, mut double) = (c.clone(), c.clone());
        omit.remove(i);
        double.insert(i, c[i]);
        out.insert(join(&omit));
        out.insert(join(&double));
        if i + 1 < c.len() {
            let mut swap = c.clone();
            swap.swap(i, i + 1);
            out.insert(join(&swap));
            let mut hyphen = c.clone();
            hyphen.insert(i + 1, '-');
            out.insert(join(&hyphen));
        }
        for near in NEAR.iter().filter(|(k, _)| *k == c[i]).flat_map(|(_, n)| n.chars()) {
            let (mut replace, mut insert) = (c.clone(), c.clone());
            replace[i] = near;
            insert.insert(i, near);
            out.insert(join(&replace));
            out.insert(join(&insert));
        }
    }
    for (from, to) in [("m", "rn"), ("rn", "m"), ("w", "vv"), ("d", "cl"), ("l", "1"), ("o", "0")] {
        if name.contains(from) {
            out.insert(name.replacen(from, to, 1));
        }
    }
    for extra in ["login", "secure", "online", "support", "shop", "app"] {
        out.insert(format!("{name}-{extra}"));
        out.insert(format!("{name}{extra}"));
    }
    let mut full: BTreeSet<String> = out
        .into_iter()
        .filter(|n| !n.is_empty() && n != name && !n.starts_with('-') && !n.ends_with('-'))
        .map(|n| format!("{n}.{tld}"))
        .collect();
    for t in ["com", "net", "org", "co", "io", "info", "biz", "app", "dev", "online", "site", "xyz", "shop", "us", "uk", "de", "eu"] {
        if t != tld {
            full.insert(format!("{name}.{t}"));
        }
    }
    full
}

// --------------------------------------------------------- zone transfer

pub async fn zone_transfer(ctx: &Ctx<'_>) -> Res {
    let domain = host(ctx.value());
    let servers = doh(ctx, &domain, "NS").await?;
    if servers.is_empty() {
        return Err("No name servers found for this domain.".into());
    }
    let mut out = Vec::new();
    for ns in &servers {
        for ip in addresses(ns.trim_end_matches('.')).await.into_iter().take(1) {
            if let Ok(Ok(names)) = timeout(Duration::from_secs(20), axfr(SocketAddr::new(ip, 53), &domain)).await {
                out.extend(names.into_iter().map(|(n, t)| Found::new("DNSName", n).with("Record Type", t).with("Notes", format!("Zone transfer from {ns}"))));
            }
        }
    }
    if out.is_empty() {
        return Err(format!("All {} name servers refused the transfer, which is the normal, safe setup.", servers.len()));
    }
    Ok(out)
}

async fn axfr(server: SocketAddr, domain: &str) -> Result<Vec<(String, &'static str)>, String> {
    let mut msg = vec![0x41, 0x45, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in domain.split('.') {
        let len = u8::try_from(label.len()).ok().filter(|l| *l < 64).ok_or("bad name")?;
        msg.push(len);
        msg.extend_from_slice(label.as_bytes());
    }
    msg.extend_from_slice(&[0, 0, 252, 0, 1]); // root, AXFR, IN
    let mut s = TcpStream::connect(server).await.map_err(|e| e.to_string())?;
    s.write_all(&(msg.len() as u16).to_be_bytes()).await.map_err(|e| e.to_string())?;
    s.write_all(&msg).await.map_err(|e| e.to_string())?;

    let (mut names, mut soas) = (Vec::new(), 0);
    // The zone starts and ends with its SOA record.
    while soas < 2 && names.len() < 100_000 {
        let mut len = [0u8; 2];
        if s.read_exact(&mut len).await.is_err() {
            break;
        }
        let mut buf = vec![0u8; u16::from_be_bytes(len) as usize];
        s.read_exact(&mut buf).await.map_err(|e| e.to_string())?;
        soas += parse_answers(&buf, &mut names).ok_or("bad answer")?;
    }
    Ok(names)
}

/// Collect owner names from one DNS message; returns how many SOAs it had.
/// `None` on an error code or malformed data.
fn parse_answers(b: &[u8], names: &mut Vec<(String, &'static str)>) -> Option<usize> {
    let u16_at = |i: usize| Some(u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]));
    if b.get(3)? & 0x0f != 0 {
        return None;
    }
    let (questions, answers) = (u16_at(4)?, u16_at(6)?);
    if answers == 0 {
        return None;
    }
    let mut pos = 12;
    for _ in 0..questions {
        pos = read_name(b, pos)?.1 + 4;
    }
    let mut soas = 0;
    for _ in 0..answers {
        let (name, next) = read_name(b, pos)?;
        let kind = match u16_at(next)? {
            1 => "A", 2 => "NS", 5 => "CNAME", 6 => "SOA", 12 => "PTR", 15 => "MX", 16 => "TXT", 28 => "AAAA", 33 => "SRV", _ => "other",
        };
        soas += usize::from(kind == "SOA");
        names.push((name, kind));
        pos = next + 10 + u16_at(next + 8)? as usize;
    }
    Some(soas)
}

/// Read a possibly compressed name. Returns it and the offset after it.
fn read_name(b: &[u8], mut pos: usize) -> Option<(String, usize)> {
    let (mut labels, mut end, mut jumps) = (Vec::new(), None, 0);
    loop {
        let len = *b.get(pos)? as usize;
        if len == 0 {
            return Some((labels.join("."), end.unwrap_or(pos + 1)));
        }
        if len & 0xc0 == 0xc0 {
            jumps += 1;
            if jumps > 32 {
                return None;
            }
            end.get_or_insert(pos + 2);
            pos = (len & 0x3f) << 8 | *b.get(pos + 1)? as usize;
        } else {
            labels.push(String::from_utf8_lossy(b.get(pos + 1..pos + 1 + len)?).into_owned());
            pos += 1 + len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spf_terms() {
        let f = spf("v=spf1 ip4:192.0.2.0/24 ip4:192.0.2.9 include:_spf.example.com a mx:mail.example.com ~all");
        let got: Vec<_> = f.iter().map(|f| (f.entity.as_str(), f.value.as_str())).collect();
        assert_eq!(got, [("Netblock", "192.0.2.0/24"), ("IPv4Address", "192.0.2.9"), ("DNSName", "_spf.example.com"), ("MXRecord", "mail.example.com")]);
    }

    #[test]
    fn dns_message_with_compression() {
        // One question (a.b), one A answer whose name points back at it.
        let mut m = vec![0, 0, 0x84, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, b'a', 1, b'b', 0, 0, 252, 0, 1];
        m.extend([0xc0, 12, 0, 1, 0, 1, 0, 0, 0, 9, 0, 4, 1, 2, 3, 4]);
        let mut names = Vec::new();
        assert_eq!(parse_answers(&m, &mut names), Some(0));
        assert_eq!(names, [("a.b".to_string(), "A")]);
        // A name that points at itself must not loop forever.
        assert!(read_name(&[0xc0, 0], 0).is_none());
    }

    #[test]
    fn lookalikes() {
        let p = permutations("example.com");
        for want in ["exmple.com", "examplle.com", "exmaple.com", "exarnple.com", "example.net", "ex-ample.com"] {
            assert!(p.contains(want), "{want}");
        }
        assert!(!p.contains("example.com"));
    }
}
