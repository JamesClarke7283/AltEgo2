//! Reading web pages. Every gadget here contacts the site itself.

use std::collections::{BTreeSet, VecDeque};

use regex::Regex;
use reqwest::Url;
use scraper::{Html, Selector};

use super::{Res, text};
use crate::engine::{Ctx, fetch};
use crate::expr::{host, registrable};
use crate::model::{Found, SELF};

/// Pages one mirror run may open.
const MIRROR_PAGES: usize = 20;

fn attrs(doc: &Html, selector: &str, attr: &str) -> Vec<String> {
    let sel = Selector::parse(selector).expect("valid selector");
    doc.select(&sel).filter_map(|e| e.value().attr(attr)).map(|s| s.trim().to_string()).collect()
}

fn links(doc: &Html, base: &Url, selector: &str, attr: &str) -> Vec<Url> {
    attrs(doc, selector, attr).iter().filter_map(|h| base.join(h).ok()).filter(|u| matches!(u.scheme(), "http" | "https")).collect()
}

fn title(doc: &Html) -> Option<String> {
    let sel = Selector::parse("title").expect("valid selector");
    let t = doc.select(&sel).next()?.text().collect::<String>();
    Some(t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty())
}

/// Visible text only: script bodies are full of number runs that look like
/// phone numbers.
fn visible(html: &str) -> String {
    let no_code = Regex::new(r"(?is)<(script|style|noscript|svg)\b.*?</(script|style|noscript|svg)>").expect("valid pattern").replace_all(html, " ").into_owned();
    Html::parse_document(&no_code).root_element().text().collect::<Vec<_>>().join(" ")
}

const TRACKERS: &[(&str, &str)] = &[
    ("Google Analytics", r"\bUA-\d{4,10}-\d{1,4}\b"),
    ("Google Analytics 4", r"\bG-[A-Z0-9]{8,12}\b"),
    ("Google Tag Manager", r"\bGTM-[A-Z0-9]{5,9}\b"),
    ("Google Ads", r"\bAW-\d{8,12}\b"),
    ("Google AdSense", r"\b(?:ca-)?pub-\d{12,18}\b"),
    ("Meta Pixel", r#"fbq\(\s*['"]init['"]\s*,\s*['"](\d{10,20})['"]"#),
    ("Hotjar", r"hjid\s*[:=]\s*(\d{5,9})"),
    ("Yandex Metrica", r"ym\(\s*(\d{6,10})\s*,"),
    ("Microsoft Clarity", r#"clarity\.ms/tag/([a-z0-9]{8,12})"#),
    ("New Relic", r"NRJS-[a-f0-9]{19}"),
];

fn trackers(html: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for (kind, re) in TRACKERS {
        for c in Regex::new(re).expect("valid pattern").captures_iter(html) {
            let id = c.get(1).or(c.get(0)).map_or("", |m| m.as_str());
            out.push(Found::new("UniqueIdentifier", id).with("Kind", *kind));
        }
    }
    out
}

pub async fn page(ctx: &Ctx<'_>, what: &str) -> Res {
    let (landed, body) = fetch(ctx, ctx.value()).await?;
    let html = String::from_utf8_lossy(&body).into_owned();
    let base = Url::parse(&landed).map_err(|e| e.to_string())?;
    let own = registrable(&host(&landed));
    let doc = Html::parse_document(&html);
    Ok(match what {
        "title" => title(&doc).map(|t| Found::new("WebTitle", t).with("URL", landed)).into_iter().collect(),
        "emails" => text::emails(&html).into_iter().map(|e| Found::new("EmailAddress", e).with("Source", &landed)).collect(),
        "phones" => {
            let tel = attrs(&doc, "a[href^='tel:']", "href").into_iter().map(|t| t.trim_start_matches("tel:").to_string());
            tel.chain(text::phones(&visible(&html))).map(|p| Found::new("PhoneNumber", p).with("Notes", format!("Found on {landed}"))).collect()
        }
        "links" => links(&doc, &base, "a[href]", "href").into_iter().map(|u| Found::new("URL", u.to_string())).collect(),
        "websites" => links(&doc, &base, "a[href]", "href")
            .iter()
            .filter_map(|u| u.host_str())
            .filter(|h| registrable(h) != own)
            .map(|h| Found::new("Website", h))
            .collect(),
        "images" => {
            let mut urls = links(&doc, &base, "img[src]", "src");
            urls.extend(links(&doc, &base, "meta[property='og:image']", "content"));
            // An Image node shows its first property, so name it after the file.
            urls.into_iter()
                .map(|u| Found::new("Image", u.path().rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("image")).with("URL", u.to_string()))
                .collect()
        }
        "trackers" => trackers(&html),
        "tech" => technologies(&html, &doc),
        "regex" => {
            let pattern = ctx.prop("Pattern").ok_or("Enter a pattern to look for.")?;
            let re = Regex::new(pattern).map_err(|e| format!("The pattern is not valid: {e}"))?;
            re.find_iter(&html).map(|m| Found::new("Phrase", m.as_str()).with("Source", &landed)).collect()
        }
        w => text::find(w, &visible(&html)),
    })
}

/// A few platforms that are easy to recognise from markup.
fn technologies(html: &str, doc: &Html) -> Vec<Found> {
    const SIGNS: &[(&str, &str, &str)] = &[
        ("wp-content/", "WordPress", "CMS"), ("Drupal.settings", "Drupal", "CMS"), ("/media/jui/", "Joomla", "CMS"),
        ("cdn.shopify.com", "Shopify", "E-commerce"), ("static.wixstatic.com", "Wix", "Site builder"),
        ("squarespace.com", "Squarespace", "Site builder"), ("webflow.", "Webflow", "Site builder"),
        ("/_next/", "Next.js", "Framework"), ("/_nuxt/", "Nuxt", "Framework"), ("data-reactroot", "React", "Library"),
        ("ng-version", "Angular", "Framework"), ("jquery", "jQuery", "Library"), ("bootstrap", "Bootstrap", "Library"),
        ("cdn-cgi/", "Cloudflare", "CDN"), ("cloudfront.net", "Amazon CloudFront", "CDN"), ("js.stripe.com", "Stripe", "Payments"),
        ("js.hs-scripts.com", "HubSpot", "Marketing"), ("recaptcha", "reCAPTCHA", "Security"),
    ];
    let mut out: Vec<Found> =
        SIGNS.iter().filter(|(s, ..)| html.contains(s)).map(|(_, n, c)| Found::new("BuiltWithTechnology", *n).with("Category", *c)).collect();
    out.extend(attrs(doc, "meta[name='generator']", "content").into_iter().map(|g| Found::new("BuiltWithTechnology", g).with("Category", "Generator")));
    out
}

/// Follow links inside the site and collect addresses or outside links.
pub async fn mirror(ctx: &Ctx<'_>, what: &str) -> Res {
    let start = if ctx.value().contains("://") { ctx.value().to_string() } else { format!("https://{}/", ctx.value()) };
    let own = registrable(&host(&start));
    let mut queue = VecDeque::from([start.clone()]);
    let mut seen = BTreeSet::from([start]);
    let (mut out, mut opened, mut first_error) = (Vec::new(), 0, None);
    while let Some(url) = queue.pop_front() {
        if opened >= MIRROR_PAGES {
            break;
        }
        opened += 1;
        let (landed, body) = match fetch(ctx, &url).await {
            Ok(x) => x,
            Err(e) => {
                first_error.get_or_insert(e);
                continue;
            }
        };
        let html = String::from_utf8_lossy(&body).into_owned();
        let Ok(base) = Url::parse(&landed) else { continue };
        if what == "emails" {
            out.extend(text::emails(&html).into_iter().map(|e| Found::new("EmailAddress", e).with("Source", &landed)));
        }
        for mut u in links(&Html::parse_document(&html), &base, "a[href]", "href") {
            u.set_fragment(None);
            if registrable(&host(u.as_str())) == own {
                let ext = u.path().rsplit('.').next().unwrap_or_default().to_lowercase();
                let is_page = !["pdf", "jpg", "jpeg", "png", "gif", "zip", "doc", "docx", "xls", "xlsx", "mp4", "mp3", "exe"].contains(&ext.as_str());
                if is_page && seen.insert(u.to_string()) {
                    queue.push_back(u.to_string());
                }
            } else if what == "external" {
                out.push(Found::new("URL", u.to_string()).with("Notes", format!("Linked from {landed}")));
            }
        }
    }
    match first_error {
        Some(e) if out.is_empty() && opened == 1 => Err(e),
        _ => Ok(out),
    }
}

/// What a public profile page says about itself in its preview tags.
pub async fn profile(ctx: &Ctx<'_>) -> Res {
    let url = text::profile_url(ctx)?;
    let (landed, body) = fetch(ctx, &url).await?;
    let doc = Html::parse_document(&String::from_utf8_lossy(&body));
    let meta = |name: &str| {
        attrs(&doc, &format!("meta[property='og:{name}']"), "content")
            .into_iter()
            .chain(attrs(&doc, &format!("meta[name='{name}']"), "content"))
            .find(|s| !s.is_empty())
            .unwrap_or_default()
    };
    let (name, about, image) = (meta("title"), meta("description"), meta("image"));
    if name.is_empty() && about.is_empty() {
        return Err("The page has no public details. The site may require a login.".into());
    }
    let mut out = vec![Found::new(SELF, name.clone()).with("Display Name", name).with("About", about.clone()).with("Profile URL", landed)];
    if !image.is_empty() {
        out.push(Found::new("Image", "Profile picture").with("URL", image));
    }
    out.extend(["emails", "urls", "mentions", "hashtags"].iter().flat_map(|w| text::find(w, &about)));
    Ok(out)
}

/// Public preview of a Telegram channel (t.me/s/…).
pub async fn telegram(ctx: &Ctx<'_>) -> Res {
    let name = crate::expr::handle(ctx.prop("Username").or(ctx.prop("Profile URL")).unwrap_or(ctx.value()));
    let (_, body) = fetch(ctx, &format!("https://t.me/s/{}", crate::engine::encode(&name))).await?;
    let html = String::from_utf8_lossy(&body).into_owned();
    let doc = Html::parse_document(&html);
    let sel = |s: &str| Selector::parse(s).expect("valid selector");
    let flat = |e: scraper::ElementRef| e.text().collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = Vec::new();
    for m in doc.select(&sel(".tgme_widget_message")) {
        let Some(t) = m.select(&sel(".tgme_widget_message_text")).next().map(flat).filter(|t| !t.is_empty()) else { continue };
        let short: String = t.chars().take(120).collect();
        let date = m.select(&sel("time[datetime]")).next().and_then(|e| e.value().attr("datetime")).unwrap_or_default();
        let link = m.value().attr("data-post").map(|p| format!("https://t.me/{p}")).unwrap_or_default();
        out.push(Found::new("Phrase", short).with("Source", link).with("Notes", format!("{date} {t}")));
    }
    if out.is_empty() {
        return Err("No public posts. This may be a private channel, a group or a person.".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_parsing() {
        let html = r#"<html><head><title> Hello
            there </title><script>var n="555-123-4567"; gtag('config','G-ABCDEF1234'); fbq('init', '1234567890123');</script></head>
            <body><a href="/a#x">in</a><a href="https://other.example/b">out</a> Call 555-765-4321</body></html>"#;
        let doc = Html::parse_document(html);
        let base = Url::parse("https://site.example/dir/").unwrap();
        assert_eq!(title(&doc).unwrap(), "Hello there");
        assert_eq!(links(&doc, &base, "a[href]", "href")[0].as_str(), "https://site.example/a#x");
        assert_eq!(text::phones(&visible(html)), ["555-765-4321"]);
        let ids: Vec<_> = trackers(html).into_iter().map(|f| f.value).collect();
        assert_eq!(ids, ["G-ABCDEF1234", "1234567890123"]);
    }
}
