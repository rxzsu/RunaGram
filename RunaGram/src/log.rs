use std::sync::OnceLock;

static API_HASH: OnceLock<Option<String>> = OnceLock::new();

fn load_api_hash() -> Option<String> {
    let path = crate::paths::find_resource(&["tdlib.config.json"])?;
    let raw = std::fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    val.get("api_hash")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| s.len() >= 4)
}

fn api_hash() -> Option<&'static str> {
    API_HASH.get_or_init(load_api_hash).as_deref()
}

fn redact_with(text: &str, secret: Option<&str>) -> String {
    match secret.filter(|s| s.len() >= 4) {
        Some(secret) => text.replace(secret, "***"),
        None => text.to_string(),
    }
}

/// Masks secrets (currently `api_hash` from `tdlib.config.json`) in a log line.
pub fn redact(text: &str) -> String {
    redact_with(text, api_hash())
}

/// Prints a TDLib diagnostic line with secrets redacted.
pub fn td(msg: impl AsRef<str>) {
    eprintln!("[TDLib] {}", redact(msg.as_ref()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_api_hash() {
        let text = "request api_hash=0123456789abcdef failed";
        assert_eq!(
            redact_with(text, Some("0123456789abcdef")),
            "request api_hash=*** failed"
        );
        assert_eq!(redact_with("plain error", None), "plain error");
    }
}
