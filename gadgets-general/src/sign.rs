//! Request signatures. The secret stays here; only the signature is sent.

use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;
use sha2::{Sha256, Sha512};

use crate::engine::encode;
use crate::model::Sign;

macro_rules! mac {
    ($hash:ty, $secret:expr, $message:expr) => {{
        let mut m = Hmac::<$hash>::new_from_slice($secret.as_bytes()).map_err(|e| e.to_string())?;
        m.update($message.as_bytes());
        STANDARD.encode(m.finalize().into_bytes())
    }};
}

/// The headers that sign this request. May also add to the address.
/// Only requests without a body are supported.
pub(crate) fn sign(
    kind: Sign,
    id: &str,
    secret: &str,
    method: &str,
    url: &mut String,
    now: SystemTime,
) -> Result<Vec<(&'static str, String)>, String> {
    // Everything after the host name.
    let start = url.find("://").map_or(0, |i| i + 3);
    let path = url[start..].find('/').map_or("/", |i| &url[start + i..]);
    Ok(match kind {
        Sign::DarkOwl => {
            let date = httpdate::fmt_http_date(now);
            // Signed as text, before percent-encoding.
            let plain = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
            let mac = mac!(Sha1, secret, format!("{method}{plain}{date}"));
            vec![("Authorization", format!("OWL {id}:{mac}")), ("X-VISION-DATE", date)]
        }
        Sign::ThreatConnect => {
            let stamp = now.duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs();
            let mac = mac!(Sha256, secret, format!("{path}:{method}:{stamp}"));
            vec![("Authorization", format!("TC {id}:{mac}")), ("Timestamp", stamp.to_string())]
        }
        Sign::Silobreaker => {
            let mac = mac!(Sha512, secret, format!("{method} {url}"));
            let sep = if url.contains('?') { '&' } else { '?' };
            url.push_str(&format!("{sep}apiKey={}&digest={}", encode(id), encode(&mac)));
            Vec::new()
        }
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Expected values computed with Python's `hmac` module.
    #[test]
    fn signatures() {
        let now = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let mut url = "https://api.example.com/v1/search?q=a%20b".to_string();
        let h = sign(Sign::DarkOwl, "pub", "key", "GET", &mut url, now).unwrap();
        assert_eq!(h[1], ("X-VISION-DATE", "Tue, 14 Nov 2023 22:13:20 GMT".into()));
        assert_eq!(h[0].1, "OWL pub:gKRI8TeKpF5GVYNUua4iMb6nMEM=");
        let h = sign(Sign::ThreatConnect, "7", "key", "GET", &mut url, now).unwrap();
        assert_eq!(h[0].1, "TC 7:/K/JQmPWwguPaBYl7R5ycmt3FNupyGkR5izx1HmcM7g=");
        assert_eq!(h[1], ("Timestamp", "1700000000".into()));
        assert!(sign(Sign::Silobreaker, "a b", "key", "GET", &mut url, now).unwrap().is_empty());
        assert_eq!(url, "https://api.example.com/v1/search?q=a%20b&apiKey=a%20b&digest=m3ZaVN%2BL1VjmiI6OEyNJhxxI8aCXmJjLWuYeinh1i2ue6mpe6S93uKOMdb357MfZGUEPQrArGlRy7%2FvnaufeEg%3D%3D");
    }
}
