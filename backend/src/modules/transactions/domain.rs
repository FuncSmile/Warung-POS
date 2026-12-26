use crate::infrastructure::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentStatus {
    Unpaid,
    Partial,
    Paid,
}

impl PaymentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PaymentStatus::Unpaid => "UNPAID",
            PaymentStatus::Partial => "PARTIAL",
            PaymentStatus::Paid => "PAID",
        }
    }
}

pub fn calculate_subtotal(unit_price: i64, quantity: i32) -> AppResult<i64> {
    if unit_price < 0 {
        return Err(AppError::unprocessable(
            "INVALID_PRICE",
            "Harga produk tidak boleh negatif",
        ));
    }
    if quantity <= 0 {
        return Err(AppError::unprocessable(
            "INVALID_QUANTITY",
            "Kuantitas produk harus lebih dari nol",
        ));
    }
    unit_price.checked_mul(quantity as i64).ok_or_else(|| {
        AppError::unprocessable("AMOUNT_OVERFLOW", "Nominal transaksi terlalu besar")
    })
}

pub fn calculate_total(subtotals: &[i64]) -> AppResult<i64> {
    let mut total: i64 = 0;
    for &s in subtotals {
        if s < 0 {
            return Err(AppError::unprocessable(
                "NEGATIVE_AMOUNT",
                "Subtotal tidak boleh negatif",
            ));
        }
        total = total.checked_add(s).ok_or_else(|| {
            AppError::unprocessable("AMOUNT_OVERFLOW", "Total transaksi terlalu besar")
        })?;
    }
    Ok(total)
}

pub fn calculate_remaining_debt(total_amount: i64, total_paid: i64) -> AppResult<i64> {
    if total_amount < 0 || total_paid < 0 {
        return Err(AppError::unprocessable(
            "NEGATIVE_AMOUNT",
            "Nominal tidak boleh negatif",
        ));
    }
    total_amount
        .checked_sub(total_paid)
        .ok_or_else(|| {
            AppError::unprocessable("AMOUNT_OVERFLOW", "Perhitungan sisa utang tidak valid")
        })
        .and_then(|v| {
            if v < 0 {
                Err(AppError::unprocessable(
                    "OVERPAYMENT",
                    "Total pembayaran melebihi nilai transaksi",
                ))
            } else {
                Ok(v)
            }
        })
}

pub fn calculate_payment_status(total_amount: i64, total_paid: i64) -> AppResult<PaymentStatus> {
    let remaining = calculate_remaining_debt(total_amount, total_paid)?;
    if total_amount == 0 || remaining == 0 {
        Ok(PaymentStatus::Paid)
    } else if total_paid == 0 {
        Ok(PaymentStatus::Unpaid)
    } else {
        Ok(PaymentStatus::Partial)
    }
}

pub fn validate_new_payment(remaining_debt: i64, amount: i64) -> AppResult<()> {
    if amount <= 0 {
        return Err(AppError::unprocessable(
            "INVALID_PAYMENT_AMOUNT",
            "Jumlah pembayaran harus lebih dari nol",
        ));
    }
    if amount > remaining_debt {
        return Err(AppError::unprocessable(
            "OVERPAYMENT",
            format!(
                "Jumlah pembayaran ({}) melebihi sisa utang ({})",
                amount, remaining_debt
            ),
        ));
    }
    Ok(())
}

pub fn validate_payment_method(method: &str) -> AppResult<&'static str> {
    match method.trim().to_uppercase().as_str() {
        "CASH" => Ok("CASH"),
        "BANK_TRANSFER" => Ok("BANK_TRANSFER"),
        "QRIS" => Ok("QRIS"),
        "OTHER" => Ok("OTHER"),
        _ => Err(AppError::unprocessable(
            "INVALID_PAYMENT_METHOD",
            "Metode pembayaran tidak valid (CASH, BANK_TRANSFER, QRIS, OTHER)",
        )),
    }
}

pub fn validate_transaction_type(tx_type: &str) -> AppResult<&'static str> {
    match tx_type.trim().to_uppercase().as_str() {
        "CASH" => Ok("CASH"),
        "CREDIT" => Ok("CREDIT"),
        _ => Err(AppError::unprocessable(
            "INVALID_TRANSACTION_TYPE",
            "Tipe transaksi tidak valid (CASH atau CREDIT)",
        )),
    }
}

pub fn validate_void_reason(reason: &str) -> AppResult<String> {
    let trimmed = reason.trim();
    if trimmed.is_empty() {
        return Err(AppError::unprocessable(
            "VOID_REASON_REQUIRED",
            "Alasan pembatalan (void) wajib diisi",
        ));
    }
    if trimmed.len() > 500 {
        return Err(AppError::unprocessable(
            "VOID_REASON_TOO_LONG",
            "Alasan pembatalan maksimal 500 karakter",
        ));
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtotal_and_total_calculation() {
        let s1 = calculate_subtotal(12_000, 2).unwrap();
        let s2 = calculate_subtotal(8_000, 3).unwrap();
        assert_eq!(s1, 24_000);
        assert_eq!(s2, 24_000);
        assert_eq!(calculate_total(&[s1, s2]).unwrap(), 48_000);
        assert!(calculate_subtotal(12_000, 0).is_err());
        assert!(calculate_subtotal(12_000, -1).is_err());
        assert!(calculate_subtotal(-100, 1).is_err());
        assert!(calculate_subtotal(i64::MAX, 2).is_err());
        assert!(calculate_total(&[i64::MAX, 1]).is_err());
    }

    #[test]
    fn payment_status_transitions() {
        assert_eq!(
            calculate_payment_status(50_000, 0).unwrap(),
            PaymentStatus::Unpaid
        );
        assert_eq!(
            calculate_payment_status(50_000, 20_000).unwrap(),
            PaymentStatus::Partial
        );
        assert_eq!(
            calculate_payment_status(50_000, 50_000).unwrap(),
            PaymentStatus::Paid
        );
        assert!(calculate_payment_status(50_000, 50_001).is_err());
    }

    #[test]
    fn remaining_debt_and_overpayment() {
        assert_eq!(calculate_remaining_debt(50_000, 20_000).unwrap(), 30_000);
        assert!(validate_new_payment(30_000, 30_000).is_ok());
        assert!(validate_new_payment(30_000, 10_000).is_ok());
        assert!(validate_new_payment(30_000, 30_001).is_err());
        assert!(validate_new_payment(30_000, 0).is_err());
        assert!(validate_new_payment(30_000, -500).is_err());
    }

    #[test]
    fn void_reason_validation() {
        assert!(validate_void_reason("").is_err());
        assert!(validate_void_reason("   ").is_err());
        assert_eq!(
            validate_void_reason("Salah input item").unwrap(),
            "Salah input item"
        );
    }
}
