//! Runs a transform on a server that speaks Maltego's open XML protocol, so
//! transforms people host themselves work here too. The node goes out as one
//! entity; the entities that come back become results.

use std::fmt::Write;

use roxmltree::{Document, Node};

use super::Res;
use crate::engine::{Ctx, encode, net_error, read};
use crate::model::{Found, RunRequest};

pub async fn run(ctx: &Ctx<'_>) -> Res {
    let server = ctx.settings.key(ctx.provider.id, "server").ok_or("missing server")?;
    if !server.starts_with("http://") && !server.starts_with("https://") {
        return Err("The server address must start with http:// or https://.".into());
    }
    let name = ctx.prop("Transform").ok_or("Enter the transform's name.")?;
    let url = format!("{}/run/{}", server.trim_end_matches('/'), encode(name));
    let settings = ctx.settings.key(ctx.provider.id, "settings").unwrap_or_default();
    let body = request_xml(ctx.req, settings, ctx.limit());
    let resp = ctx.client.post(url).timeout(crate::engine::SLOW).header("Content-Type", "text/xml").body(body).send().await.map_err(|e| net_error("The transform server", e))?;
    let status = resp.status();
    let text = String::from_utf8_lossy(&read(resp).await?).into_owned();
    match status.as_u16() {
        404 => Err(format!("The server has no transform called “{name}”.")),
        _ if !status.is_success() => Err(format!("The transform server answered {status}.")),
        _ => parse(&text),
    }
}

fn escape(s: &str) -> String {
    // Control characters are not allowed in XML at all.
    let s: String = s.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect();
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn field(out: &mut String, name: &str, value: &str) {
    let _ = write!(out, r#"<Field Name="{0}" DisplayName="{0}">{1}</Field>"#, escape(name), escape(value));
}

fn request_xml(req: &RunRequest, settings: &str, limit: usize) -> String {
    let mut fields = String::new();
    for (k, v) in req.properties.iter().filter(|(k, v)| !v.trim().is_empty() && *k != "Transform") {
        field(&mut fields, &k.to_lowercase(), v);
    }
    let mut options = String::new();
    for (k, v) in settings.split(';').filter_map(|s| s.split_once('=')) {
        field(&mut options, k.trim(), v.trim());
    }
    format!(
        r#"<MaltegoMessage><MaltegoTransformRequestMessage><Entities><Entity Type="{}"><AdditionalFields>{fields}</AdditionalFields><Value>{}</Value><Weight>0</Weight></Entity></Entities><Limits SoftLimit="{limit}" HardLimit="{limit}"/><TransformFields>{options}</TransformFields></MaltegoTransformRequestMessage></MaltegoMessage>"#,
        type_out(&req.entity),
        escape(req.value.trim()),
    )
}

fn type_out(entity: &str) -> String {
    match entity.strip_prefix("Affiliation").filter(|n| !n.is_empty()) {
        Some(network) => format!("maltego.affiliation.{network}"),
        None => format!("maltego.{entity}"),
    }
}

/// `maltego.affiliation.Twitter` to `AffiliationTwitter`; types of other
/// makers keep their last part. The frontend turns unknown ones into notes.
fn type_in(kind: &str) -> String {
    let last = kind.rsplit('.').next().unwrap_or(kind);
    if kind.to_lowercase().starts_with("maltego.affiliation.") {
        return format!("Affiliation{last}");
    }
    match last {
        "hashtag" => "Hashtag".into(),
        "image" => "Image".into(),
        _ => last.to_string(),
    }
}

fn parse(text: &str) -> Res {
    // Document types are refused, so entities cannot be used to blow up memory.
    let doc = Document::parse(text.trim_start_matches('\u{feff}').trim()).map_err(|_| "The transform server did not return a valid answer.")?;
    let named = |tag: &'static str| doc.descendants().filter(move |n| n.has_tag_name(tag));
    if let Some(e) = named("Exception").find_map(|n| content(n)) {
        return Err(format!("The transform failed: {e}"));
    }
    let found: Vec<Found> = named("Entity").filter_map(entity).collect();
    if found.is_empty()
        && let Some(m) = named("UIMessage").filter(|n| matches!(n.attribute("MessageType"), Some("PartialError" | "FatalError"))).find_map(content)
    {
        return Err(format!("The transform said: {m}"));
    }
    Ok(found)
}

fn content(n: Node) -> Option<String> {
    let text: String = n.descendants().filter(|d| d.is_text()).filter_map(|d| d.text()).collect();
    Some(text.trim().to_string()).filter(|t| !t.is_empty())
}

fn entity(n: Node) -> Option<Found> {
    let child = |tag: &str| n.children().find(|c| c.has_tag_name(tag));
    let value = child("Value").and_then(content)?;
    let mut found = Found::new(&type_in(n.attribute("Type")?), value);
    for f in child("AdditionalFields").into_iter().flat_map(|a| a.children()).filter(|c| c.has_tag_name("Field")) {
        let name = f.attribute("DisplayName").filter(|d| !d.is_empty()).or(f.attribute("Name")).unwrap_or_default();
        // Names such as `link#maltego.link.color` describe the line, not the node.
        if let Some(v) = content(f).filter(|v| *v != found.value && !name.is_empty() && !f.attribute("Name").unwrap_or_default().starts_with("link#")) {
            found = found.with(name, v);
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_is_valid_xml() {
        let properties = [("URL".to_string(), "https://a.example/?x=1&y=<2>".to_string()), ("Transform".to_string(), "t".to_string())].into();
        let req = RunRequest { entity: "AffiliationTwitter".into(), value: "a \"b\" & <c>\u{1}".into(), properties, ..Default::default() };
        let xml = request_xml(&req, "mod.key = s3cret; bad", 12);
        let doc = Document::parse(&xml).unwrap();
        let get = |tag: &str| doc.descendants().find(|n| n.has_tag_name(tag)).unwrap();
        assert_eq!(get("Entity").attribute("Type"), Some("maltego.affiliation.Twitter"));
        assert_eq!(get("Value").text(), Some("a \"b\" & <c>"));
        let fields: Vec<_> = doc.descendants().filter(|n| n.has_tag_name("Field")).map(|n| (n.attribute("Name").unwrap(), n.text().unwrap())).collect();
        assert_eq!(fields, [("url", "https://a.example/?x=1&y=<2>"), ("mod.key", "s3cret")]);
    }

    #[test]
    fn answers_and_failures() {
        let wrap = |s: &str| format!("<MaltegoMessage><MaltegoTransformResponseMessage>{s}</MaltegoTransformResponseMessage></MaltegoMessage>");
        let got = parse(&wrap(r#"<Entities><Entity Type="maltego.affiliation.Twitter"><Value><![CDATA[Ann & Co]]></Value><AdditionalFields><Field Name="u" DisplayName="Username">ann</Field><Field Name="link#maltego.link.color">red</Field></AdditionalFields></Entity></Entities>"#)).unwrap();
        assert_eq!(got, [Found::new("AffiliationTwitter", "Ann & Co").with("Username", "ann")]);
        assert!(parse(&wrap(r#"<Entities/><UIMessages><UIMessage MessageType="PartialError">no key</UIMessage></UIMessages>"#)).unwrap_err().contains("no key"));
        assert!(parse(&wrap(r#"<Entities/><UIMessages><UIMessage MessageType="Inform">done</UIMessage></UIMessages>"#)).unwrap().is_empty());
        assert!(parse("<html>").is_err() && parse("<!DOCTYPE a [<!ENTITY b 'c'>]><a>&b;</a>").is_err());
    }
}
