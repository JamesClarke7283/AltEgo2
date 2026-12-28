//! Hacker Target answers in plain text, one finding per line, and reports
//! failures the same way with status 200.

use super::Res;
use crate::engine::{Ctx, encode, net_error, read};
use crate::expr::{apply_filter, host};
use crate::model::Found;

pub async fn run(ctx: &Ctx<'_>, tool: &str) -> Res {
    let query = match (tool, ctx.req.entity.as_str()) {
        ("aslookup", "AS") => format!("AS{}", apply_filter("digits", ctx.value())),
        ("pagelinks", _) => ctx.prop("URL").unwrap_or(ctx.value()).to_string(),
        _ => host(ctx.value()),
    };
    let mut request = ctx.client.get(format!("{}/{tool}/?q={}", ctx.provider.base, encode(&query)));
    if let Some(key) = ctx.settings.key(ctx.provider.id, "api_key") {
        request = request.header("X-API-Key", key);
    }
    let resp = request.send().await.map_err(|e| net_error(ctx.provider.name, e))?;
    let status = resp.status();
    let body = read(resp).await?;
    let text = String::from_utf8_lossy(&body);
    if !status.is_success() {
        return Err(format!("Hacker Target answered {status}. {}", text.lines().next().unwrap_or_default()));
    }
    parse(tool, &text)
}

fn parse(tool: &str, text: &str) -> Res {
    let first = text.lines().next().unwrap_or_default().trim();
    let lower = first.to_lowercase();
    if lower.starts_with("no ") {
        return Ok(Vec::new());
    }
    if lower.starts_with("error") || lower.starts_with("api count exceeded") || lower.starts_with("invalid") {
        return Err(format!("Hacker Target said: {first}"));
    }
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    Ok(match tool {
        "hostsearch" => lines
            .filter_map(|l| l.split_once(','))
            .flat_map(|(name, ip)| [Found::new("DNSName", name).with("IP Address", ip), Found::new("IPv4Address", ip).with("Notes", name)])
            .collect(),
        "aslookup" => lines.flat_map(as_line).collect(),
        "pagelinks" => lines.filter(|l| l.starts_with("http")).map(|l| Found::new("URL", l)).collect(),
        // Reverse DNS zones are not sites.
        _ => lines.filter(|l| l.contains('.') && !l.ends_with(".arpa") && !l.contains(' ')).map(|l| Found::new("DNSName", l)).collect(),
    })
}

/// `"8.8.8.8","15169","8.8.8.0/24","OWNER, US"`, or for a network its name
/// (`"15169","OWNER, US"`) followed by one block per line.
fn as_line(line: &str) -> Vec<Found> {
    let cells: Vec<&str> = line.trim_matches('"').split("\",\"").collect();
    match cells[..] {
        [_, number, block, owner] => vec![Found::new("AS", format!("AS{number}")).with("Owner", owner), Found::new("Netblock", block).with("Notes", owner)],
        [_, owner] => vec![Found::new("Organization", owner)],
        [block] if block.contains('/') => vec![Found::new("Netblock", block)],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_answers() {
        let f = parse("aslookup", "\"192.0.2.1\",\"64500\",\"192.0.2.0/24\",\"EXAMPLE, US\"").unwrap();
        assert_eq!((f[0].value.as_str(), f[1].value.as_str()), ("AS64500", "192.0.2.0/24"));
        assert_eq!(parse("reverseiplookup", "1.2.ip6.arpa\na.example").unwrap(), [Found::new("DNSName", "a.example")]);
        assert!(parse("hostsearch", "API count exceeded - Increase Quota with Membership").is_err());
        assert!(parse("pagelinks", "no links found - maybe try https").unwrap().is_empty());
    }
}
