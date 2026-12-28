//! Services whose answers are not plain JSON objects.

use serde_json::{Value, json};

use super::{Res, whois};
use crate::engine::{Ctx, encode, fetch, net_error, read, send, sha1_hex};
use crate::expr::{host, registrable};
use crate::model::Found;

// --------------------------------------------------------------- Wayback

/// `(timestamp, original)` from a web.archive.org address.
fn split_snapshot(url: &str) -> Option<(&str, &str)> {
    let rest = url.split_once("web.archive.org/web/")?.1;
    let (stamp, original) = rest.split_once('/')?;
    (stamp.len() >= 4 && stamp.starts_with(|c: char| c.is_ascii_digit())).then_some((stamp, original))
}

pub async fn wayback(ctx: &Ctx<'_>, what: &str) -> Res {
    let v = ctx.prop("URL").filter(|_| ctx.req.entity != "URL").unwrap_or(ctx.value());
    if what == "original" {
        let (stamp, original) = split_snapshot(v).ok_or("This is not a Wayback Machine snapshot.")?;
        return Ok(vec![Found::new("URL", original).with("Notes", format!("Archived {}", stamp_date(stamp)))]);
    }
    let target = split_snapshot(v).map_or(v, |s| s.1);
    let mut q = match what {
        "domain" | "files" | "subdomains" => format!("url={}&matchType=domain", encode(&registrable(&host(target)))),
        _ => format!("url={}", encode(target)),
    };
    q += match what {
        // One row per distinct page, or per distinct content.
        "domain" | "files" | "subdomains" => "&collapse=urlkey",
        _ => "&collapse=digest",
    };
    if what == "files" {
        q += "&filter=mimetype:application/(pdf|msword|vnd.*|zip|x-.*)";
    }
    if what == "between" {
        let digits = |p: &str| ctx.prop(p).map(|s| s.chars().filter(char::is_ascii_digit).collect::<String>());
        let from = digits("From").ok_or("Enter a start date.")?;
        q += &format!("&from={from}&to={}", digits("To").unwrap_or_else(|| "2100".into()));
    }
    let rows = if what == "subdomains" { 5000 } else { ctx.limit() + 1 };
    let url = format!("https://web.archive.org/cdx/search/cdx?{q}&output=json&fl=timestamp,original,mimetype,statuscode&limit={rows}");
    let doc = send("The Wayback Machine", ctx.client.get(url)).await?;
    let cell = |r: &Value, i: usize| r.get(i).and_then(Value::as_str).unwrap_or_default().to_string();
    // The first row holds the column names.
    let rows = doc.as_array().into_iter().flatten().skip(1).map(|r| (cell(r, 0), cell(r, 1), cell(r, 2), cell(r, 3)));
    Ok(match what {
        "domain" => rows.map(|(t, u, ..)| Found::new("URL", u).with("Notes", format!("First archived {}", stamp_date(&t)))).collect(),
        "subdomains" => rows.map(|(_, u, ..)| Found::new("DNSName", host(&u))).collect(),
        "files" => rows
            .map(|(t, u, m, _)| Found::new("Document", u.rsplit('/').next().unwrap_or(&u)).with("URL", format!("https://web.archive.org/web/{t}/{u}")).with("Notes", m))
            .collect(),
        _ => rows
            .map(|(t, u, _, s)| Found::new("URL", format!("https://web.archive.org/web/{t}/{u}")).with("Title", format!("Snapshot {}", stamp_date(&t))).with("Status Code", s))
            .collect(),
    })
}

fn stamp_date(t: &str) -> String {
    if t.len() < 8 || !t.is_ascii() { t.to_string() } else { format!("{}-{}-{}", &t[..4], &t[4..6], &t[6..8]) }
}

// ------------------------------------------------------------------- PGP

pub async fn pgp(ctx: &Ctx<'_>, what: &str) -> Res {
    let q = match ctx.req.entity.as_str() {
        "Domain" => format!("@{}", ctx.value()),
        _ => ctx.value().to_string(),
    };
    let url = format!("https://keyserver.ubuntu.com/pks/lookup?op=index&options=mr&search={}", encode(&q));
    let resp = ctx.client.get(url).send().await.map_err(|e| net_error("The key server", e))?;
    if resp.status().as_u16() == 404 {
        return Ok(Vec::new());
    }
    if !resp.status().is_success() {
        return Err(format!("The key server answered {}.", resp.status()));
    }
    Ok(parse_keys(&String::from_utf8_lossy(&read(resp).await?), what))
}

/// Machine-readable HKP index: `pub:<fingerprint>:…` then `uid:<name <mail>>:…`
fn parse_keys(index: &str, what: &str) -> Vec<Found> {
    let (mut out, mut key) = (Vec::new(), String::new());
    for line in index.lines() {
        let mut cols = line.split(':');
        match (cols.next(), cols.next()) {
            (Some("pub"), Some(k)) => key = k.to_string(),
            (Some("uid"), Some(uid)) => {
                let uid = percent_encoding::percent_decode_str(uid).decode_utf8_lossy().into_owned();
                let (name, mail) = uid.split_once('<').unwrap_or((&uid, ""));
                let name = name.split('(').next().unwrap_or(name).trim();
                let mail = mail.trim_end_matches('>').trim();
                match what {
                    "emails" if mail.contains('@') => out.push(Found::new("EmailAddress", mail).with("Source", format!("PGP key {key}")).with("Notes", name)),
                    "people" if !name.is_empty() && !name.contains('@') => out.push(Found::new("Person", name).with("Notes", format!("PGP key {key}"))),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    out
}

// ------------------------------------------------------- Pwned Passwords

/// Only the first five characters of the hash leave this machine.
pub async fn pwned_password(ctx: &Ctx<'_>) -> Res {
    let hash = if ctx.req.entity == "PlaintextPassword" { sha1_hex(ctx.req.value.as_bytes()) } else { ctx.value().to_uppercase() };
    if hash.len() != 40 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("This needs a password or its SHA-1 hash.".into());
    }
    let (_, body) = fetch(ctx, &format!("https://api.pwnedpasswords.com/range/{}", &hash[..5])).await?;
    let list = String::from_utf8_lossy(&body).into_owned();
    let count = list.lines().find_map(|l| l.trim().strip_prefix(&hash[5..])?.strip_prefix(':').map(str::to_string)).unwrap_or_else(|| "0".into());
    Ok(vec![Found::new(crate::model::SELF, format!("Seen {count} times in breaches")).with("Times Seen In Breaches", count)])
}

// ---------------------------------------------------------------- Watson

pub async fn watson(ctx: &Ctx<'_>, what: &str) -> Res {
    let key = ctx.settings.key("watson", "api_key").unwrap_or_default();
    let base = ctx.settings.key("watson", "url").unwrap_or_default().trim_end_matches('/');
    let mut body = match ctx.req.entity.as_str() {
        _ if what == "whois" => json!({ "text": whois::text_of(ctx).await? }),
        "URL" | "Website" => json!({ "url": ctx.value() }),
        "Document" => json!({ "url": ctx.prop("URL").ok_or("Fill in “URL” on this node first.")? }),
        _ => json!({ "text": ctx.value() }),
    };
    body["features"] = if what == "sentiment" { json!({"sentiment": {}}) } else { json!({"entities": {"limit": ctx.limit().min(250)}}) };
    let rb = ctx.client.post(format!("{base}/v1/analyze?version=2022-04-07")).basic_auth("apikey", Some(key)).json(&body);
    let doc = send("IBM Watson", rb).await?;
    if what == "sentiment" {
        let s = doc.pointer("/sentiment/document").cloned().unwrap_or_default();
        let label = s.get("label").and_then(Value::as_str).unwrap_or_default().to_string();
        let score = s.get("score").map(ToString::to_string).unwrap_or_default();
        return Ok(vec![Found::new("Sentiment", ctx.value()).with("Score", score).with("Polarity", label)]);
    }
    Ok(doc
        .get("entities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let (text, kind) = (e.get("text")?.as_str()?, e.get("type")?.as_str()?);
            let entity = match kind {
                "Person" => "Person",
                "Company" => "Company",
                "Organization" => "Organization",
                "Location" | "GeographicFeature" | "Facility" => "Location",
                "EmailAddress" => "EmailAddress",
                "Hashtag" => "Hashtag",
                "TwitterHandle" => "Alias",
                "IPAddress" => "IPv4Address",
                _ => "Phrase",
            };
            Some(Found::new(entity, text).with("Notes", format!("IBM Watson: {kind}")))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots() {
        assert_eq!(split_snapshot("https://web.archive.org/web/20200102030405/http://a.example/x"), Some(("20200102030405", "http://a.example/x")));
        assert_eq!(split_snapshot("http://a.example/"), None);
        assert_eq!(stamp_date("20200102030405"), "2020-01-02");
    }

    #[test]
    fn key_index() {
        let idx = "info:1:1\npub:ABCD:1:4096:1::\nuid:Jane%20Doe%20(work)%20<jane@example.com>:1::\n";
        assert_eq!(parse_keys(idx, "emails")[0].value, "jane@example.com");
        assert_eq!(parse_keys(idx, "people")[0].value, "Jane Doe");
    }
}
