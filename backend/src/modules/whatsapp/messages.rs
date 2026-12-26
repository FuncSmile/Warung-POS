use crate::infrastructure::phone::format_rupiah;

pub fn build_cash_transaction_message(
    customer_name: Option<&str>,
    shop_name: &str,
    transaction_number: &str,
    items: &[(String, i32, i64)],
    total_amount: i64,
    paid_amount: i64,
) -> String {
    let greeting = customer_name
        .map(|n| format!("Halo {},", n))
        .unwrap_or_else(|| "Halo Pelanggan,".to_string());
    let mut lines = String::new();
    for (name, qty, subtotal) in items {
        lines.push_str(&format!(
            "- {} x{} = {}\n",
            name,
            qty,
            format_rupiah(*subtotal)
        ));
    }
    format!(
        "{}\n\n\
Terima kasih telah berbelanja di {}.\n\
No. Transaksi: {}\n\n\
Daftar produk:\n{}\n\
Total transaksi: {}\n\
Jumlah pembayaran: {}\n\
Status pembayaran: PAID (Lunas)\n\n\
Terima kasih.",
        greeting,
        shop_name,
        transaction_number,
        lines.trim_end(),
        format_rupiah(total_amount),
        format_rupiah(paid_amount),
    )
}

pub struct CreditTransactionMessageParams<'a> {
    pub customer_name: &'a str,
    pub shop_name: &'a str,
    pub transaction_number: &'a str,
    pub items: &'a [(String, i32, i64)],
    pub total_amount: i64,
    pub initial_payment: i64,
    pub remaining_debt: i64,
    pub payment_status: &'a str,
}

pub fn build_credit_transaction_message(p: &CreditTransactionMessageParams<'_>) -> String {
    let mut lines = String::new();
    for (name, qty, subtotal) in p.items {
        lines.push_str(&format!(
            "- {} x{} = {}\n",
            name,
            qty,
            format_rupiah(*subtotal)
        ));
    }
    format!(
        "Halo {},\n\n\
Transaksi utang Anda di {} telah dicatat.\n\
No. Transaksi: {}\n\n\
Daftar produk:\n{}\n\
Total transaksi: {}\n\
Pembayaran awal: {}\n\
Sisa utang: {}\n\
Status pembayaran: {}\n\n\
Terima kasih.",
        p.customer_name,
        p.shop_name,
        p.transaction_number,
        lines.trim_end(),
        format_rupiah(p.total_amount),
        format_rupiah(p.initial_payment),
        format_rupiah(p.remaining_debt),
        p.payment_status,
    )
}

pub fn build_payment_confirmation_message(
    customer_name: &str,
    shop_name: &str,
    transaction_number: &str,
    payment_amount: i64,
    cumulative_paid: i64,
    remaining_debt: i64,
    payment_status: &str,
) -> String {
    format!(
        "Halo {},\n\n\
Pembayaran utang Anda di {} telah diterima.\n\
No. Transaksi: {}\n\
Jumlah pembayaran: {}\n\
Total pembayaran kumulatif: {}\n\
Sisa utang: {}\n\
Status pembayaran: {}\n\n\
Terima kasih.",
        customer_name,
        shop_name,
        transaction_number,
        format_rupiah(payment_amount),
        format_rupiah(cumulative_paid),
        format_rupiah(remaining_debt),
        payment_status,
    )
}
