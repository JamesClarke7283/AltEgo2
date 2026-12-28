//! Which technologies a website uses, by the open Wappalyzer fingerprints in
//! `data/wappalyzer.json` (see the README there).
//!
//! The page is read, not run. Technologies that only show up as JavaScript
//! variables in a browser are missed.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;
use std::time::Duration;

use futures::StreamExt;
use regex_syntax::hir::{Hir, HirKind};
use reqwest::Url;
use scraper::{Html, Selector};
use serde::Deserialize;

use super::{Res, cert, dns, web};
use crate::engine::{Ctx, open, read};
use crate::expr::{host, registrable};
use crate::model::Found;

/// Script files read per page, and how much of each.
const SCRIPTS: usize = 20;
const SCRIPT_BYTES: usize = 2 * 1024 * 1024;
/// Weak hints add up; below this they are not worth reporting.
const LIKELY: u32 = 50;

// ----------------------------------------------------------- fingerprints

#[derive(Deserialize)]
struct Data {
    categories: BTreeMap<u32, String>,
    technologies: BTreeMap<String, Technology>,
}

type Named = BTreeMap<String, String>;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Technology {
    cats: Vec<u32>,
    website: String,
    description: String,
    implies: Vec<String>,
    excludes: Vec<String>,
    /// Only looked for once one of these, or something in one of these
    /// categories, was found.
    requires: Vec<String>,
    requires_category: Vec<u32>,

    cert_issuer: Option<String>,
    cookies: Named,
    css: Vec<String>,
    dns: BTreeMap<String, Vec<String>>,
    dom: BTreeMap<String, Element>,
    headers: Named,
    html: Vec<String>,
    meta: Named,
    script_src: Vec<String>,
    scripts: Vec<String>,
    text: Vec<String>,
    url: Vec<String>,
}

/// What an element picked by a CSS selector has to be like.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Element {
    exists: Option<String>,
    text: Option<String>,
    attributes: Named,
}

static DATA: LazyLock<Data> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/wappalyzer.json")).expect("valid fingerprints"));

// --------------------------------------------------------------- patterns

/// A regular expression with tags: `jquery-([\d.]+)\;version:\1\;confidence:50`.
struct Pattern<'a> {
    regex: &'a str,
    version: &'a str,
    confidence: u32,
}

impl<'a> Pattern<'a> {
    fn parse(text: &'a str) -> Self {
        let mut parts = text.split("\\;");
        let mut p = Pattern { regex: parts.next().unwrap_or_default(), version: "", confidence: 100 };
        for tag in parts {
            match tag.split_once(':') {
                Some(("version", v)) => p.version = v,
                Some(("confidence", c)) => p.confidence = c.trim().parse().unwrap_or(100),
                _ => {}
            }
        }
        p
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Hit {
    confidence: u32,
    version: String,
    implied_by: Option<&'static str>,
    /// Seen in the domain's DNS records and nowhere on the page.
    dns_only: bool,
}

impl Hit {
    fn add(&mut self, other: Hit) {
        self.confidence = (self.confidence + other.confidence).min(100);
        // The most precise version wins. Long ones are build hashes.
        if other.version.len() > self.version.len() && other.version.len() <= 15 {
            self.version = other.version;
        }
    }
}

/// Text to search, with a lower-case copy for quick checks.
struct Text {
    text: String,
    lower: String,
}

impl Text {
    fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        Text { lower: text.to_lowercase(), text }
    }

    fn find(&self, pattern: &str) -> Option<Hit> {
        let p = Pattern::parse(pattern);
        let hit = |version| Some(Hit { confidence: p.confidence, version, ..Hit::default() });
        if p.regex.is_empty() {
            return hit(String::new());
        }
        // Compiling thousands of expressions takes seconds, looking for a
        // word they cannot match without takes none.
        if needle(p.regex).is_some_and(|n| !self.lower.contains(&n)) {
            return None;
        }
        hit(version(p.version, &captures(p.regex, &self.text)?))
    }
}

/// The longest piece of plain text every match has to contain.
fn needle(regex: &str) -> Option<String> {
    fn longest(hir: &Hir) -> String {
        match hir.kind() {
            HirKind::Literal(l) => String::from_utf8_lossy(&l.0).to_lowercase(),
            HirKind::Capture(c) => longest(&c.sub),
            HirKind::Repetition(r) if r.min > 0 => longest(&r.sub),
            HirKind::Concat(parts) => parts.iter().map(longest).max_by_key(String::len).unwrap_or_default(),
            _ => String::new(),
        }
    }
    let hir = regex_syntax::parse(regex).ok()?;
    Some(longest(&hir)).filter(|n| !n.is_empty())
}

/// The groups of the first match, ignoring case. The patterns are written for
/// JavaScript; those the fast engine cannot do go to the backtracking one,
/// which gives up on a page that takes it too long.
fn captures(regex: &str, text: &str) -> Option<Vec<String>> {
    let regex = format!("(?i){regex}");
    if let Ok(re) = regex::Regex::new(&regex) {
        let c = re.captures(text)?;
        return Some(c.iter().map(|m| m.map_or("", |m| m.as_str()).to_string()).collect());
    }
    let c = fancy_regex::Regex::new(&regex).ok()?.captures(text).ok()??;
    Some(c.iter().map(|m| m.map_or("", |m| m.as_str()).to_string()).collect())
}

/// Fill in a version template: `\1`, or `\1?yes:no` for one that depends on
/// whether the group matched.
fn version(template: &str, groups: &[String]) -> String {
    let mut out = template.to_string();
    for i in 1..=9 {
        let tag = format!("\\{i}");
        let got = groups.get(i).map_or("", |s| s.as_str());
        if let Some(at) = out.find(&format!("{tag}?"))
            && let Some((yes, no)) = out[at + tag.len() + 1..].split_once(':')
        {
            out = format!("{}{}", &out[..at], if got.is_empty() { no } else { yes });
        }
        out = out.replace(&tag, got);
    }
    out.trim().to_string()
}

// --------------------------------------------------------------- evidence

/// Everything known about a site before looking for technologies.
#[derive(Default)]
struct Site {
    url: String,
    headers: Vec<(String, String)>,
    html: String,
    /// Bodies of the script files the page loads.
    scripts: Vec<String>,
    /// Record type to records.
    dns: BTreeMap<&'static str, Vec<String>>,
    issuer: String,
}

struct Evidence {
    url: Text,
    html: Text,
    text: Text,
    css: Text,
    scripts: Vec<Text>,
    script_urls: Vec<Text>,
    headers: Vec<(String, Text)>,
    cookies: Vec<(String, Text)>,
    meta: Vec<(String, Text)>,
    dns: Vec<(&'static str, Text)>,
    issuer: String,
    doc: Html,
}

impl Evidence {
    fn new(site: Site) -> Self {
        let doc = Html::parse_document(&site.html);
        let texts = |selector: &str| -> Vec<String> {
            let sel = Selector::parse(selector).expect("valid selector");
            doc.select(&sel).map(|e| e.text().collect()).collect()
        };
        let mut meta = Vec::new();
        for e in doc.select(&Selector::parse("meta[content]").expect("valid selector")) {
            let content = e.value().attr("content").unwrap_or_default();
            meta.extend(["name", "property"].iter().filter_map(|k| e.value().attr(k)).map(|n| (n.to_lowercase(), Text::new(content))));
        }
        let cookies = site.headers.iter().filter(|(n, _)| n == "set-cookie").filter_map(|(_, v)| {
            let (name, value) = v.split(';').next()?.split_once('=')?;
            Some((name.trim().to_string(), Text::new(value.trim())))
        });
        Evidence {
            text: Text::new(web::visible(&site.html)),
            css: Text::new(texts("style").join("\n")),
            scripts: texts("script:not([src])").into_iter().chain(site.scripts).map(Text::new).collect(),
            script_urls: script_urls(&doc, &site.url).into_iter().map(Text::new).collect(),
            cookies: cookies.collect(),
            meta,
            dns: site.dns.into_iter().flat_map(|(k, v)| v.into_iter().map(move |r| (k, Text::new(r)))).collect(),
            headers: site.headers.into_iter().map(|(n, v)| (n, Text::new(v))).collect(),
            url: Text::new(site.url),
            html: Text::new(site.html),
            issuer: site.issuer,
            doc,
        }
    }

    /// Look for one technology.
    fn check(&self, t: &Technology) -> Option<Hit> {
        let mut total = Hit::default();
        // Each pattern counts once, however often it matches.
        let mut any = |pattern: &str, texts: &mut dyn Iterator<Item = &Text>| {
            if let Some(hit) = texts.filter_map(|t| t.find(pattern)).max_by_key(|h| h.version.len()) {
                total.add(hit);
            }
        };
        for (patterns, texts) in [
            (&t.url, std::slice::from_ref(&self.url)),
            (&t.html, std::slice::from_ref(&self.html)),
            (&t.text, std::slice::from_ref(&self.text)),
            (&t.css, std::slice::from_ref(&self.css)),
            (&t.scripts, &self.scripts),
            (&t.script_src, &self.script_urls),
        ] {
            for p in patterns {
                any(p, &mut texts.iter());
            }
        }
        for (patterns, texts) in [(&t.headers, &self.headers), (&t.meta, &self.meta)] {
            for (name, p) in patterns {
                any(p, &mut texts.iter().filter(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v));
            }
        }
        for (name, p) in &t.cookies {
            any(p, &mut self.cookies.iter().filter(|(n, _)| is_cookie(name, n)).map(|(_, v)| v));
        }
        for (selector, wanted) in &t.dom {
            let Ok(sel) = Selector::parse(selector) else { continue };
            let elements: Vec<_> = self.doc.select(&sel).collect();
            if elements.is_empty() {
                continue;
            }
            if let Some(p) = &wanted.exists {
                any(p, &mut [Text::new("")].iter());
            }
            if let Some(p) = &wanted.text {
                let texts: Vec<_> = elements.iter().map(|e| Text::new(e.text().collect::<String>())).collect();
                any(p, &mut texts.iter());
            }
            for (name, p) in &wanted.attributes {
                let values: Vec<_> = elements.iter().filter_map(|e| e.value().attr(name)).map(Text::new).collect();
                any(p, &mut values.iter());
            }
        }
        if t.cert_issuer.as_ref().is_some_and(|i| self.issuer.contains(i.as_str())) {
            total.add(Hit { confidence: 100, ..Hit::default() });
        }
        let mut in_dns = Hit::default();
        for (kind, patterns) in &t.dns {
            for p in patterns {
                let hits = self.dns.iter().filter(|(k, _)| k == kind).filter_map(|(_, v)| v.find(p));
                hits.max_by_key(|h| h.version.len()).into_iter().for_each(|h| in_dns.add(h));
            }
        }
        total.dns_only = total.confidence == 0;
        total.add(in_dns);
        (total.confidence > 0).then_some(total)
    }
}

/// Does this fingerprint name (`_ga_*`, `connect\.sid`) mean this cookie?
fn is_cookie(pattern: &str, name: &str) -> bool {
    if let Some(start) = pattern.strip_suffix('*') {
        return name.starts_with(start);
    }
    if pattern.contains(['\\', '(']) {
        return captures(&format!("^(?:{pattern})$"), name).is_some();
    }
    pattern.eq_ignore_ascii_case(name)
}

fn script_urls(doc: &Html, base: &str) -> Vec<String> {
    let Ok(base) = Url::parse(base) else { return Vec::new() };
    web::links(doc, &base, "script[src]", "src").into_iter().map(String::from).collect()
}

// -------------------------------------------------------------- detection

type Detected = BTreeMap<&'static str, Hit>;

fn detect(site: Site) -> Detected {
    let evidence = Evidence::new(site);
    let all = &DATA.technologies;
    let mut found = Detected::new();
    let (mut later, now): (Vec<_>, Vec<_>) = all.iter().partition(|(_, t)| !t.requires.is_empty() || !t.requires_category.is_empty());
    let look = |found: &mut Detected, list: Vec<(&'static String, &'static Technology)>| {
        found.extend(list.into_iter().filter_map(|(name, t)| Some((name.as_str(), evidence.check(t)?))));
    };
    look(&mut found, now);
    add_implied(&mut found);
    // What turns up can be what another one was waiting for.
    loop {
        let cats: BTreeSet<u32> = found.keys().flat_map(|n| &all[*n].cats).copied().collect();
        let (ready, waiting): (Vec<_>, Vec<_>) = later.into_iter().partition(|(_, t)| {
            t.requires.iter().any(|r| found.contains_key(r.as_str())) || t.requires_category.iter().any(|c| cats.contains(c))
        });
        later = waiting;
        if ready.is_empty() {
            break;
        }
        look(&mut found, ready);
        add_implied(&mut found);
    }
    found.retain(|_, h| h.confidence >= LIKELY);
    let excluded: BTreeSet<&str> = found.keys().flat_map(|n| &all[*n].excludes).map(|e| Pattern::parse(e).regex).collect();
    found.retain(|n, _| !excluded.contains(n));
    found
}

/// WordPress means PHP, and PHP can mean something in turn.
fn add_implied(found: &mut Detected) {
    let mut queue: Vec<&'static str> = found.keys().copied().collect();
    while let Some(by) = queue.pop() {
        let sure = found[by].confidence;
        for text in &DATA.technologies[by].implies {
            let p = Pattern::parse(text);
            let Some((name, _)) = DATA.technologies.get_key_value(p.regex) else { continue };
            if !found.contains_key(name.as_str()) {
                let version = if p.version.contains('\\') { "" } else { p.version };
                let hit = Hit { confidence: sure.min(p.confidence), version: version.into(), implied_by: Some(by), dns_only: false };
                found.insert(name, hit);
                queue.push(name);
            }
        }
    }
}

fn describe(found: Detected) -> Vec<Found> {
    let mut out: Vec<Found> = found
        .into_iter()
        .map(|(name, hit)| {
            let t = &DATA.technologies[name];
            let cats: Vec<&str> = t.cats.iter().filter_map(|c| DATA.categories.get(c)).map(String::as_str).collect();
            let mut notes = Vec::new();
            if let Some(by) = hit.implied_by {
                notes.push(format!("Used by {by}."));
            }
            if hit.dns_only {
                notes.push("Named in the domain's DNS records, not on the page.".into());
            }
            if hit.confidence < 100 {
                notes.push(format!("{}% sure.", hit.confidence));
            }
            notes.push(t.description.clone());
            Found::new("BuiltWithTechnology", name)
                .with("Category", cats.join(", "))
                .with("Version", hit.version)
                .with("Website URL", &t.website)
                .with("Notes", notes.join(" ").trim())
        })
        .collect();
    let category = |f: &Found| f.properties.first().map(|p| p.1.clone());
    out.sort_by_key(|f| (category(f), f.value.to_lowercase()));
    out
}

// --------------------------------------------------------------- gathering

/// The start of a script file. Scripts are a bonus, so failures are ignored.
async fn script(ctx: &Ctx<'_>, url: String) -> Option<String> {
    let load = async {
        let mut resp = ctx.client.get(url).send().await.ok()?.error_for_status().ok()?;
        let mut body = Vec::new();
        while let Ok(Some(chunk)) = resp.chunk().await {
            body.extend_from_slice(&chunk);
            if body.len() >= SCRIPT_BYTES {
                break;
            }
        }
        Some(String::from_utf8_lossy(&body).into_owned())
    };
    tokio::time::timeout(Duration::from_secs(10), load).await.ok()?
}

async fn records(ctx: &Ctx<'_>, name: &str) -> BTreeMap<&'static str, Vec<String>> {
    let domain = registrable(name);
    if name.parse::<std::net::IpAddr>().is_ok() || !domain.contains('.') {
        return BTreeMap::new();
    }
    let ask = [("TXT", &*domain), ("NS", &domain), ("SOA", &domain), ("MX", &domain), ("CNAME", name)];
    let answers = ask.map(|(kind, name)| async move { (kind, dns::doh(ctx, name, kind).await.unwrap_or_default()) });
    futures::future::join_all(answers).await.into_iter().collect()
}

pub async fn technologies(ctx: &Ctx<'_>) -> Res {
    let value = ctx.value();
    // Most sites are on https, and many old ones only on http.
    let resp = match value.contains("://") {
        true => open(ctx, value).await?,
        false => match open(ctx, &format!("https://{value}")).await {
            Ok(r) => r,
            Err(_) => open(ctx, value).await?,
        },
    };
    let status = resp.status();
    let url = resp.url().to_string();
    let headers = resp.headers().iter().map(|(n, v)| (n.to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned())).collect();
    let html = String::from_utf8_lossy(&read(resp).await?).into_owned();

    let mut urls = script_urls(&Html::parse_document(&html), &url);
    urls.truncate(SCRIPTS);
    let scripts = futures::stream::iter(urls).map(|u| script(ctx, u)).buffer_unordered(6).filter_map(|s| async { s }).collect::<Vec<_>>();
    let name = host(&url);
    let (scripts, dns, issuer) = futures::join!(scripts, records(ctx, &name), cert::live(ctx, "issuer"));
    let issuer = issuer.ok().and_then(|f| Some(f.into_iter().next()?.value)).unwrap_or_default();

    let site = Site { url, headers, html, scripts, dns, issuer };
    let found = tokio::task::spawn_blocking(move || describe(detect(site))).await.map_err(|e| e.to_string())?;
    // Even an error page shows what serves it, but say so if it does not.
    if found.is_empty() && !status.is_success() {
        return Err(format!("The site answered {status}, and that page shows no known technology."));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(html: &str, headers: &[(&str, &str)]) -> Site {
        Site {
            url: "https://shop.example/".into(),
            html: html.into(),
            headers: headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(),
            ..Site::default()
        }
    }

    /// Every pattern has to be usable, apart from a few written for quirks of
    /// JavaScript. A refresh of the data that breaks many should be noticed.
    #[test]
    fn the_fingerprints_compile() {
        let mut bad = Vec::new();
        let mut total = 0;
        for (name, t) in &DATA.technologies {
            let named = [&t.cookies, &t.headers, &t.meta].into_iter().flat_map(|m| m.values());
            let lists = [&t.css, &t.html, &t.script_src, &t.scripts, &t.text, &t.url].into_iter().flatten();
            let dom = t.dom.values().flat_map(|e| e.text.iter().chain(e.attributes.values()));
            for p in named.chain(lists).chain(t.dns.values().flatten()).chain(dom) {
                total += 1;
                let regex = format!("(?i){}", Pattern::parse(p).regex);
                if regex::Regex::new(&regex).is_err() && fancy_regex::Regex::new(&regex).is_err() {
                    bad.push(format!("{name}: {p}"));
                }
            }
            for s in t.dom.keys().filter(|s| Selector::parse(s).is_err()) {
                bad.push(format!("{name}: selector {s}"));
            }
            assert!(t.cats.iter().all(|c| DATA.categories.contains_key(c)), "{name}");
        }
        assert!(total > 5000 && bad.len() < 25, "{} of {total}: {bad:#?}", bad.len());
    }

    #[test]
    fn versions_and_tags() {
        let hit = Text::new("/js/jQuery-3.7.1.min.js").find(r"jquery-([\d.]+\d)\;version:\1\;confidence:60").unwrap();
        assert_eq!((hit.version.as_str(), hit.confidence), ("3.7.1", 60));
        let groups = |g: &str| ["".to_string(), g.to_string()];
        assert_eq!(version(r"\1?4:3", &groups("x")), "4");
        assert_eq!(version(r"\1?4:3", &groups("")), "3");
        assert_eq!(version(r"v\1", &groups("2")), "v2");
        assert!(is_cookie("_ga_*", "_ga_ABC") && is_cookie(r"connect\.sid", "connect.sid") && !is_cookie("sid", "xsid"));
    }

    #[test]
    fn plain_text_is_only_required_when_it_is() {
        assert_eq!(needle(r"wp-(?:content|includes)/").as_deref(), Some("wp-"));
        assert_eq!(needle(r"(?:foo|bar)"), None);
        assert_eq!(needle(r"(?:Foo)?x"), Some("x".into()));
        assert_eq!(needle(r"(React)+\d"), Some("react".into()));
    }

    #[test]
    fn a_wordpress_page_on_nginx() {
        let html = r#"<html><head><meta name="generator" content="WordPress 6.4.2">
            <link rel="stylesheet" href="/wp-content/themes/x/style.css">
            <script src="/wp-includes/js/jquery/jquery.min.js?ver=3.7.1"></script></head><body>Hello</body></html>"#;
        let found = detect(page(html, &[("server", "nginx/1.24.0"), ("set-cookie", "PHPSESSID=abc; path=/")]));
        assert_eq!(found["WordPress"].version, "6.4.2");
        assert_eq!(found["Nginx"].version, "1.24.0");
        assert!(found["PHP"].confidence == 100 && found["MySQL"].implied_by == Some("WordPress"));
        assert!(found.contains_key("jQuery"));
        let list = describe(found);
        let wp = list.iter().find(|f| f.value == "WordPress").unwrap();
        assert!(wp.properties.contains(&("Version".into(), "6.4.2".into())) && wp.properties[0].1.contains("CMS"));
    }

    #[test]
    fn services_named_in_dns_say_so() {
        let mut site = page("<p>Hi</p>", &[]);
        site.dns.insert("MX", vec!["1 aspmx.l.google.com.".into()]);
        let list = describe(detect(site));
        let mail = list.iter().find(|f| f.value == "Google Workspace").unwrap();
        assert!(mail.properties.iter().any(|(k, v)| k == "Notes" && v.contains("DNS records")), "{mail:?}");
    }

    #[test]
    fn a_plain_page_has_nothing_to_report() {
        let found = detect(page("<html><head><title>Hi</title></head><body><p>Nothing here.</p></body></html>", &[]));
        assert!(found.is_empty(), "{found:?}");
    }
}
