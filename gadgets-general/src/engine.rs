//! Runs a gadget: builds the request, calls the provider, maps the answer.

use std::collections::HashSet;
use std::time::Duration;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::{Client, Method, RequestBuilder};
use serde_json::Value;

use crate::expr::{apply_filter, extract};
use crate::model::*;

/// RFC 3986 unreserved characters stay as they are.
const ENCODE: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');
/// How long to wait for a provider marked `slow`.
pub(crate) const SLOW: Duration = Duration::from_secs(150);
/// Bigger answers are cut off with an error rather than eating all memory.
pub(crate) const MAX_BODY: usize = 32 * 1024 * 1024;

pub(crate) struct Ctx<'a> {
    pub client: Client,
    pub req: &'a RunRequest,
    pub provider: &'static Provider,
    pub settings: &'a Settings,
}

impl Ctx<'_> {
    pub fn value(&self) -> &str {
        self.req.value.trim()
    }
    pub fn limit(&self) -> usize {
        self.settings.limit()
    }
    /// A property, or for user names the closest thing the node has: its
    /// profile link, or a name that could be a user name.
    fn prop_or_guess(&self, name: &str) -> Option<String> {
        if let Some(v) = self.prop(name) {
            return Some(v.to_string());
        }
        if name != "Username" {
            return None;
        }
        self.prop("Profile URL")
            .map(|u| apply_filter("handle", u))
            .or_else(|| Some(self.value().to_string()).filter(|v| !v.contains(char::is_whitespace)))
            .filter(|v| !v.is_empty())
    }
    pub fn prop(&self, name: &str) -> Option<&str> {
        self.req.properties.get(name).map(|s| s.trim()).filter(|s| !s.is_empty())
    }
}

pub fn encode(v: &str) -> String {
    utf8_percent_encode(v, ENCODE).to_string()
}

pub fn md5_hex(bytes: &[u8]) -> String {
    use md5::Digest;
    md5::Md5::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha1_hex(bytes: &[u8]) -> String {
    use sha1::Digest;
    sha1::Sha1::digest(bytes).iter().map(|b| format!("{b:02X}")).collect()
}

pub(crate) fn client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(45))
        .connect_timeout(Duration::from_secs(12))
        .user_agent(concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("HTTP client: {e}"))
}

/// Run one gadget and return its results, de-duplicated and capped.
pub async fn run(req: &RunRequest, settings: &Settings) -> Result<RunOutput, String> {
    let (provider, gadget) = crate::catalog::find(&req.gadget).ok_or("Unknown gadget")?;
    if req.value.trim().is_empty() {
        return Err("This node has no value yet. Fill in its first property and try again.".into());
    }
    for k in provider.keys.iter().filter(|k| k.required) {
        if settings.key(provider.id, k.id).is_none() {
            return Err(format!("{} is not set up yet. Add this in Settings: {}.", provider.name, k.label));
        }
    }
    let ctx = Ctx { client: client()?, req, provider, settings };
    let mut found = match gadget.run {
        Run::Rest { request, output } => {
            // Rules may use the node's own value and currency.
            let output = fill(&ctx, output, Place::Rule)?;
            extract(&call(&ctx, request).await?, &output)?
        }
        Run::Native(name) => crate::native::run(&ctx, name).await?,
    };
    hide_keys(&mut found, provider, settings);
    Ok(tidy(found, req, ctx.limit()))
}

/// Some services put the caller's key into the links they return. Results end
/// up in saved graphs, so it must not stay there.
fn hide_keys(found: &mut [Found], provider: &Provider, settings: &Settings) {
    let secrets: Vec<&str> = provider.keys.iter().filter(|k| k.secret).filter_map(|k| settings.key(provider.id, k.id)).filter(|s| s.len() >= 8).collect();
    for text in found.iter_mut().flat_map(|f| f.properties.iter_mut().map(|p| &mut p.1).chain([&mut f.value])) {
        for s in &secrets {
            if text.contains(s) {
                *text = text.replace(s, "KEY");
            }
        }
    }
}

fn tidy(found: Vec<Found>, req: &RunRequest, limit: usize) -> RunOutput {
    let mut seen = HashSet::new();
    let mut results = Vec::new();
    for mut f in found {
        f.value = f.value.trim().to_string();
        if matches!(f.entity.as_str(), "DNSName" | "Domain" | "MXRecord" | "NSRecord" | "Website") {
            f.value = f.value.trim_matches('.').to_lowercase();
        }
        if f.value.is_empty() {
            continue;
        }
        // The node we started from: worth reporting only for what it adds.
        if f.entity == req.entity && f.value.eq_ignore_ascii_case(req.value.trim()) {
            if f.bare || f.properties.is_empty() {
                continue;
            }
            f.entity = MATCH.into();
        }
        // Two people can share a name, so records about people and
        // organizations are the same only if their details are too.
        let named = f.entity == MATCH || ["Person", "Organization"].iter().any(|k| crate::catalog::is_a(&f.entity, k));
        let details = if named { f.properties.clone() } else { Vec::new() };
        if f.entity == SELF || seen.insert((f.entity.clone(), f.value.to_lowercase(), details)) {
            results.push(f);
        }
    }
    let truncated = results.len() > limit;
    results.truncate(limit);
    RunOutput { results, truncated }
}

// ------------------------------------------------------------- requests

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Url,
    Json,
    Plain,
    /// Inside an output rule, whose own syntax must survive.
    Rule,
}

/// Replace every `<…>` placeholder.
fn fill(ctx: &Ctx, template: &str, place: Place) -> Result<String, String> {
    let (mut out, mut rest) = (String::new(), template);
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let close = rest[open..].find('>').ok_or("unclosed placeholder")? + open;
        let mut parts = rest[open + 1..close].split('|');
        let name = parts.next().unwrap_or_default();
        let raw_value = if name == "value" {
            ctx.value().to_string()
        } else if name == "entity" {
            ctx.req.entity.clone()
        } else if name == "limit" {
            ctx.limit().min(100).to_string()
        } else if let Some(p) = name.strip_prefix("prop:") {
            ctx.prop_or_guess(p).ok_or_else(|| format!("Fill in “{p}” on this node first."))?
        } else if let Some(k) = name.strip_prefix("key:") {
            // `<key:host=example.org>` falls back to a default.
            let (k, default) = k.split_once('=').map_or((k, None), |(k, d)| (k, Some(d)));
            ctx.settings.key(ctx.provider.id, k).or(default).ok_or("missing key")?.to_string()
        } else {
            return Err(format!("unknown placeholder <{name}>"));
        };
        let mut raw = false;
        let v = parts.fold(raw_value, |v, f| {
            raw = f == "raw";
            apply_filter(f, &v)
        });
        out.push_str(&match place {
            Place::Url if !raw => encode(&v),
            Place::Json => {
                let quoted = Value::String(v).to_string();
                quoted[1..quoted.len() - 1].to_string()
            }
            Place::Rule => v.replace(['{', '}', '\'', '|', ';', '~'], ""),
            _ => v,
        });
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

struct Built {
    method: Method,
    url: String,
    json: Option<Value>,
    form: Option<String>,
}

fn build(ctx: &Ctx, request: &str) -> Result<Built, String> {
    let (line, body) = match request.split_once(" << ") {
        Some((l, b)) => (l.trim(), Some(b.trim())),
        None => (request.trim(), None),
    };
    let (method, target) = match line.split_once(' ') {
        // A space can also sit inside a placeholder: `/x/<prop:Scan ID>`.
        Some((m, t)) if m.bytes().all(|b| b.is_ascii_uppercase()) => (Method::from_bytes(m.as_bytes()).map_err(|e| e.to_string())?, t),
        _ => (Method::GET, line),
    };
    let base = if target.starts_with(['/', '&', '?']) { fill(ctx, ctx.provider.base, Place::Plain)? } else { String::new() };
    let mut url = format!("{}{}", base.trim_end_matches('/'), fill(ctx, target, Place::Url)?);
    if !ctx.provider.query.is_empty() {
        // Optional keys: leave the parameter out when there is no key.
        if let Ok(q) = fill(ctx, ctx.provider.query, Place::Url) {
            url.push(if url.contains('?') { '&' } else { '?' });
            url.push_str(&q);
        }
    }
    let (mut json, mut form) = (None, None);
    match body {
        Some(b) if b.starts_with(['{', '[']) => {
            let filled = fill(ctx, b, Place::Json)?;
            json = Some(serde_json::from_str(&filled).map_err(|e| format!("request body: {e}"))?);
        }
        Some(b) => form = Some(fill(ctx, b, Place::Url)?),
        None => {}
    }
    Ok(Built { method, url, json, form })
}

/// The URL every REST gadget would call, for checking the catalogue against
/// the live services. Native gadgets are skipped.
pub fn request_urls(settings: &Settings, sample: impl Fn(&str) -> RunRequest) -> Vec<(String, String, String, String)> {
    let mut out = Vec::new();
    for p in crate::catalog::providers() {
        for g in p.gadgets {
            let Run::Rest { request, .. } = g.run else { continue };
            let req = sample(g.inputs.split(' ').next().unwrap_or("*"));
            let Ok(client) = client() else { continue };
            let ctx = Ctx { client, req: &req, provider: p, settings };
            match build(&ctx, request) {
                Ok(b) => out.push((
                    g.id(p),
                    b.method.to_string(),
                    b.url,
                    b.json.map(|j| j.to_string()).or(b.form).unwrap_or_default(),
                )),
                Err(e) => out.push((g.id(p), "ERR".into(), e, String::new())),
            }
        }
    }
    out
}

async fn authorize(ctx: &Ctx<'_>, mut rb: RequestBuilder) -> Result<RequestBuilder, String> {
    let p = ctx.provider;
    for (name, template) in p.headers {
        // A header whose optional key is missing is simply not sent.
        if let Ok(v) = fill(ctx, template, Place::Plain) {
            rb = rb.header(*name, v);
        }
    }
    let basic = |rb: RequestBuilder| match p.basic.map(|(u, pw)| (fill(ctx, u, Place::Plain), fill(ctx, pw, Place::Plain))) {
        Some((Ok(u), Ok(pw))) => rb.basic_auth(u, Some(pw)),
        _ => rb,
    };
    // With a login step, the user name and password go to that step only.
    let Some(o) = p.oauth else { return Ok(basic(rb)) };
    let login = ctx.client.post(fill(ctx, o.token_url, Place::Plain)?);
    let login = if o.form.starts_with('{') {
        let body: Value = serde_json::from_str(&fill(ctx, o.form, Place::Json)?).map_err(|e| format!("login body: {e}"))?;
        login.json(&body)
    } else {
        login.header("Content-Type", "application/x-www-form-urlencoded").body(fill(ctx, o.form, Place::Url)?)
    };
    let doc = send(p.name, basic(login)).await?;
    let token = ["access_token", "access", "token", "result"].iter().find_map(|k| doc.get(k)?.as_str());
    rb = rb.bearer_auth(token.ok_or_else(|| format!("{} did not accept the login.", p.name))?);
    Ok(rb)
}

pub(crate) async fn call(ctx: &Ctx<'_>, request: &str) -> Result<Value, String> {
    perform(ctx, build(ctx, request)?).await
}

/// Like [`call`], with a body made in code.
pub(crate) async fn call_with(ctx: &Ctx<'_>, request: &str, body: Value) -> Result<Value, String> {
    let mut b = build(ctx, request)?;
    b.json = Some(body);
    perform(ctx, b).await
}

async fn perform(ctx: &Ctx<'_>, mut b: Built) -> Result<Value, String> {
    let signature = match ctx.provider.sign {
        Some(kind) => {
            let key = |k: &str| ctx.settings.key(ctx.provider.id, k).ok_or("missing key");
            crate::sign::sign(kind, key("id")?, key("secret")?, b.method.as_str(), &mut b.url, std::time::SystemTime::now())?
        }
        None => Vec::new(),
    };
    let mut rb = ctx.client.request(b.method, &b.url);
    if ctx.provider.slow {
        rb = rb.timeout(SLOW);
    }
    for (name, value) in signature {
        rb = rb.header(name, value);
    }
    if !ctx.provider.headers.iter().any(|h| h.0 == "Accept") {
        rb = rb.header("Accept", "application/json");
    }
    if let Some(j) = b.json {
        rb = rb.json(&j);
    }
    if let Some(f) = b.form {
        rb = rb.header("Content-Type", "application/x-www-form-urlencoded").body(f);
    }
    send(ctx.provider.name, authorize(ctx, rb).await?).await
}

/// Send, check the status and parse JSON (or one JSON value per line).
pub(crate) async fn send(who: &str, rb: RequestBuilder) -> Result<Value, String> {
    let resp = rb.send().await.map_err(|e| net_error(who, e))?;
    let status = resp.status();
    let body = read(resp).await?;
    if !status.is_success() {
        let hint = match status.as_u16() {
            // Most APIs use 404 for "nothing known about this".
            404 => return Ok(Value::Null),
            401 | 403 => " The key may be wrong, or your plan may not include this lookup.",
            402 => " Your plan or credit does not cover this lookup.",
            429 => " You have hit the rate limit; try again later.",
            _ => "",
        };
        return Err(format!("{who} answered {status}.{hint}{}", detail(&body)));
    }
    let text = String::from_utf8_lossy(&body);
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return Ok(Value::Null);
    }
    if let Ok(v) = serde_json::from_str(text) {
        return match soft_error(&v) {
            Some(e) => Err(format!("{who} said: {e}")),
            None => Ok(v),
        };
    }
    let lines: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    if lines.is_empty() { Err(format!("{who} did not return JSON.{}", detail(&body))) } else { Ok(Value::Array(lines)) }
}

/// Some APIs report failure with a 200. Without this a bad key would look like
/// "nothing found".
fn soft_error(v: &Value) -> Option<String> {
    let text = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string);
    let failed = v.get("success") == Some(&Value::Bool(false)) || v.get("ok") == Some(&Value::Bool(false));
    if failed {
        let nested = v.get("error").and_then(|e| e.get("info").or(e.get("message")).or(e.get("type"))).and_then(Value::as_str);
        return Some(nested.map(str::to_string).or(text("message")).or(text("error")).or(text("description")).unwrap_or("the lookup failed".into()));
    }
    if text("message").as_deref() == Some("NOTOK") {
        return text("result").or(Some("the lookup failed".into()));
    }
    if text("stat").as_deref() == Some("fail") {
        return text("message");
    }
    // Criminal IP puts the HTTP status in the body.
    if v.get("status").and_then(Value::as_u64).is_some_and(|s| (400..600).contains(&s))
        && let Some(e) = text("message")
    {
        return Some(e);
    }
    // An answer can carry both data and warnings; only the latter alone is a failure.
    if v.get("data").is_none_or(Value::is_null)
        && let Some(e) = v.pointer("/errors/0/message").and_then(Value::as_str)
    {
        return Some(e.to_string());
    }
    let nested = ["/error/error_msg", "/Errors/0/Message"].iter().find_map(|p| v.pointer(p)?.as_str());
    nested.filter(|s| !s.is_empty()).map(str::to_string).or(text("error_message"))
}

/// A short message from an error body, when it has one.
fn detail(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body);
    let from_json = serde_json::from_str::<Value>(&text).ok().and_then(|v| {
        ["message", "error", "detail", "error_message", "msg", "reason", "errors", "title"].iter().find_map(|k| {
            let e = v.get(k)?;
            let e = if e.is_array() { e.get(0)? } else { e };
            e.as_str().or_else(|| e.get("message")?.as_str()).or_else(|| e.get("detail")?.as_str()).map(str::to_string)
        })
    });
    let msg = from_json.unwrap_or_else(|| if text.contains('<') { String::new() } else { text.trim().to_string() });
    let msg: String = msg.chars().take(200).collect();
    if msg.is_empty() { msg } else { format!(" It said: {msg}") }
}

/// Never include the URL: it can hold an API key.
pub(crate) fn net_error(who: &str, e: reqwest::Error) -> String {
    let e = e.without_url();
    if e.is_timeout() {
        format!("{who} did not answer in time.")
    } else if e.is_connect() {
        format!("Could not connect to {who}.")
    } else {
        format!("{who}: {e}")
    }
}

pub(crate) async fn read(mut resp: reqwest::Response) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("Download failed: {}", e.without_url()))? {
        if body.len() + chunk.len() > MAX_BODY {
            return Err("The answer is too large to process.".into());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Request a page or file, whatever the site makes of it.
pub(crate) async fn open(ctx: &Ctx<'_>, url: &str) -> Result<reqwest::Response, String> {
    let url = if url.contains("://") { url.to_string() } else { format!("http://{url}") };
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("Only http and https addresses can be opened.".into());
    }
    ctx.client.get(&url).send().await.map_err(|e| net_error("The site", e))
}

/// Download a page or file.
pub(crate) async fn fetch(ctx: &Ctx<'_>, url: &str) -> Result<(String, Vec<u8>), String> {
    let resp = open(ctx, url).await?;
    if !resp.status().is_success() {
        return Err(format!("The site answered {}.", resp.status()));
    }
    let landed = resp.url().to_string();
    Ok((landed, read(resp).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_escaped_for_where_they_go() {
        let provider = &crate::catalog::providers()[0];
        let mut settings = Settings::default();
        settings.keys.insert(format!("{}.k", provider.id), "s3cret&x".into());
        let req = RunRequest { value: "a \"b\"/c".into(), ..Default::default() };
        let ctx = Ctx { client: client().unwrap(), req: &req, provider, settings: &settings };
        assert_eq!(fill(&ctx, "x/<value>?k=<key:k>", Place::Url).unwrap(), "x/a%20%22b%22%2Fc?k=s3cret%26x");
        assert_eq!(fill(&ctx, "<value|raw>", Place::Url).unwrap(), "a \"b\"/c");
        assert_eq!(fill(&ctx, r#"{"q":"<value>"}"#, Place::Json).unwrap(), r#"{"q":"a \"b\"/c"}"#);
        assert!(fill(&ctx, "<prop:City>", Place::Url).is_err());
    }

    #[test]
    fn keys_are_removed_from_results() {
        let provider = crate::catalog::providers().into_iter().find(|p| p.id == "opendatabot").unwrap();
        let mut settings = Settings::default();
        settings.keys.insert("opendatabot.api_key".into(), "s3cret-key".into());
        let mut found = vec![Found::new("URL", "https://x.example/?k=s3cret-key").with("Source", "a s3cret-key b")];
        hide_keys(&mut found, provider, &settings);
        assert_eq!(found, [Found::new("URL", "https://x.example/?k=KEY").with("Source", "a KEY b")]);
    }

    #[test]
    fn results_are_deduplicated_and_capped() {
        let req = RunRequest { entity: "Domain".into(), value: "example.com".into(), ..Default::default() };
        let found = vec![
            Found::new("Domain", "EXAMPLE.com."),
            Found::new("DNSName", "a.example.com."),
            Found::new("DNSName", "A.example.com"),
            Found::new("DNSName", "b.example.com"),
        ];
        let out = tidy(found, &req, 1);
        assert_eq!(out.results, vec![Found::new("DNSName", "a.example.com")]);
        assert!(out.truncated);
    }

    #[test]
    fn records_with_the_nodes_own_name_are_offered_as_matches() {
        let req = RunRequest { entity: "Person".into(), value: "Jane Roe".into(), ..Default::default() };
        let found = vec![
            Found::new("Person", "Jane Roe"),
            Found::new("Person", "Jane Roe").with("Record ID", "1"),
            Found::new("Person", "Jane Roe").with("Record ID", "1"),
            Found::new("Person", "jane roe").with("Record ID", "2"),
        ];
        let out = tidy(found, &req, 10).results;
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|f| f.entity == MATCH));
    }

    /// Made-up answers in the documented shapes of services that cannot be
    /// tried without a contract.
    #[test]
    fn commercial_services_are_read_correctly() {
        use serde_json::json;
        let check = |id: &str, entity: &str, value: &str, answer: Value, want: &[(&str, &str)]| {
            let (provider, gadget) = crate::catalog::find(id).unwrap_or_else(|| panic!("{id}"));
            let Run::Rest { output, .. } = gadget.run else { panic!("{id}") };
            let req = RunRequest { gadget: id.into(), entity: entity.into(), value: value.into(), ..Default::default() };
            let settings = Settings::default();
            let ctx = Ctx { client: client().unwrap(), req: &req, provider, settings: &settings };
            let found = tidy(extract(&answer, &fill(&ctx, output, Place::Rule).unwrap()).unwrap(), &req, 100).results;
            for (e, v) in want {
                assert!(found.iter().any(|f| f.entity == *e && f.value == *v), "{id}: no {e} {v} in {found:?}");
            }
            found
        };
        let f = check("shadowdragon/accounts/Alias", "Alias", "ann",
            json!({"Example": [{"url": "https://www.example.com/ann", "name": "Ann", "avatar_url": "https://example.com/a.png"}]}),
            &[("Affiliation", "https://www.example.com/ann"), ("Image", "https://example.com/a.png")]);
        assert!(f[0].properties.contains(&("Network".into(), "example.com".into())), "{f:?}");
        check("socradar/indicator-details/Domain", "Domain", "example.com",
            json!({"data": {"details": {"ioc_signal_strength": "Strong", "country_name": "France"}}}), &[(SELF, "example.com")]);
        check("hyas/sample-details/Hash", "Hash", "ab12", json!({"md5": "cd34", "scan_results": [{"av_name": "X", "malware_family": "Emo"}]}),
            &[("MalwareFamily", "Emo"), ("Hash", "cd34")]);
        check("hyas/device-locations/IPv4Address", "IPv4Address", "192.0.2.1", json!([{"latitude": 1.5, "longitude": -2, "datetime": "2024-01-01"}]), &[("GPS", "1.5, -2")]);
        check("threatconnect/groups-and-tags/Domain", "Domain", "example.com",
            json!({"data": [{"associatedGroups": {"data": [{"type": "Intrusion Set", "name": "Group 1"}, {"type": "Report", "name": "R"}]}, "tags": {"data": [{"name": "t"}]}}]}),
            &[("Gang", "Group 1"), ("Document", "R"), ("Tag", "t")]);
        check("mandiant/actors--malware-and-campaigns/Domain", "Domain", "example.com",
            json!({"indicators": [{"attributed_associations": [{"type": "threat-actor", "name": "A1"}, {"type": "malware", "name": "M1"}]}]}), &[("Gang", "A1"), ("Malware", "M1")]);
        check("darkowl/about-this-actor/Alias", "Alias", "zed", json!({"name": "zed", "aliases": ["zee"], "countries": ["Peru"]}), &[("Alias", "zee"), ("Country", "Peru")]);
        check("vysion/dark-web-pages/Phrase", "Phrase", "x",
            json!({"data": {"hits": [{"page": {"id": "1", "pageTitle": "T", "url": {"networkProtocol": "http", "domainName": "a.onion", "path": "/b"}}}]}}), &[("Document", "T")]);
        check("silobreaker/people-and-organizations-mentioned-with-it/*", "Phrase", "x",
            json!({"Items": [{"Extras": {"RelatedEntities": {"Items": [{"Type": "Person", "Description": "Ann Lee"}, {"Type": "City", "Description": "Rome"}]}}}]}), &[("Person", "Ann Lee")]);
        check("orbis/shareholders/Organization", "Company", "Acme", json!({"Data": [{"NAME": "Acme", "SH_NAME": ["Holding A", "Holding B"]}]}), &[("Organization", "Holding A"), ("Organization", "Holding B")]);
        check("crystal/senders/BTCTransaction", "ETHTransaction", "0x1", json!({"data": {"inputs": [{"address": "0x2", "amount": 5, "owner": {"name": "Shop"}}]}}), &[("ETHAddress", "0x2")]);
        check("intel471/find-this-actor/Alias", "Alias", "zed", json!({"actors": [{"handles": ["zed", "z3d"], "forum": {"title": "F"}}]}), &[("Alias", "z3d"), ("OnlineGroup", "F")]);
        // Repeating the node with only the source's name is not a match.
        let f = check("pipl/contact-details/EmailAddress", "EmailAddress", "a@example.com",
            json!({"person": {"emails": [{"address": "a@example.com"}, {"address": "b@example.com"}]}}), &[("EmailAddress", "b@example.com")]);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].properties, [("Source".to_string(), "Pipl".to_string())]);
        check("crowdstrike/your-devices-that-contacted-it/Domain", "Domain", "example.com", json!({"resources": ["d1"]}), &[("Device", "d1")]);
    }

    #[test]
    fn failures_sent_with_status_200_are_errors() {
        use serde_json::json;
        for v in [
            json!({"success": false, "message": "bad key"}),
            json!({"success": false, "error": {"info": "bad key"}}),
            json!({"status": "0", "message": "NOTOK", "result": "bad key"}),
            json!({"stat": "fail", "message": "bad key"}),
            json!({"status": 403, "message": "bad key"}),
            json!({"error": {"error_code": 5, "error_msg": "bad key"}}),
            json!({"Errors": [{"Message": "bad key"}]}),
            json!({"errors": [{"code": "UNAUTHORIZED", "message": "bad key"}]}),
            json!({"status": "REQUEST_DENIED", "error_message": "bad key"}),
        ] {
            assert_eq!(soft_error(&v).as_deref(), Some("bad key"), "{v}");
        }
        for v in [json!([]), json!({"message": "OK", "result": []}), json!({"success": true}), json!({"status": 200, "message": "api success"}), json!({"Errors": []}), json!({"data": [1], "errors": [{"message": "partial"}]})] {
            assert_eq!(soft_error(&v), None, "{v}");
        }
    }

    #[test]
    fn settings_view_never_contains_values() {
        let mut s = Settings::default();
        s.keys.insert("shodan.api_key".into(), "topsecret".into());
        let json = serde_json::to_string(&s.view()).unwrap();
        assert!(json.contains("shodan.api_key") && !json.contains("topsecret"));
    }
}
