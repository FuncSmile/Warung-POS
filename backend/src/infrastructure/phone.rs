use url::Url;

use crate::infrastructure::error::{AppError, AppResult};

/// Normalizes Indonesian and international phone numbers to E.164 (`+6281234567890`).
pub fn normalize_e164(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::unprocessable(
            "INVALID_PHONE",
            "Nomor telepon tidak boleh kosong",
        ));
    }

    let has_plus = trimmed.starts_with('+');
    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();

    if digits.len() < 8 || digits.len() > 15 {
        return Err(AppError::unprocessable(
            "INVALID_PHONE",
            "Nomor telepon harus terdiri dari 8-15 digit",
        ));
    }

    let normalized = if has_plus {
        format!("+{}", digits)
    } else if let Some(rest) = digits.strip_prefix("00") {
        format!("+{}", rest)
    } else if let Some(rest) = digits.strip_prefix('0') {
        format!("+62{}", rest)
    } else if digits.starts_with("62") {
        format!("+{}", digits)
    } else {
        format!("+62{}", digits)
    };

    let digit_count = normalized.len() - 1;
    if !(9..=15).contains(&digit_count) {
        return Err(AppError::unprocessable(
            "INVALID_PHONE",
            "Format nomor telepon E.164 tidak valid",
        ));
    }

    Ok(normalized)
}

pub fn normalize_optional_e164(raw: Option<&str>) -> AppResult<Option<String>> {
    match raw {
        None => Ok(None),
        Some(s) if s.trim().is_empty() => Ok(None),
        Some(s) => Ok(Some(normalize_e164(s)?)),
    }
}

pub fn is_valid_e164(phone: &str) -> bool {
    if !phone.starts_with('+') {
        return false;
    }
    let rest = &phone[1..];
    (9..=15).contains(&rest.len()) && rest.chars().all(|c| c.is_ascii_digit())
}

/// Builds WhatsApp Click-to-Chat URL per PRD Section 11.1.
pub fn build_click_to_chat_url(e164_phone: &str, message: &str) -> AppResult<String> {
    let digits: String = e164_phone.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 9 || digits.len() > 15 {
        return Err(AppError::unprocessable(
            "INVALID_PHONE",
            "Nomor WhatsApp tidak valid",
        ));
    }
    let mut url = Url::parse("https://api.whatsapp.com/send/")
        .map_err(|_| AppError::internal_msg("Gagal membuat URL WhatsApp"))?;
    url.query_pairs_mut()
        .append_pair("phone", &digits)
        .append_pair("text", message)
        .append_pair("type", "phone_number")
        .append_pair("app_absent", "0");
    Ok(url.to_string())
}

pub fn format_rupiah(amount: i64) -> String {
    let negative = amount < 0;
    let digits = amount.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 4);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if negative {
        format!("-Rp{}", formatted)
    } else {
        format!("Rp{}", formatted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_indonesian_phone_numbers() {
        assert_eq!(normalize_e164("081234567890").unwrap(), "+6281234567890");
        assert_eq!(normalize_e164("0812-3456-7890").unwrap(), "+6281234567890");
        assert_eq!(normalize_e164("6281234567890").unwrap(), "+6281234567890");
        assert_eq!(normalize_e164("+6281234567890").unwrap(), "+6281234567890");
        assert_eq!(
            normalize_e164("+62 812 3456 7890").unwrap(),
            "+6281234567890"
        );
        assert!(normalize_e164("123").is_err());
        assert!(normalize_e164("abc").is_err());
    }

    #[test]
    fn builds_valid_click_to_chat_url() {
        let url = build_click_to_chat_url("+6281234567890", "Halo Budi & Sari").unwrap();
        assert!(url.starts_with("https://api.whatsapp.com/send/?phone=6281234567890"));
        assert!(url.contains("type=phone_number"));
        assert!(url.contains("app_absent=0"));
        assert!(url.contains("Halo+Budi"));
    }

    #[test]
    fn formats_rupiah() {
        assert_eq!(format_rupiah(0), "Rp0");
        assert_eq!(format_rupiah(12000), "Rp12.000");
        assert_eq!(format_rupiah(1500000), "Rp1.500.000");
    }
}
