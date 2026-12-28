//! Web search through DuckDuckGo (no key) or the Brave Search API.

use reqwest::Url;
use scraper::{Html, Selector};
use serde_json::Value;

use super::{Res, text};
use crate::engine::{Ctx, encode, net_error, read, send};
use crate::expr::{apply_filter, handle, host, registrable};
use crate::model::{Found, SearchEngine};

struct Hit {
    title: String,
    url: String,
    snippet: String,
}

async fn search(ctx: &Ctx<'_>, q: &str) -> Result<Vec<Hit>, String> {
    match ctx.settings.search_engine {
        SearchEngine::DuckDuckGo => duckduckgo(ctx, q).await,
        SearchEngine::Brave => brave(ctx, q).await,
    }
}

async fn duckduckgo(ctx: &Ctx<'_>, q: &str) -> Result<Vec<Hit>, String> {
    let url = format!("https://html.duckduckgo.com/html/?q={}", encode(q));
    let resp = ctx.client.get(url).send().await.map_err(|e| net_error("DuckDuckGo", e))?;
    let status = resp.status();
    let html = String::from_utf8_lossy(&read(resp).await?).into_owned();
    // 202 plus a puzzle page: it wants to see a person. Do not try to get
    // around that; tell the user instead.
    if status.as_u16() == 202 || html.contains("anomaly-modal") {
        return Err("DuckDuckGo is limiting automated searches right now. Wait a few minutes, or add a Brave Search key in Settings.".into());
    }
    if !status.is_success() {
        return Err(format!("DuckDuckGo answered {status}."));
    }
    Ok(parse_duckduckgo(&html))
}

fn parse_duckduckgo(html: &str) -> Vec<Hit> {
    let doc = Html::parse_document(html);
    let sel = |s: &str| Selector::parse(s).expect("valid selector");
    let flat = |e: scraper::ElementRef| e.text().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    doc.select(&sel(".result:not(.result--ad)"))
        .filter_map(|r| {
            let a = r.select(&sel("a.result__a")).next()?;
            // Results link through /l/?uddg=<real address>.
            let href = Url::parse("https://duckduckgo.com").ok()?.join(a.value().attr("href")?).ok()?;
            let url = href.query_pairs().find(|(k, _)| k == "uddg").map(|(_, v)| v.into_owned()).unwrap_or_else(|| href.to_string());
            let snippet = r.select(&sel(".result__snippet")).next().map(flat).unwrap_or_default();
            Some(Hit { title: flat(a), url, snippet })
        })
        .collect()
}

async fn brave(ctx: &Ctx<'_>, q: &str) -> Result<Vec<Hit>, String> {
    let key = ctx.settings.key("search", "brave_key").ok_or("Brave Search needs an API key. Add it in Settings, or switch to DuckDuckGo.")?;
    let mut hits = Vec::new();
    for page in 0..ctx.limit().div_ceil(20).clamp(1, 5) {
        let url = format!("https://api.search.brave.com/res/v1/web/search?count=20&offset={page}&q={}", encode(q));
        let doc = send("Brave Search", ctx.client.get(url).header("X-Subscription-Token", key).header("Accept", "application/json")).await?;
        let rows = doc.pointer("/web/results").and_then(Value::as_array).cloned().unwrap_or_default();
        let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().replace("<strong>", "").replace("</strong>", "");
        hits.extend(rows.iter().map(|r| Hit { title: s(r, "title"), url: s(r, "url"), snippet: s(r, "description") }));
        if rows.len() < 20 {
            break;
        }
    }
    Ok(hits)
}

/// Social networks: affiliation type, site to search, path a profile has.
const NETWORKS: &[(&str, &str, &str)] = &[
    ("Bebo", "bebo.com", "/"),
    ("Discord", "discord.com", "/invite/"),
    ("Duolingo", "duolingo.com", "/profile/"),
    ("Facebook", "facebook.com", "/"),
    ("Flickr", "flickr.com", "/people/"),
    ("GitHub", "github.com", "/"),
    ("Instagram", "instagram.com", "/"),
    ("LinkedIn", "linkedin.com", "/in/"),
    ("Myspace", "myspace.com", "/"),
    ("OK", "ok.ru", "/"),
    ("Pinterest", "pinterest.com", "/"),
    ("Quora", "quora.com", "/profile/"),
    ("Reddit", "reddit.com", "/user/"),
    ("Snapchat", "snapchat.com", "/add/"),
    ("Strava", "strava.com", "/athletes/"),
    ("Telegram", "t.me", "/"),
    ("TikTok", "tiktok.com", "/@"),
    ("Twitch", "twitch.tv", "/"),
    ("Twitter", "x.com", "/"),
    ("Vivino", "vivino.com", "/users/"),
    ("VKontakte", "vk.com", "/"),
    ("Weibo", "weibo.com", "/"),
    ("YouTube", "youtube.com", "/@"),
];

/// Pages that sit where a profile would.
const NOT_PROFILES: &[&str] = &[
    "p", "posts", "watch", "groups", "events", "pages", "reel", "reels", "explore", "hashtag", "search", "share", "photo",
    "login", "help", "about", "status", "video", "videos", "story", "stories", "pin", "topics", "directory", "legal",
];

fn profile(network: &(&str, &str, &str), h: &Hit) -> Option<Found> {
    let u = Url::parse(&h.url).ok()?;
    let ok_host = registrable(u.host_str()?) == registrable(network.1) || (network.0 == "Twitter" && registrable(u.host_str()?) == "twitter.com");
    let path = u.path();
    let user = handle(&h.url);
    // Exactly the profile page: nothing after the user name.
    let depth = path.trim_matches('/').split('/').count();
    let expected = network.2.trim_matches('/').split('/').filter(|s| !s.is_empty() && *s != "@").count() + 1;
    if !ok_host || !path.starts_with(network.2) || depth != expected || user.is_empty() || NOT_PROFILES.contains(&user.to_lowercase().as_str()) {
        return None;
    }
    let name = h.title.split(['|', '(', '•', '·', '–']).next().unwrap_or(&h.title).split(" - ").next().unwrap_or_default().trim().to_string();
    Some(
        Found::new(&format!("Affiliation{}", network.0), if name.is_empty() { user.clone() } else { name })
            .with("Username", user)
            .with("Profile URL", &h.url)
            .with("Notes", &h.snippet),
    )
}

fn site(h: &Hit) -> Found {
    Found::new("Website", host(&h.url)).with("URL", &h.url).with("Notes", &h.title)
}
fn page(h: &Hit) -> Found {
    Found::new("URL", &h.url).with("Title", &h.title).with("Notes", &h.snippet)
}
fn document(h: &Hit) -> Found {
    Found::new("Document", if h.title.is_empty() { &h.url } else { &h.title }).with("URL", &h.url).with("Notes", &h.snippet)
}

pub async fn run(ctx: &Ctx<'_>, what: &str) -> Res {
    let v = ctx.value();
    let quoted = apply_filter("phrase", v);
    let domain = registrable(&host(v));
    if let Some(name) = what.strip_prefix("social=") {
        let n = NETWORKS.iter().find(|n| n.0 == name).ok_or("Unknown network")?;
        let q = format!("site:{}{} {}", n.1, n.2.trim_end_matches(['/', '@']), apply_filter("phrase", v.trim_start_matches('@')));
        return Ok(search(ctx, &q).await?.iter().filter_map(|h| profile(n, h)).collect());
    }
    if let Some(ext) = what.strip_prefix("filetype=") {
        let q = format!("{} filetype:{ext}", if v.contains('.') && !v.contains(' ') { format!("site:{domain}") } else { quoted });
        return Ok(search(ctx, &q).await?.iter().map(document).collect());
    }
    let all_social = || async {
        let q = format!("{} (site:linkedin.com/in OR site:facebook.com OR site:x.com OR site:instagram.com)", apply_filter("phrase", v.trim_start_matches('@')));
        search(ctx, &q).await
    };
    let in_domain = |d: &str| format!("site:{d}");
    Ok(match what {
        "social" => all_social().await?.iter().filter_map(|h| NETWORKS.iter().find_map(|n| profile(n, h))).collect(),
        "websites" => search(ctx, &quoted).await?.iter().map(site).collect(),
        "urls" => search(ctx, &quoted).await?.iter().map(page).collect(),
        "raw" => search(ctx, v).await?.iter().map(page).collect(),
        "site_urls" => search(ctx, &in_domain(&host(v))).await?.iter().map(page).collect(),
        "site_websites" => search(ctx, &in_domain(&domain)).await?.iter().map(site).collect(),
        "mentions" => search(ctx, &format!("{quoted} -site:{domain}")).await?.iter().map(site).collect(),
        "documents" => search(ctx, &format!("{} (filetype:pdf OR filetype:doc OR filetype:docx OR filetype:xls OR filetype:xlsx OR filetype:ppt OR filetype:pptx)", scope(v, &domain))).await?.iter().map(document).collect(),
        "interesting" => search(ctx, &format!("{} (filetype:log OR filetype:sql OR filetype:bak OR filetype:conf OR filetype:ini OR filetype:csv OR filetype:env)", scope(v, &domain))).await?.iter().map(document).collect(),
        "ftp" => search(ctx, &format!("intitle:\"index of\" inurl:ftp {}", scope(v, &domain))).await?.iter().map(page).collect(),
        "http_listing" => search(ctx, &format!("intitle:\"index of /\" {}", scope(v, &domain))).await?.iter().map(page).collect(),
        "pastes" => search(ctx, &format!("{quoted} (site:pastebin.com OR site:ghostbin.com OR site:rentry.co OR site:justpaste.it)")).await?.iter().map(page).collect(),
        "emails" => from_text(&search(ctx, &format!("{quoted} email")).await?, text::emails, "EmailAddress"),
        "domain_emails" => {
            let hits = search(ctx, &format!("\"@{domain}\"")).await?;
            from_text(&hits, text::emails, "EmailAddress").into_iter().filter(|f| f.value.ends_with(&domain)).collect()
        }
        "phones" => from_text(&search(ctx, &format!("{quoted} phone OR tel OR contact")).await?, text::phones, "PhoneNumber"),
        "domain_phones" => from_text(&search(ctx, &format!("site:{domain} phone OR tel OR contact")).await?, text::phones, "PhoneNumber"),
        _ => Vec::new(),
    })
}

/// Search inside a domain, or for a phrase anywhere.
fn scope(v: &str, domain: &str) -> String {
    if v.contains('.') && !v.contains(' ') { format!("site:{domain}") } else { apply_filter("phrase", v) }
}

fn from_text(hits: &[Hit], find: fn(&str) -> Vec<String>, entity: &str) -> Vec<Found> {
    hits.iter()
        .flat_map(|h| find(&format!("{} {}", h.title, h.snippet)).into_iter().map(|v| Found::new(entity, v).with("Notes", format!("Found at {}", h.url))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_duckduckgo_results() {
        let html = r#"<div class="result results_links"><h2><a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fwww.linkedin.com%2Fin%2Fjane%2Ddoe&amp;rut=1">Jane <b>Doe</b> - Engineer | LinkedIn</a></h2><a class="result__snippet">Mail jane@example.com</a></div>
            <div class="result result--ad"><a class="result__a" href="https://ad.example">Ad</a></div>"#;
        let hits = parse_duckduckgo(html);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].url, "https://www.linkedin.com/in/jane-doe");
        let li = NETWORKS.iter().find(|n| n.0 == "LinkedIn").unwrap();
        let f = profile(li, &hits[0]).unwrap();
        assert_eq!((f.entity.as_str(), f.value.as_str()), ("AffiliationLinkedIn", "Jane Doe"));
        assert_eq!(f.properties[0], ("Username".into(), "jane-doe".into()));
        assert_eq!(from_text(&hits, text::emails, "EmailAddress")[0].value, "jane@example.com");
    }

    #[test]
    fn only_profile_pages_count_as_profiles() {
        let hit = |u: &str| Hit { title: "T".into(), url: u.into(), snippet: String::new() };
        let net = |n: &str| NETWORKS.iter().find(|x| x.0 == n).unwrap();
        assert!(profile(net("Facebook"), &hit("https://www.facebook.com/jane.doe")).is_some());
        assert!(profile(net("Facebook"), &hit("https://www.facebook.com/groups/123")).is_none());
        assert!(profile(net("Twitter"), &hit("https://twitter.com/jane")).is_some());
        assert!(profile(net("Twitter"), &hit("https://x.com/jane/status/1")).is_none());
        assert!(profile(net("TikTok"), &hit("https://www.tiktok.com/@jane")).is_some());
        assert!(profile(net("Reddit"), &hit("https://www.reddit.com/user/jane/")).is_some());
        assert!(profile(net("Reddit"), &hit("https://evil.example/user/jane/")).is_none());
    }

    #[test]
    fn every_network_has_an_entity_name() {
        for (n, ..) in NETWORKS {
            assert!(n.chars().all(|c| c.is_ascii_alphanumeric()));
        }
    }
}
