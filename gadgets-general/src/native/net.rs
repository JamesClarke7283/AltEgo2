//! Netblock arithmetic. No network access.

use std::net::Ipv4Addr;

use super::Res;
use crate::engine::Ctx;
use crate::model::Found;

/// First and last address of `a.b.c.d/n`, `a.b.c.d-e.f.g.h` or one address.
pub fn range(v: &str) -> Option<(u32, u32)> {
    let ip = |s: &str| s.trim().parse::<Ipv4Addr>().ok().map(u32::from);
    if let Some((net, len)) = v.split_once('/') {
        let len: u32 = len.trim().parse().ok().filter(|l| *l <= 32)?;
        let mask = if len == 0 { 0 } else { u32::MAX << (32 - len) };
        let first = ip(net)? & mask;
        return Some((first, first | !mask));
    }
    match v.split_once('-') {
        Some((a, b)) => Some((ip(a)?, ip(b)?)).filter(|(a, b)| a <= b),
        None => ip(v).map(|a| (a, a)),
    }
}

pub fn run(ctx: &Ctx<'_>, what: &str) -> Res {
    let v = ctx.value();
    let (first, last) = range(v).ok_or("This is not an IPv4 address or netblock.")?;
    let show = |n: u32| Ipv4Addr::from(n).to_string();
    Ok(match what {
        // The /24 around an address.
        "natural" => vec![Found::new("Netblock", format!("{}/24", show(first & 0xffff_ff00)))],
        "addresses" => (first..=last).take(ctx.limit() + 1).map(|n| Found::new("IPv4Address", show(n))).collect(),
        "split" => split(first, last).into_iter().map(|c| Found::new("Netblock", c)).collect(),
        "bounds" => vec![
            Found::new("IPv4Address", show(first)).with("Notes", format!("First address of {v}")),
            Found::new("IPv4Address", show(last)).with("Notes", format!("Last address of {v}")),
        ],
        _ => Vec::new(),
    })
}

/// Cut into /24s, or into quarters when it is a /24 or smaller.
fn split(first: u32, last: u32) -> Vec<String> {
    let size = u64::from(last - first) + 1;
    let part = if size > 256 { 256 } else { (size / 4).max(1) };
    let len = 32 - part.ilog2();
    (u64::from(first)..=u64::from(last))
        .step_by(part as usize)
        .take(512)
        .map(|n| format!("{}/{len}", Ipv4Addr::from(n as u32)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_and_splits() {
        assert_eq!(range("10.0.0.7/30"), Some((0x0a000004, 0x0a000007)));
        assert_eq!(range("10.0.0.1-10.0.0.3"), Some((0x0a000001, 0x0a000003)));
        assert_eq!(range("0.0.0.0/0"), Some((0, u32::MAX)));
        assert_eq!(range("10.0.0.0/33"), None);
        assert_eq!(split(0x0a000000, 0x0a0000ff), ["10.0.0.0/26", "10.0.0.64/26", "10.0.0.128/26", "10.0.0.192/26"]);
        assert_eq!(split(0x0a000000, 0x0a0001ff), ["10.0.0.0/24", "10.0.1.0/24"]);
        assert_eq!(split(0, u32::MAX).len(), 512);
    }
}
