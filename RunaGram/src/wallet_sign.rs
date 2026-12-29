//! Pure-Rust validation helpers for Telegram Gram Wallet (`WalletTg`).
//!
//! Validates 24-word mnemonic phrases, friendly/raw TON addresses, and
//! overflow-safe Gram -> nanogram conversion before handing data to
//! `sendTonWalletTransfer`. Actual Ed25519 BOC signing for `WalletTg`
//! (`SignedRequest<T>`) stays gated until audited contract opcodes and
//! a crypto dependency (`ed25519-dalek` + `pbkdf2` + `sha2` + `hmac`)
//! are enabled.

pub const NANOGRAMS_PER_GRAM: i64 = 1_000_000_000;

/// Checks that `phrase` contains 24 lowercase ASCII words separated by whitespace.
pub fn validate_mnemonic(phrase: &str) -> Result<Vec<&str>, &'static str> {
    let words: Vec<&str> = phrase.split_whitespace().collect();
    if words.len() != 24 {
        return Err("Seed-фраза должна содержать ровно 24 слова");
    }
    if words
        .iter()
        .any(|w| w.len() < 3 || !w.bytes().all(|b| b.is_ascii_lowercase()))
    {
        return Err("Seed-фраза должна содержать только латинские слова в нижнем регистре");
    }
    Ok(words)
}

/// Validates a friendly (`UQ`/`EQ`/`kQ`/`0Q`) or raw (`0:<64 hex>`) Gram/TON address.
pub fn validate_address(addr: &str) -> Result<&str, &'static str> {
    let a = addr.trim();
    if a.is_empty() {
        return Err("Укажите адрес получателя");
    }
    if let Some((wc, hex)) = a.split_once(':') {
        let valid_wc = wc == "0" || wc == "-1";
        if valid_wc && hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(a);
        }
        return Err("Некорректный raw-адрес (ожидается 0:<64 hex>)");
    }
    if (a.starts_with("UQ") || a.starts_with("EQ") || a.starts_with("kQ") || a.starts_with("0Q"))
        && a.len() == 48
        && a.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Ok(a);
    }
    Err("Некорректный адрес Gram/TON")
}

/// Parses a decimal string (`.` or `,`) into nanograms without floating-point drift.
pub fn parse_gram_to_nanograms(input: &str) -> Result<i64, &'static str> {
    let s = input.trim().replace(',', ".");
    if s.is_empty() {
        return Err("Укажите сумму");
    }
    let (whole_s, frac_s) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s.as_str(), ""),
    };
    if whole_s.is_empty() && frac_s.is_empty() {
        return Err("Некорректная сумма");
    }
    if !whole_s.bytes().all(|b| b.is_ascii_digit()) || !frac_s.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Сумма должна быть положительным числом");
    }
    if frac_s.len() > 9 {
        return Err("Не более 9 знаков после запятой");
    }
    let whole: i64 = if whole_s.is_empty() {
        0
    } else {
        whole_s.parse().map_err(|_| "Сумма слишком большая")?
    };
    let mut padded = frac_s.to_string();
    while padded.len() < 9 {
        padded.push('0');
    }
    let frac: i64 = padded.parse().map_err(|_| "Некорректная дробная часть")?;
    let total = whole
        .checked_mul(NANOGRAMS_PER_GRAM)
        .and_then(|v| v.checked_add(frac))
        .ok_or("Переполнение суммы")?;
    if total <= 0 {
        return Err("Сумма должна быть больше 0");
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gram_amounts() {
        assert_eq!(parse_gram_to_nanograms("0.1"), Ok(100_000_000));
        assert_eq!(parse_gram_to_nanograms("1,25"), Ok(1_250_000_000));
        assert_eq!(parse_gram_to_nanograms("0.000000001"), Ok(1));
        assert!(parse_gram_to_nanograms("0").is_err());
        assert!(parse_gram_to_nanograms("-1").is_err());
    }

    #[test]
    fn validates_addresses() {
        assert!(validate_address("UQBNpaEG3m2qLtpqARd7KGfdA0crnRPKgLN2yyP8aP53EGEI").is_ok());
        assert!(validate_address("bad-addr").is_err());
    }

    #[test]
    fn validates_mnemonic() {
        let phrase = std::iter::repeat_n("apple", 24).collect::<Vec<_>>().join(" ");
        assert_eq!(validate_mnemonic(&phrase).unwrap().len(), 24);
        assert!(validate_mnemonic("too short").is_err());
    }
}
