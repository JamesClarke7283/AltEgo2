//! WHOIS over port 43, following referrals from IANA.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

use super::{Res, text};
use crate::engine::Ctx;
use crate::expr::{host, registrable};
use crate::model::Found;

async fn query(server: &str, q: &str) -> Result<String, String> {
    let work = async {
        let mut s = TcpStream::connect((server, 43)).await?;
        s.write_all(format!("{q}\r\n").as_bytes()).await?;
        let mut buf = Vec::new();
        s.take(1_000_000).read_to_end(&mut buf).await?;
        Ok::<_, std::io::Error>(String::from_utf8_lossy(&buf).into_owned())
    };
    match timeout(Duration::from_secs(15), work).await {
        Ok(Ok(t)) => Ok(t),
        Ok(Err(e)) => Err(format!("WHOIS server {server}: {e}")),
        Err(_) => Err(format!("WHOIS server {server} did not answer in time.")),
    }
}

/// Value of the first `name:` line, ignoring case.
fn field<'a>(record: &'a str, names: &[&str]) -> Option<&'a str> {
    record.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        let k = k.trim();
        (names.iter().any(|n| n.eq_ignore_ascii_case(k)) && !v.trim().is_empty()).then(|| v.trim())
    })
}

/// Referral host. It comes from the previous server's answer, so accept
/// nothing but a plain public-looking host name.
fn referral(record: &str) -> Option<String> {
    let v = field(record, &["refer", "whois", "Registrar WHOIS Server", "ReferralServer"])?;
    let v = v.trim_start_matches("whois://").trim_start_matches("rwhois://");
    let h = v.split([':', '/']).next()?.to_lowercase();
    let last = h.rsplit('.').next()?;
    (h.contains('.') && last.chars().all(|c| c.is_ascii_alphabetic()) && !matches!(last, "local" | "internal" | "lan")).then_some(h)
}

async fn record(q: &str) -> Result<String, String> {
    let mut server = "whois.iana.org".to_string();
    let mut best = String::new();
    for _ in 0..4 {
        let ask = if server == "whois.arin.net" { format!("n + {q}") } else { q.to_string() };
        match query(&server, &ask).await {
            Ok(r) => {
                let next = referral(&r).filter(|n| *n != server);
                best = r;
                match next {
                    Some(n) => server = n,
                    None => break,
                }
            }
            // Keep the registry's answer when the registrar does not reply.
            Err(e) if best.is_empty() => return Err(e),
            Err(_) => break,
        }
    }
    Ok(best)
}

pub async fn whois(ctx: &Ctx<'_>, what: &str) -> Res {
    let h = host(ctx.value());
    let q = if h.parse::<std::net::IpAddr>().is_ok() { h } else { registrable(&h) };
    let r = record(&q).await?;
    Ok(pick(&r, &q, what))
}

pub async fn text_of(ctx: &Ctx<'_>) -> Result<String, String> {
    record(&registrable(&host(ctx.value()))).await
}

fn pick(r: &str, q: &str, what: &str) -> Vec<Found> {
    let get = |names: &[&str]| field(r, names).unwrap_or_default().to_string();
    match what {
        "record" => vec![
            Found::new("WHOISRecord", q)
                .with("Registrar", get(&["Registrar", "Sponsoring Registrar"]))
                .with("Registrant", get(&["Registrant Organization", "Registrant Name", "Registrant", "OrgName", "org-name"]))
                .with("Created", get(&["Creation Date", "created", "Registered on", "RegDate"]))
                .with("Expires", get(&["Registry Expiry Date", "Registrar Registration Expiration Date", "Expiry date", "paid-till", "expires"]))
                .with("Notes", r.trim().chars().take(6000).collect::<String>()),
        ],
        "emails" => text::emails(r).into_iter().map(|e| Found::new("EmailAddress", e).with("Source", "WHOIS")).collect(),
        "phones" => {
            // WHOIS writes +1.4805058800, sometimes with an extension.
            r.lines()
                .filter_map(|l| l.split_once(':'))
                .filter(|(k, _)| k.to_lowercase().contains("phone"))
                .map(|(_, v)| v.trim().trim_start_matches("tel:"))
                .filter(|v| v.chars().filter(char::is_ascii_digit).count() >= 7)
                .map(|v| Found::new("PhoneNumber", v).with("Notes", "WHOIS"))
                .collect()
        }
        "netblock" => {
            let block = field(r, &["CIDR", "route", "inet6num"]).or(field(r, &["NetRange", "inetnum"])).unwrap_or_default();
            block
                .split(',')
                .map(|b| b.replace(' ', ""))
                .filter(|b| !b.is_empty())
                .map(|b| Found::new("Netblock", b).with("Owner", get(&["OrgName", "org-name", "descr", "owner", "netname"])).with("Country", get(&["Country"])))
                .collect()
        }
        "registrant" => {
            let mut out = Vec::new();
            let name = get(&["Registrant Name", "Registrant"]);
            let org = get(&["Registrant Organization", "OrgName", "org-name"]);
            let hidden = |s: &str| {
                let s = s.to_lowercase();
                s.is_empty() || ["redacted", "privacy", "proxy", "not disclosed", "withheld"].iter().any(|w| s.contains(w))
            };
            if !hidden(&name) && name != org {
                out.push(Found::new("Person", name).with("Notes", format!("Registrant of {q}")));
            }
            if !hidden(&org) {
                out.push(Found::new("Organization", org).with("Notes", format!("Registrant of {q}")));
            }
            out
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOMAIN: &str = "Domain Name: EXAMPLE.COM\nRegistrar: Example Registrar\nCreation Date: 1995-08-14\nRegistrant Name: REDACTED FOR PRIVACY\nRegistrant Organization: Example Org\nRegistrar Abuse Contact Email: abuse@registrar.example\nRegistrar Abuse Contact Phone: +1.4805551234\nRegistrar WHOIS Server: whois.registrar.example\n";

    #[test]
    fn reads_records() {
        assert_eq!(pick(DOMAIN, "example.com", "emails")[0].value, "abuse@registrar.example");
        assert_eq!(pick(DOMAIN, "example.com", "phones")[0].value, "+1.4805551234");
        assert_eq!(pick(DOMAIN, "example.com", "registrant")[0].value, "Example Org");
        let net = pick("inetnum:  192.0.2.0 - 192.0.2.255\nnetname: TEST\ncountry: NL\n", "192.0.2.1", "netblock");
        assert_eq!(net[0], Found::new("Netblock", "192.0.2.0-192.0.2.255").with("Owner", "TEST").with("Country", "NL"));
    }

    #[test]
    fn referrals_must_be_host_names() {
        assert_eq!(referral(DOMAIN).as_deref(), Some("whois.registrar.example"));
        for bad in ["127.0.0.1", "localhost", "router.lan", "db.internal"] {
            assert_eq!(referral(&format!("refer: {bad}")), None, "{bad}");
        }
    }
}
