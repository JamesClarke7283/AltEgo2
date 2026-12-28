//! ESPY IRBIS. A search is started, then polled until it is finished. Each
//! account has its own numbers for the kinds of search, so those are looked up
//! first. The answer's layout depends on which sources replied, so results are
//! recognised by field name instead of by path.

use std::time::Duration;

use serde_json::{Value, json};

use super::Res;
use crate::engine::{Ctx, call, encode, send};
use crate::model::Found;

const POLL: Duration = Duration::from_secs(5);
const ROUNDS: usize = 24;

/// `endpoint=words of the search's name=kind of value`; the last is optional.
pub async fn run(ctx: &Ctx<'_>, arg: &str) -> Res {
    let mut parts = arg.split('=');
    let (endpoint, name, kind) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default(), parts.next());
    let list = call(ctx, "/request-monitor/lookupid-list?key=<key:api_key>").await?;
    // It answers 404 "User not found" to a key it does not know.
    if !list.is_array() {
        return Err("ESPY did not accept this key.".into());
    }
    let id = lookup_id(&list, endpoint, name).ok_or("Your ESPY plan does not include this search.")?;
    let key = ctx.settings.key(ctx.provider.id, "api_key").ok_or("missing key")?;
    let mut body = json!({ "key": key, "value": ctx.value(), "lookupId": id });
    if let Some(kind) = kind {
        body["lookupType"] = kind.into();
    }
    let base = ctx.provider.base;
    let started = send(ctx.provider.name, ctx.client.post(format!("{base}/developer/{endpoint}")).json(&body)).await?;
    let request = started.get("id").filter(|v| v.is_number() || v.is_string()).map(|v| v.to_string().trim_matches('"').to_string());
    let request = request.ok_or_else(|| match started.get("message").and_then(Value::as_str) {
        Some(m) => format!("ESPY said: {m}"),
        None => "ESPY did not start the search.".to_string(),
    })?;
    let url = format!("{base}/request-monitor/api-usage/{}?key={}", encode(&request), encode(key));
    for _ in 0..ROUNDS {
        tokio::time::sleep(POLL).await;
        let answer = send(ctx.provider.name, ctx.client.get(&url)).await?;
        if answer.get("status").and_then(Value::as_str) != Some("progress") && !answer.is_null() {
            return Ok(records(&answer));
        }
    }
    Err("ESPY is still searching. Run this again in a few minutes.".into())
}

fn lookup_id(list: &Value, endpoint: &str, name: &str) -> Option<Value> {
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_lowercase();
    list.as_array()?
        .iter()
        .find(|l| text(l, "endPoint").ends_with(&format!("/{endpoint}")) && text(l, "lookupName").contains(&name.to_lowercase()))?
        .get("lookupId")
        .cloned()
}

fn records(answer: &Value) -> Vec<Found> {
    let mut out = Vec::new();
    for key in ["data", "apiDataEntities"] {
        if let Some(d) = answer.get(key) {
            walk(d, "", &mut out);
        }
    }
    out
}

fn text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
        Value::Number(n) => Some(n.to_string()),
        // Large numbers arrive as {"$numberLong": "…"}.
        Value::Object(o) => o.get("$numberLong").and_then(text),
        _ => None,
    }
}

/// Passwords and national id numbers are left out on purpose: they would end
/// up in saved graphs.
fn walk(v: &Value, source: &str, out: &mut Vec<Found>) {
    let o = match v {
        Value::Array(a) => return a.iter().for_each(|x| walk(x, source, out)),
        Value::Object(o) => o,
        _ => return,
    };
    let get = |names: &[&str]| names.iter().find_map(|n| o.get(*n).and_then(text));
    let mut add = |entity: &str, value: String| out.push(Found::new(entity, value).with("Source", source));

    let name = get(&["fullName", "displayName", "profileName", "friendName"]).or_else(|| {
        let part = |a: &[&str]| get(a).unwrap_or_default();
        let both = format!("{} {}", part(&["firstName", "firstname", "first"]), part(&["lastName", "lastname", "last"]));
        Some(both.trim().to_string()).filter(|n| !n.is_empty())
    });
    let profile = get(&["profileUrl", "actualMainUrl"]);
    if let (Some(name), None) = (&name, &profile) {
        add("Person", name.clone());
    }
    if let Some(url) = profile {
        let host = crate::expr::registrable(&crate::expr::host(&url));
        let entity = match host.as_str() {
            "facebook.com" => "AffiliationFacebook",
            "instagram.com" => "AffiliationInstagram",
            "linkedin.com" => "AffiliationLinkedIn",
            "twitter.com" | "x.com" => "AffiliationTwitter",
            "vk.com" => "AffiliationVKontakte",
            "ok.ru" => "AffiliationOK",
            _ => "Affiliation",
        };
        let place = ["profileCity", "profileCountry"].iter().filter_map(|k| o.get(*k).and_then(text)).collect::<Vec<_>>().join(", ");
        out.push(Found::new(entity, name.unwrap_or_else(|| crate::expr::handle(&url))).with("Profile URL", url).with("Notes", place).with("Source", source));
    }
    if let (Some(lat), Some(lon)) = (get(&["latitude", "lat"]), get(&["longitude", "lon"])) {
        let place = ["city", "region", "country"].iter().filter_map(|k| o.get(*k).and_then(text)).collect::<Vec<_>>().join(", ");
        out.push(Found::new("GPS", lat).with("Longitude", lon).with("Notes", place).with("Source", source));
    }
    for (k, v) in o {
        let entity = match k.as_str() {
            "email" | "emailAddress" | "emails" => "EmailAddress",
            "phone" | "phones" | "phoneNumber" | "e164Format" | "number" => "PhoneNumber",
            "address" | "addresses" | "streetAddress" | "display_international" => "Location",
            "companyName" | "company" | "company_name" | "organization" | "organization_name" | "isp_name" => "Company",
            "schoolName" | "school_name" | "school" => "EducationInstitution",
            "photo" | "avatar" | "profileImageUrl" | "displayImageUrl" | "profilePic" | "image" => "Image",
            "result_link" | "post_url" | "website" | "originUrl" => "URL",
            "usernames" | "nickname" | "telegramNickname" => "Alias",
            "facebookId" | "FacebookId" | "facebook_id" => "AffiliationFacebook",
            _ => "",
        };
        let values: Vec<String> = match v {
            Value::Array(a) => a.iter().filter_map(text).collect(),
            v => text(v).into_iter().collect(),
        };
        for v in values {
            let right_shape = match entity {
                "" => false,
                "EmailAddress" => v.contains('@'),
                "PhoneNumber" => v.bytes().filter(u8::is_ascii_digit).count() >= 7,
                "Image" | "URL" => v.starts_with("http"),
                _ => true,
            };
            if !right_shape {
                continue;
            }
            let found = Found::new(entity, &v).with("Source", source);
            out.push(match entity {
                "Image" => found.with("URL", v),
                "AffiliationFacebook" => found.with("User ID", &v).with("Profile URL", format!("https://www.facebook.com/{v}")),
                "URL" => found.with("Title", get(&["result_title", "title"]).unwrap_or_default()),
                _ => found,
            });
        }
        if v.is_object() || v.is_array() {
            // Sources are the first level of names under `data`.
            walk(v, if source.is_empty() { k } else { source }, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_numbers_differ_per_account() {
        let list = json!([
            {"lookupId": 124, "endPoint": "/api/developer/combined_email", "lookupName": "Guess Info - E-mail (Combo)"},
            {"lookupId": 121, "endPoint": "/api/developer/combined_email", "lookupName": "E-mail Lookup (Combo)"},
        ]);
        assert_eq!(lookup_id(&list, "combined_email", "e-mail lookup"), Some(json!(121)));
        assert_eq!(lookup_id(&list, "combined_phone", ""), None);
    }

    #[test]
    fn records_are_recognised_by_field_name() {
        let found = records(&json!({"status": "finished", "sources": [{"name": "not a person"}], "data": [
            {"pluto": [{"firstName": "Ann", "lastName": "Lee", "emailAddress": "ann@example.com", "phoneNumber": {"$numberLong": "15550100123"}, "password": "secret", "ssn": 123456789}]},
            {"fb": [{"profileName": "Ann Lee", "profileUrl": "https://www.facebook.com/ann.lee", "profileCity": "Rome"}]},
        ]}));
        let has = |e: &str, v: &str| found.iter().any(|f| f.entity == e && f.value == v);
        assert!(has("Person", "Ann Lee") && has("EmailAddress", "ann@example.com") && has("PhoneNumber", "15550100123"));
        assert!(found.iter().any(|f| f.entity == "AffiliationFacebook" && f.properties.contains(&("Source".into(), "fb".into()))));
        assert!(!format!("{found:?}").contains("secret") && !format!("{found:?}").contains("123456789") && !has("Person", "not a person"));
    }
}
