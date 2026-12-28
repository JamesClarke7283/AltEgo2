//! Pulling identifiers out of text, and small local conversions.

use std::sync::LazyLock;

use regex::Regex;

use super::Res;
use crate::engine::Ctx;
use crate::expr::{host, registrable};
use crate::model::Found;

macro_rules! patterns {
    ($($name:ident = $re:literal;)*) => {
        $(static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($re).expect("valid pattern"));)*
        #[cfg(test)]
        fn compile_all() { $(LazyLock::force(&$name);)* }
    };
}

patterns! {
    EMAIL = r"(?i)\b[a-z0-9._%+\-]+@[a-z0-9\-]+(?:\.[a-z0-9\-]+)*\.[a-z]{2,24}\b";
    PHONE = r"(?:\+|\b00)\d{1,3}[\s.\-]?(?:\(\d{1,4}\)[\s.\-]?)?\d{1,4}(?:[\s.\-]?\d{2,4}){2,4}\b|\(\d{3}\)\s?\d{3}[\s.\-]\d{4}\b|\b\d{3}[.\-]\d{3}[.\-]\d{4}\b";
    URL = r#"(?i)\bhttps?://[^\s<>"'\)\]\}]+"#;
    DEFANGED = r#"(?i)\bh(?:xx|tt)ps?(?:\[?:\]?//|\[://\])[^\s<>"']+"#;
    IPV4 = r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b";
    IPV6 = r"(?i)(?:[0-9a-f]{0,4}:){2,7}[0-9a-f]{0,4}";
    DOMAIN = r"(?i)\b(?:[a-z0-9](?:[a-z0-9\-]{0,61}[a-z0-9])?\.)+[a-z]{2,24}\b";
    MAC = r"(?i)\b(?:[0-9a-f]{2}[:\-]){5}[0-9a-f]{2}\b";
    CVE = r"(?i)\bCVE-\d{4}-\d{4,7}\b";
    ATTACK = r"\bTA?\d{4}(?:\.\d{3})?\b";
    BTC = r"\b(?:bc1[ac-hj-np-z02-9]{11,71}|[13][a-km-zA-HJ-NP-Z1-9]{25,34})\b";
    ETH = r"\b0x[0-9a-fA-F]{40}\b";
    ETH_TX = r"\b0x[0-9a-fA-F]{64}\b";
    HASH = r"(?i)\b(?:[0-9a-f]{128}|[0-9a-f]{64}|[0-9a-f]{40}|[0-9a-f]{32})\b";
    CARD = r"\b(?:\d[ \-]?){12,18}\d\b";
    IBAN = r"\b[A-Z]{2}\d{2}(?: ?[A-Z0-9]{4}){2,7}(?: ?[A-Z0-9]{1,3})?\b";
    SSN = r"\b\d{3}-\d{2}-\d{4}\b";
    VIN = r"\b[A-HJ-NPR-Z0-9]{17}\b";
    UUID = r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b";
    HASHTAG = r"#[\p{L}\p{N}_]{2,}";
    MENTION = r"(?:^|[^\w@/])@([A-Za-z0-9_](?:[A-Za-z0-9_.]{0,28}[A-Za-z0-9_])?)";
    CASHTAG = r"\$[A-Z]{1,6}(?:\.[A-Z]{1,2})?\b";
    COORDS = r"(-?\d{1,2}\.\d{3,})\s*[,;]\s*(-?\d{1,3}\.\d{3,})";
    DATETIME = r"\b(?:\d{4}-\d{2}-\d{2}(?:[T ]\d{2}:\d{2}(?::\d{2})?(?:\.\d+)?Z?)?|\d{1,2}/\d{1,2}/\d{4})\b";
    WORD = r"\p{L}[\p{L}'’\-]{3,}";
}

fn all(re: &Regex, s: &str) -> Vec<String> {
    re.find_iter(s).map(|m| m.as_str().to_string()).collect()
}

pub fn emails(s: &str) -> Vec<String> {
    // Image names such as logo@2x.png look like addresses.
    all(&EMAIL, s)
        .into_iter()
        .map(|e| e.to_lowercase())
        .filter(|e| ![".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".css", ".js"].iter().any(|x| e.ends_with(x)))
        .collect()
}

pub fn phones(s: &str) -> Vec<String> {
    all(&PHONE, s)
        .into_iter()
        .filter(|p| (8..=15).contains(&p.chars().filter(char::is_ascii_digit).count()))
        .collect()
}

pub fn urls(s: &str) -> Vec<String> {
    all(&URL, s).into_iter().map(|u| u.trim_end_matches(['.', ',', ';', ':', '!', '?']).to_string()).collect()
}

/// Domains, without the file names that have the same shape.
fn domains(s: &str) -> Vec<String> {
    const FILES: &[&str] = &[
        "png", "jpg", "jpeg", "gif", "svg", "webp", "ico", "css", "js", "json", "xml", "html", "htm", "php", "asp", "aspx", "jsp", "pdf", "doc",
        "docx", "xls", "xlsx", "ppt", "pptx", "csv", "txt", "log", "exe", "dll", "bin", "tar", "gz", "rar",
    ];
    all(&DOMAIN, s)
        .into_iter()
        .map(|d| d.to_lowercase())
        .filter(|d| !d.rsplit('.').next().is_some_and(|end| FILES.contains(&end)))
        .collect()
}

fn luhn(s: &str) -> bool {
    let d: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, n)| if i % 2 == 1 { if n * 2 > 9 { n * 2 - 9 } else { n * 2 } } else { *n })
        .sum();
    (13..=19).contains(&d.len()) && sum % 10 == 0
}

/// ISO 13616 check digits.
fn iban_ok(s: &str) -> bool {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if !(15..=34).contains(&s.len()) {
        return false;
    }
    let (head, tail) = s.split_at(4);
    let rem = tail.chars().chain(head.chars()).filter_map(|c| c.to_digit(36)).fold(0u32, |r, n| {
        if n > 9 { (r * 100 + n) % 97 } else { (r * 10 + n) % 97 }
    });
    rem == 1
}

const STOP: &[&str] = &[
    "about", "after", "again", "also", "because", "been", "before", "being", "both", "could", "does", "doing", "down",
    "each", "from", "have", "having", "here", "http", "https", "into", "just", "more", "most", "only", "other", "over",
    "same", "should", "some", "such", "than", "that", "their", "them", "then", "there", "these", "they", "this", "those",
    "through", "very", "were", "what", "when", "where", "which", "while", "will", "with", "would", "your", "yours",
];

/// Everything of kind `what` in `s`.
pub fn find(what: &str, s: &str) -> Vec<Found> {
    let made = |entity: &str, v: Vec<String>| v.into_iter().map(|x| Found::new(entity, x)).collect::<Vec<_>>();
    match what {
        "emails" => made("EmailAddress", emails(s)),
        "phones" => made("PhoneNumber", phones(s)),
        "urls" => made("URL", urls(s)),
        "defanged" => made(
            "URL",
            all(&DEFANGED, s)
                .into_iter()
                .filter(|u| u.contains('[') || u.to_lowercase().starts_with("hxx"))
                .map(|u| u.replace(['[', ']'], "").replacen("hxxp", "http", 1).replacen("hXXp", "http", 1))
                .collect(),
        ),
        "ipv4" => made("IPv4Address", all(&IPV4, s)),
        "ipv6" => made("IPv6Address", all(&IPV6, s).into_iter().filter(|v| v.parse::<std::net::Ipv6Addr>().is_ok() && v != "::").collect()),
        "ips" => [find("ipv4", s), find("ipv6", s)].concat(),
        "dnsnames" => made("DNSName", domains(s)),
        "domains" => made("Domain", domains(s).iter().map(|d| registrable(&host(d))).collect()),
        "macs" => made("MacAddress", all(&MAC, s)),
        "cves" => made("CVE", all(&CVE, s).into_iter().map(|c| c.to_uppercase()).collect()),
        "attack" => made("AttackPattern", all(&ATTACK, s)),
        "btc" => made("BTCAddress", all(&BTC, s)),
        "btc_tx" => made("BTCTransaction", all(&HASH, s).into_iter().filter(|h| h.len() == 64).collect()),
        "eth" => made("ETHAddress", all(&ETH, s)),
        "eth_tx" => made("ETHTransaction", all(&ETH_TX, s)),
        "hashes" => all(&HASH, s)
            .into_iter()
            .map(|h| {
                let kind = match h.len() { 32 => "MD5", 40 => "SHA-1", 64 => "SHA-256", _ => "SHA-512" };
                Found::new("Hash", h).with("Algorithm", kind)
            })
            .collect(),
        "cards" => all(&CARD, s).into_iter().filter(|c| luhn(c)).map(|c| Found::new("IdentificationNumber", c).with("Type", "Payment card")).collect(),
        "ibans" => all(&IBAN, s).into_iter().filter(|c| iban_ok(c)).map(|c| Found::new("BankAccount", c).with("Notes", "IBAN")).collect(),
        "ssns" => all(&SSN, s).into_iter().map(|c| Found::new("IdentificationNumber", c).with("Type", "US social security number")).collect(),
        "vins" => made("VinNumber", all(&VIN, s).into_iter().filter(|v| v.chars().any(|c| c.is_ascii_digit()) && v.chars().any(|c| c.is_ascii_alphabetic())).collect()),
        "uuids" => made("UniqueIdentifier", all(&UUID, s)),
        "hashtags" => made("Hashtag", all(&HASHTAG, s)),
        "mentions" => made("Alias", MENTION.captures_iter(s).map(|c| c[1].to_string()).collect()),
        "stocks" => all(&CASHTAG, s).into_iter().map(|c| Found::new("Phrase", c).with("Notes", "Stock symbol")).collect(),
        "gps" => COORDS
            .captures_iter(s)
            .filter(|c| c[1].parse::<f64>().is_ok_and(|n| n.abs() <= 90.0) && c[2].parse::<f64>().is_ok_and(|n| n.abs() <= 180.0))
            .map(|c| Found::new("GPS", &c[1]).with("Longitude", &c[2]))
            .collect(),
        "dates" => made("DateTime", all(&DATETIME, s)),
        "words" => {
            let plain = URL.replace_all(s, " ");
            made("Phrase", all(&WORD, &plain).into_iter().filter(|w| !STOP.contains(&w.to_lowercase().as_str())).collect())
        }
        _ => Vec::new(),
    }
}

/// All of the node's text: its name plus every other property.
fn node_text(ctx: &Ctx<'_>) -> String {
    let mut s = ctx.value().to_string();
    for v in ctx.req.properties.values().filter(|v| v.trim() != ctx.value()) {
        s.push('\n');
        s.push_str(v);
    }
    s
}

pub fn run(ctx: &Ctx<'_>, what: &str) -> Res {
    let v = ctx.value();
    Ok(match what {
        "phrase" => vec![Found::new("Phrase", v)],
        "domain" => vec![Found::new("Domain", registrable(&host(v)))],
        "parents" => {
            // a.b.example.com → b.example.com, example.com
            let h = host(v);
            let top = registrable(&h);
            let mut rest = h.as_str();
            let mut out = Vec::new();
            while let Some((_, parent)) = rest.split_once('.').filter(|(_, p)| p.len() >= top.len()) {
                out.push(Found::new("Domain", parent));
                rest = parent;
            }
            out
        }
        "website" => vec![Found::new("Website", host(v)).with("URL", v)],
        "url" => vec![Found::new("URL", if v.contains("://") { v.to_string() } else { format!("https://{v}/") })],
        "email_user" => vec![Found::new("Alias", v.split('@').next().unwrap_or(v))],
        // jane.doe@… or jane_doe → Jane Doe
        "person" => {
            let user = v.split('@').next().unwrap_or(v);
            let parts: Vec<String> = user
                .split(['.', '_', '-', '+'])
                .filter(|p| p.len() > 1 && p.chars().all(char::is_alphabetic))
                .map(|p| {
                    let mut c = p.chars();
                    c.next().map(|f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default()
                })
                .collect();
            if parts.len() < 2 {
                return Err("This does not look like a first and last name joined by a separator.".into());
            }
            vec![Found::new("Person", parts.join(" "))]
        }
        "circle" => vec![
            Found::new("CircularArea", format!("Around {v}, {}", ctx.prop("Longitude").ok_or("Fill in “Longitude” first.")?))
                .with("Latitude", v)
                .with("Longitude", ctx.prop("Longitude").unwrap_or_default())
                .with("Radius", "1000 m"),
        ],
        // The profile's user name, falling back to its URL, then its name.
        "account_alias" => {
            let handle = ctx.prop("Username").or(ctx.prop("Profile URL")).map(crate::expr::handle).unwrap_or_else(|| crate::expr::handle(v));
            vec![Found::new("Alias", handle).with("Platform", ctx.prop("Network").unwrap_or(ctx.req.entity.trim_start_matches("Affiliation")))]
        }
        "account_person" => vec![Found::new("Person", v.split([' ', '\t']).filter(|w| !w.starts_with(['(', '@', '|', '-'])).take(4).collect::<Vec<_>>().join(" "))],
        "account_url" => vec![Found::new("URL", profile_url(ctx)?)],
        "custom" => {
            let pattern = ctx.prop("Pattern").ok_or("Enter a pattern to look for.")?;
            let re = Regex::new(pattern).map_err(|e| format!("The pattern is not valid: {e}"))?;
            all(&re, v).into_iter().map(|m| Found::new("Phrase", m)).collect()
        }
        _ => find(what, v),
    })
}

pub fn properties(ctx: &Ctx<'_>, what: &str) -> Res {
    if what == "phrases" {
        return Ok(ctx.req.properties.iter().filter(|(_, v)| !v.trim().is_empty()).map(|(k, v)| Found::new("Phrase", v.trim()).with("Source", k)).collect());
    }
    Ok(find(what, &node_text(ctx)))
}

/// Public profile address of an affiliation node.
pub fn profile_url(ctx: &Ctx<'_>) -> Result<String, String> {
    if let Some(u) = ctx.prop("Profile URL") {
        return Ok(u.to_string());
    }
    if ctx.value().contains("://") {
        return Ok(ctx.value().to_string());
    }
    let user = ctx.prop("Username").map(crate::expr::handle).ok_or("Fill in “Username” or “Profile URL” first.")?;
    let site = ctx.req.entity.trim_start_matches("Affiliation").to_lowercase();
    let template = PROFILE_URLS.iter().find(|(s, _)| *s == site).ok_or("Fill in “Profile URL” first.")?.1;
    Ok(template.replace("{}", &crate::engine::encode(&user)))
}

pub const PROFILE_URLS: &[(&str, &str)] = &[
    ("duolingo", "https://www.duolingo.com/profile/{}"),
    ("facebook", "https://www.facebook.com/{}"),
    ("flickr", "https://www.flickr.com/people/{}/"),
    ("github", "https://github.com/{}"),
    ("instagram", "https://www.instagram.com/{}/"),
    ("linkedin", "https://www.linkedin.com/in/{}"),
    ("myspace", "https://myspace.com/{}"),
    ("ok", "https://ok.ru/{}"),
    ("pinterest", "https://www.pinterest.com/{}/"),
    ("quora", "https://www.quora.com/profile/{}"),
    ("reddit", "https://www.reddit.com/user/{}"),
    ("snapchat", "https://www.snapchat.com/add/{}"),
    ("strava", "https://www.strava.com/athletes/{}"),
    ("telegram", "https://t.me/{}"),
    ("tiktok", "https://www.tiktok.com/@{}"),
    ("twitch", "https://www.twitch.tv/{}"),
    ("twitter", "https://x.com/{}"),
    ("vivino", "https://www.vivino.com/users/{}"),
    ("vkontakte", "https://vk.com/{}"),
    ("weibo", "https://weibo.com/{}"),
    ("youtube", "https://www.youtube.com/@{}"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn values(what: &str, s: &str) -> Vec<String> {
        find(what, s).into_iter().map(|f| f.value).collect()
    }

    #[test]
    fn extracts_identifiers() {
        compile_all();
        assert_eq!(values("emails", "Mail Bob@Example.com, logo@2x.png"), ["bob@example.com"]);
        assert_eq!(values("phones", "Call +44 20 7946 0958 or (555) 123-4567, order 12345678901234567"), ["+44 20 7946 0958", "(555) 123-4567"]);
        assert_eq!(values("defanged", "hxxps://bad[.]example/x and https://fine.example"), ["https://bad.example/x"]);
        assert_eq!(values("ipv4", "1.2.3.4 999.1.1.1"), ["1.2.3.4"]);
        assert_eq!(values("ipv6", "at 12:30 from 2001:db8::1"), ["2001:db8::1"]);
        assert_eq!(values("domains", "see www.shop.example.co.uk"), ["example.co.uk"]);
        assert_eq!(values("cards", "4111 1111 1111 1111 and 4111 1111 1111 1112"), ["4111 1111 1111 1111"]);
        assert_eq!(values("ibans", "GB82 WEST 1234 5698 7654 32 / GB00 WEST 1234 5698 7654 32"), ["GB82 WEST 1234 5698 7654 32"]);
        assert_eq!(values("mentions", "hi @jack and me@example.com"), ["jack"]);
        assert_eq!(values("hashtags", "#OSINT rocks"), ["#OSINT"]);
        assert_eq!(values("stocks", "$TSLA to $5"), ["$TSLA"]);
        assert_eq!(values("cves", "cve-2021-44228"), ["CVE-2021-44228"]);
        assert_eq!(values("eth", "0x00000000219ab540356cBB839Cbe05303d7705Fa").len(), 1);
        assert_eq!(values("words", "these investigators read https://a.example/longword"), ["investigators", "read"]);
        assert_eq!(find("gps", "51.5007, -0.1246")[0], Found::new("GPS", "51.5007").with("Longitude", "-0.1246"));
        assert_eq!(find("hashes", "d41d8cd98f00b204e9800998ecf8427e")[0].properties[0].1, "MD5");
    }
}
