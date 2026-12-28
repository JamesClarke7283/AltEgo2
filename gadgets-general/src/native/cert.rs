//! The TLS certificate a server presents.

use x509_parser::prelude::*;

use super::Res;
use crate::engine::{Ctx, net_error, sha1_hex};
use crate::expr::host;
use crate::model::Found;

pub async fn live(ctx: &Ctx<'_>, what: &str) -> Res {
    let h = host(ctx.value());
    // Certificates that fail validation are often the interesting ones. No
    // data is sent beyond the handshake and a bare HEAD request.
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .tls_info(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client.head(format!("https://{h}/")).send().await.map_err(|e| net_error("The server", e))?;
    let der = resp
        .extensions()
        .get::<reqwest::tls::TlsInfo>()
        .and_then(|t| t.peer_certificate())
        .ok_or("The server did not present a certificate.")?
        .to_vec();
    if what != "chain" {
        return describe(&der, what);
    }
    // Walk up through the issuer links printed in each certificate.
    let (mut out, mut der) = (Vec::new(), der);
    for _ in 0..5 {
        out.extend(describe(&der, "certificate")?);
        let Some(url) = issuer_url(&der) else { break };
        let Ok((_, next)) = crate::engine::fetch(ctx, &url).await else { break };
        if next == der || X509Certificate::from_der(&next).is_err() {
            break;
        }
        der = next;
    }
    Ok(out)
}

fn issuer_url(der: &[u8]) -> Option<String> {
    let (_, cert) = X509Certificate::from_der(der).ok()?;
    cert.extensions().iter().find_map(|e| match e.parsed_extension() {
        ParsedExtension::AuthorityInfoAccess(a) => a.accessdescs.iter().find_map(|d| match &d.access_location {
            GeneralName::URI(u) if d.access_method.to_id_string() == "1.3.6.1.5.5.7.48.2" => Some(u.to_string()),
            _ => None,
        }),
        _ => None,
    })
}

fn describe(der: &[u8], what: &str) -> Res {
    let (_, cert) = X509Certificate::from_der(der).map_err(|e| format!("The certificate could not be read: {e}"))?;
    let attr = |name: &X509Name, get: fn(&X509Name) -> Option<String>| get(name).unwrap_or_default();
    let cn = |n: &X509Name| n.iter_common_name().next().and_then(|a| a.as_str().ok()).map(str::to_string);
    let org = |n: &X509Name| n.iter_organization().next().and_then(|a| a.as_str().ok()).map(str::to_string);
    let country = |n: &X509Name| n.iter_country().next().and_then(|a| a.as_str().ok()).map(str::to_string);
    let day = |t: ASN1Time| crate::expr::apply_filter("date", &t.timestamp().to_string());
    let (subject, issuer) = (cert.subject(), cert.issuer());
    let serial = cert.raw_serial_as_string();
    let name = Some(attr(subject, cn)).filter(|s| !s.is_empty()).unwrap_or_else(|| subject.to_string());
    Ok(match what {
        "certificate" => vec![
            Found::new("X509Certificate", name)
                .with("Issuer", Some(attr(issuer, cn)).filter(|s| !s.is_empty()).unwrap_or_else(|| issuer.to_string()))
                .with("Serial Number", serial)
                .with("Valid From", day(cert.validity().not_before))
                .with("Valid To", day(cert.validity().not_after))
                .with("SHA-1", sha1_hex(der)),
        ],
        "names" => cert
            .subject_alternative_name()
            .ok()
            .flatten()
            .into_iter()
            .flat_map(|san| san.value.general_names.iter())
            .filter_map(|n| match n {
                GeneralName::DNSName(d) => Some(Found::new("DNSName", d.trim_start_matches("*."))),
                _ => None,
            })
            .collect(),
        "issuer" => vec![Found::new("Organization", Some(attr(issuer, org)).filter(|s| !s.is_empty()).unwrap_or_else(|| issuer.to_string()))],
        "organization" => org(subject).map(|o| Found::new("Organization", o)).into_iter().collect(),
        "country" => country(subject).or(country(issuer)).map(|c| Found::new("Country", c)).into_iter().collect(),
        "dates" => vec![
            Found::new("DateTime", day(cert.validity().not_before)).with("Description", "Certificate valid from"),
            Found::new("DateTime", day(cert.validity().not_after)).with("Description", "Certificate valid until"),
        ],
        "hash" => vec![Found::new("SSLCertificateHash", sha1_hex(der)).with("Algorithm", "SHA-1"), Found::new("SSLCertificateSerial", serial)],
        _ => Vec::new(),
    })
}
