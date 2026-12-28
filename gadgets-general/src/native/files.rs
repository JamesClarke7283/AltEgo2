//! Metadata inside documents and photos.

use std::io::{Cursor, Read};

use regex::Regex;

use super::{Res, text};
use crate::engine::{Ctx, call_with, fetch};
use crate::model::{Found, SELF};

pub(super) fn file_url<'a>(ctx: &'a Ctx<'_>) -> Result<&'a str, String> {
    ctx.prop("URL")
        .or(ctx.prop("Path"))
        .or(Some(ctx.value()))
        .filter(|u| u.contains("://"))
        .ok_or_else(|| "Fill in “URL” on this node first.".into())
}

/// GeoSpy wants the picture itself, not its address.
pub async fn geospy(ctx: &Ctx<'_>) -> Res {
    use base64::Engine;
    let (_, body) = fetch(ctx, file_url(ctx)?).await?;
    let known = [&b"\xff\xd8"[..], b"\x89PNG", b"RIFF", b"GIF8"];
    if !known.iter().any(|m| body.starts_with(m)) {
        return Err("This link is not a picture.".into());
    }
    let image = base64::engine::general_purpose::STANDARD.encode(&body);
    let answer = call_with(ctx, "POST /predict", serde_json::json!({ "image": image, "top_k": 5 })).await?;
    crate::expr::extract(&answer, "geo_predictions[] : '{coordinates[0]}' -> GPS | Longitude=coordinates[1] | Address=address | Confidence=score | Within 1 km=similarity_score_1km | Source='GeoSpy' ; geo_predictions[] : address -> Location | Latitude=coordinates[0] | Longitude=coordinates[1] | Source='GeoSpy'")
}

pub async fn metadata(ctx: &Ctx<'_>) -> Res {
    let (_, body) = fetch(ctx, file_url(ctx)?).await?;
    let fields = if body.starts_with(b"%PDF") {
        pdf(&body)?
    } else if body.starts_with(b"PK") {
        office(&body)?
    } else if body.starts_with(&[0xff, 0xd8]) || body.starts_with(b"\x89PNG") {
        return exif_found(&body);
    } else {
        return Err("Only PDF, Office (docx, xlsx, pptx), OpenDocument and image files are supported.".into());
    };
    let mut out = vec![Found { entity: SELF.into(), value: "Document details".into(), properties: fields.clone(), ..Found::default() }];
    for (k, v) in &fields {
        match k.as_str() {
            "Author" | "Last Modified By" if v.contains('@') => {}
            "Author" | "Last Modified By" => out.push(Found::new("Person", v).with("Notes", k)),
            "Company" => out.push(Found::new("Company", v)),
            "Application" | "Producer" => out.push(Found::new("Software", v)),
            _ => {}
        }
        out.extend(text::emails(v).into_iter().map(|e| Found::new("EmailAddress", e).with("Source", k)));
    }
    if fields.is_empty() { Err("This document has no metadata.".into()) } else { Ok(out) }
}

fn pdf(body: &[u8]) -> Result<Vec<(String, String)>, String> {
    let doc = lopdf::Document::load_mem(body).map_err(|e| format!("This PDF could not be read: {e}"))?;
    let info = doc.trailer.get(b"Info").and_then(|r| doc.dereference(r)).ok().and_then(|(_, o)| o.as_dict().ok());
    let Some(info) = info else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for (key, label) in [
        ("Title", "Title"), ("Author", "Author"), ("Subject", "Subject"), ("Keywords", "Keywords"), ("Creator", "Application"),
        ("Producer", "Producer"), ("CreationDate", "Created"), ("ModDate", "Modified"),
    ] {
        let v = info.get(key.as_bytes()).and_then(|v| doc.dereference(v)).ok().and_then(|(_, o)| lopdf::decode_text_string(o).ok());
        if let Some(v) = v.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
            out.push((label.to_string(), v));
        }
    }
    Ok(out)
}

fn office(body: &[u8]) -> Result<Vec<(String, String)>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(body)).map_err(|e| format!("This file could not be read: {e}"))?;
    let mut xml = String::new();
    for part in ["docProps/core.xml", "docProps/app.xml", "meta.xml"] {
        if let Ok(f) = zip.by_name(part) {
            // A crafted archive could unpack to gigabytes.
            let _ = f.take(2_000_000).read_to_string(&mut xml);
        }
    }
    Ok(office_fields(&xml))
}

fn office_fields(xml: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (tag, label) in [
        ("dc:title", "Title"), ("dc:creator", "Author"), ("meta:initial-creator", "Author"), ("cp:lastModifiedBy", "Last Modified By"),
        ("dc:subject", "Subject"), ("cp:keywords", "Keywords"), ("dc:description", "Comments"), ("Company", "Company"),
        ("Application", "Application"), ("meta:generator", "Application"), ("dcterms:created", "Created"), ("dcterms:modified", "Modified"),
    ] {
        let re = Regex::new(&format!(r"(?s)<{tag}(?:\s[^>]*)?>(.*?)</{tag}>")).expect("valid pattern");
        if let Some(v) = re.captures(xml).map(|c| unescape(c[1].trim())).filter(|v| !v.is_empty()) {
            if !out.iter().any(|(l, _)| l == label) {
                out.push((label.to_string(), v));
            }
        }
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

pub async fn exif(ctx: &Ctx<'_>) -> Res {
    let (_, body) = fetch(ctx, file_url(ctx)?).await?;
    exif_found(&body)
}

fn exif_found(body: &[u8]) -> Res {
    let data = exif::Reader::new()
        .read_from_container(&mut Cursor::new(body))
        .map_err(|_| "This image has no EXIF data. Most social networks remove it.")?;
    use exif::{In, Tag};
    let get = |t: Tag| data.get_field(t, In::PRIMARY).map(|f| f.display_value().with_unit(&data).to_string().trim_matches('"').trim().to_string()).filter(|s| !s.is_empty());
    let mut details = Found::new(SELF, "Photo details");
    for (tag, label) in [
        (Tag::Make, "Camera Make"), (Tag::Model, "Camera Model"), (Tag::LensModel, "Lens"), (Tag::DateTimeOriginal, "Taken"),
        (Tag::Software, "Software"), (Tag::Artist, "Artist"), (Tag::Copyright, "Copyright"), (Tag::ImageDescription, "Description"),
        (Tag::BodySerialNumber, "Serial Number"), (Tag::ExposureTime, "Exposure"), (Tag::FNumber, "Aperture"),
    ] {
        details = details.with(label, get(tag).unwrap_or_default());
    }
    let mut out = Vec::new();
    if let Some(model) = get(Tag::Model) {
        out.push(Found::new("Camera", model).with("Make", get(Tag::Make).unwrap_or_default()).with("Serial Number", get(Tag::BodySerialNumber).unwrap_or_default()));
    }
    if let Some(t) = get(Tag::DateTimeOriginal) {
        out.push(Found::new("DateTime", t).with("Description", "Photo taken"));
    }
    if let Some(a) = get(Tag::Artist) {
        out.push(Found::new("Person", a).with("Notes", "Photo artist tag"));
    }
    let degrees = |value: Tag, sign: Tag| -> Option<f64> {
        let exif::Value::Rational(v) = &data.get_field(value, In::PRIMARY)?.value else { return None };
        let d = v.first()?.to_f64() + v.get(1).map_or(0.0, |m| m.to_f64()) / 60.0 + v.get(2).map_or(0.0, |s| s.to_f64()) / 3600.0;
        let negative = get(sign).is_some_and(|s| s.starts_with(['S', 'W']));
        d.is_finite().then_some(if negative { -d } else { d })
    };
    if let (Some(lat), Some(lon)) = (degrees(Tag::GPSLatitude, Tag::GPSLatitudeRef), degrees(Tag::GPSLongitude, Tag::GPSLongitudeRef)) {
        out.push(Found::new("GPS", format!("{lat:.6}")).with("Longitude", format!("{lon:.6}")));
    }
    if !details.properties.is_empty() {
        out.insert(0, details);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn office_properties() {
        let f = office_fields(r#"<cp:coreProperties><dc:creator>Jane &amp; Co</dc:creator><dcterms:created xsi:type="x">2020-01-01</dcterms:created></cp:coreProperties>"#);
        assert_eq!(f, [("Author".to_string(), "Jane & Co".to_string()), ("Created".to_string(), "2020-01-01".to_string())]);
    }
}
