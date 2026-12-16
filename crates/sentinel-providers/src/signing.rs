use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use sentinel_domain::{Error, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
type HmacSha256 = Hmac<Sha256>;
fn hmac(key: &[u8], value: &str) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts arbitrary keys");
    mac.update(value.as_bytes());
    mac.finalize().into_bytes().to_vec()
}
pub fn sign(
    url: &reqwest::Url,
    body: &str,
    region: &str,
    now: DateTime<Utc>,
) -> Result<BTreeMap<String, String>> {
    let access = std::env::var("AWS_ACCESS_KEY_ID")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| Error::Config("Set AWS_ACCESS_KEY_ID for Bedrock".into()))?;
    let secret = std::env::var("AWS_SECRET_ACCESS_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| Error::Config("Set AWS_SECRET_ACCESS_KEY for Bedrock".into()))?;
    Ok(sign_with_credentials(
        url,
        body,
        region,
        now,
        &access,
        &secret,
        std::env::var("AWS_SESSION_TOKEN")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .as_deref(),
    ))
}
pub fn sign_with_credentials(
    url: &reqwest::Url,
    body: &str,
    region: &str,
    now: DateTime<Utc>,
    access: &str,
    secret: &str,
    session: Option<&str>,
) -> BTreeMap<String, String> {
    let date = now.format("%Y%m%d").to_string();
    let time = now.format("%Y%m%dT%H%M%SZ").to_string();
    let host = match url.port() {
        Some(port) => format!("{}:{port}", url.host_str().unwrap_or_default()),
        None => url.host_str().unwrap_or_default().to_owned(),
    };
    let mut headers = BTreeMap::from([
        ("content-type".into(), "application/json".into()),
        ("host".into(), host),
        ("x-amz-date".into(), time.clone()),
    ]);
    if let Some(token) = session {
        headers.insert("x-amz-security-token".into(), token.into());
    }
    let canonical_headers = headers
        .iter()
        .map(|(k, v)| format!("{k}:{}\n", v.trim()))
        .collect::<String>();
    let signed_headers = headers.keys().cloned().collect::<Vec<_>>().join(";");
    let hash = hex::encode(Sha256::digest(body.as_bytes()));
    let canonical = format!(
        "POST\n{}\n{}\n{canonical_headers}\n{signed_headers}\n{hash}",
        url.path().replace('%', "%25"),
        url.query().unwrap_or("")
    );
    let scope = format!("{date}/{region}/bedrock/aws4_request");
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{time}\n{scope}\n{}",
        hex::encode(Sha256::digest(canonical.as_bytes()))
    );
    let date_key = hmac(format!("AWS4{secret}").as_bytes(), &date);
    let region_key = hmac(&date_key, region);
    let service_key = hmac(&region_key, "bedrock");
    let signing_key = hmac(&service_key, "aws4_request");
    headers.insert("authorization".into(),format!("AWS4-HMAC-SHA256 Credential={access}/{scope}, SignedHeaders={signed_headers}, Signature={}",hex::encode(hmac(&signing_key,&to_sign))));
    headers
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signs_percent_encoded_model_path_against_independent_vector() {
        let url=reqwest::Url::parse("https://bedrock-runtime.us-east-1.amazonaws.com/model/amazon.nova-micro-v1%3A0/converse").expect("URL");
        let now = DateTime::parse_from_rfc3339("2026-12-14T00:00:00Z")
            .expect("time")
            .with_timezone(&Utc);
        let headers = sign_with_credentials(
            &url,
            "{}",
            "us-east-1",
            now,
            "FIXTURE_ACCESS",
            "fixture-not-a-credential",
            None,
        );
        assert!(headers["authorization"].ends_with(
            "Signature=a62ced49145f7d8181b1f979aa31bacc03fe9071546719d30c4883c9e2118c7b"
        ));
        assert_eq!(headers["x-amz-date"], "20261214T000000Z");
    }
}
