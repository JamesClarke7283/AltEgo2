//! Team Cymru's free DNS service: which network announces an address, and
//! whether a file hash is known malware. Answers are `a | b | c` text records.

use std::net::IpAddr;

use super::{Res, dns::doh};
use crate::engine::Ctx;
use crate::expr::apply_filter;
use crate::model::{Found, SELF};

async fn rows(ctx: &Ctx<'_>, name: &str) -> Result<Vec<Vec<String>>, String> {
    let split = |t: String| t.trim_matches('"').split('|').map(|p| p.trim().to_string()).collect();
    Ok(doh(ctx, name, "TXT").await?.into_iter().map(split).collect())
}

fn reversed(ip: IpAddr) -> (String, &'static str) {
    match ip {
        IpAddr::V4(v) => {
            let [a, b, c, d] = v.octets();
            (format!("{d}.{c}.{b}.{a}"), "origin")
        }
        IpAddr::V6(v) => {
            let hex: String = v.octets().iter().map(|b| format!("{b:02x}")).collect();
            (hex.chars().rev().map(String::from).collect::<Vec<_>>().join("."), "origin6")
        }
    }
}

pub async fn run(ctx: &Ctx<'_>, what: &str) -> Res {
    match what {
        "hash" => hash(ctx).await,
        "as" => autonomous_system(ctx).await,
        _ => address(ctx, what).await,
    }
}

async fn address(ctx: &Ctx<'_>, what: &str) -> Res {
    let ip: IpAddr = ctx.value().parse().map_err(|_| "This is not an IP address.")?;
    let (name, zone) = reversed(ip);
    let peers = what == "peers";
    if peers && ip.is_ipv6() {
        return Err("Upstream networks are only available for IPv4 addresses.".into());
    }
    let zone = if peers { "peer" } else { zone };
    let mut out = Vec::new();
    for row in rows(ctx, &format!("{name}.{zone}.asn.cymru.com")).await? {
        let [asns, prefix, country, registry, date] = &row[..] else { continue };
        // One prefix can be announced by several networks.
        for asn in asns.split_whitespace() {
            let owner = rows(ctx, &format!("AS{asn}.asn.cymru.com")).await?;
            let owner = owner.first().and_then(|r| r.get(4)).cloned().unwrap_or_default();
            out.push(Found::new("AS", format!("AS{asn}")).with("Owner", owner).with("Notes", if peers { "Upstream network" } else { "Announces this address" }));
        }
        if !peers {
            out.push(Found::new("Netblock", prefix).with("Country", country).with("Registry", registry).with("Allocated", date));
        }
    }
    Ok(out)
}

async fn autonomous_system(ctx: &Ctx<'_>) -> Res {
    let number = apply_filter("digits", ctx.value());
    if number.is_empty() {
        return Err("This node has no AS number.".into());
    }
    let mut out = Vec::new();
    for row in rows(ctx, &format!("AS{number}.asn.cymru.com")).await? {
        let [_, country, registry, date, owner] = &row[..] else { continue };
        let details = Found::new(SELF, ctx.value()).with("Owner", owner).with("Country", country).with("Registry", registry).with("Allocated", date);
        out.push(details);
        out.push(Found::new("Organization", owner).with("Country", country));
    }
    Ok(out)
}

async fn hash(ctx: &Ctx<'_>) -> Res {
    let hash = ctx.value().to_lowercase();
    if !matches!(hash.len(), 32 | 40 | 64) || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("This needs an MD5, SHA-1 or SHA-256 hash.".into());
    }
    let found = rows(ctx, &format!("{hash}.malware.hash.cymru.com")).await?;
    Ok(found.iter().filter_map(|r| hash_row(r.first()?)).collect())
}

/// `1798400666 100`: when it was last seen, and how many scanners flag it.
fn hash_row(text: &str) -> Option<Found> {
    let (seen, percent) = text.split_once(' ')?;
    Some(Found::new(SELF, "Known malware").with("Known Malware", "yes").with("Last Seen", apply_filter("date", seen)).with("Detection Rate", format!("{percent}%")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_rows() {
        assert_eq!(reversed("192.0.2.1".parse().unwrap()), ("1.2.0.192".into(), "origin"));
        let (name, zone) = reversed("2001:db8::1".parse().unwrap());
        assert!(name.starts_with("1.0.0.0.") && name.ends_with("8.b.d.0.1.0.0.2") && zone == "origin6");
        let f = hash_row("1700000000 63").unwrap();
        assert_eq!(f.properties[1..], [("Last Seen".into(), "2023-11-14 22:13:20".into()), ("Detection Rate".into(), "63%".into())]);
    }
}
