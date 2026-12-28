import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:uuid/uuid.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import '../reports/reports_data.dart';
import '../transactions/transactions_data.dart';
import '../whatsapp/whatsapp_launcher.dart';
import 'debts_data.dart';

class DebtTransactionDetailScreen extends ConsumerStatefulWidget {
  const DebtTransactionDetailScreen({
    super.key,
    required this.customerId,
    required this.transactionId,
  });

  final String customerId;
  final String transactionId;

  @override
  ConsumerState<DebtTransactionDetailScreen> createState() =>
      _DebtTransactionDetailScreenState();
}

class _DebtTransactionDetailScreenState
    extends ConsumerState<DebtTransactionDetailScreen> {
  bool? _itemsExpanded;

  Future<void> _openPaymentDialog(
    BuildContext context,
    WidgetRef ref,
    CustomerDebtDetailModel detail,
    TransactionSummaryModel tx,
  ) async {
    final amountCtrl = TextEditingController();
    final notesCtrl = TextEditingController();
    String method = 'CASH';

    final submitted = await showDialog<bool>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setState) => AlertDialog(
          title: Text('Bayar Utang • ${tx.transactionNumber}'),
          content: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  'Sisa utang: ${Formatters.rupiah(tx.remainingDebt)}',
                  style: const TextStyle(
                      fontWeight: FontWeight.w700, color: AppTheme.danger),
                ),
                const SizedBox(height: 10),
                TextField(
                  key: const Key('debt_payment_amount_field'),
                  controller: amountCtrl,
                  keyboardType: TextInputType.number,
                  decoration: InputDecoration(
                    labelText: 'Jumlah Pembayaran',
                    prefixText: 'Rp',
                    suffixIcon: TextButton(
                      onPressed: () {
                        amountCtrl.text = tx.remainingDebt.toString();
                      },
                      child: const Text('Lunas'),
                    ),
                  ),
                ),
                const SizedBox(height: 10),
                DropdownButtonFormField<String>(
                  initialValue: method,
                  decoration:
                      const InputDecoration(labelText: 'Metode Pembayaran'),
                  items: const [
                    DropdownMenuItem(value: 'CASH', child: Text('Tunai')),
                    DropdownMenuItem(
                        value: 'BANK_TRANSFER', child: Text('Transfer Bank')),
                  ],
                  onChanged: (v) => setState(() => method = v ?? 'CASH'),
                ),
                const SizedBox(height: 10),
                TextField(
                  controller: notesCtrl,
                  decoration:
                      const InputDecoration(labelText: 'Catatan (opsional)'),
                ),
              ],
            ),
          ),
          actions: [
            TextButton(
                onPressed: () => Navigator.pop(ctx, false),
                child: const Text('Batal')),
            FilledButton(
              key: const Key('debt_payment_submit_button'),
              style: FilledButton.styleFrom(minimumSize: const Size(100, 40)),
              onPressed: () => Navigator.pop(ctx, true),
              child: const Text('Simpan'),
            ),
          ],
        ),
      ),
    );

    if (submitted != true) return;
    final rawAmount = amountCtrl.text.trim();
    final isValidDigits = RegExp(r'^\d+$').hasMatch(rawAmount);
    final isValidGrouped = RegExp(r'^\d{1,3}(\.\d{3})*$').hasMatch(rawAmount);
    final amount = (isValidDigits || isValidGrouped)
        ? int.tryParse(rawAmount.replaceAll('.', ''))
        : null;
    if (amount == null || amount <= 0 || amount > tx.remainingDebt) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
              content: Text(
                  'Nominal pembayaran harus > 0 dan tidak melebihi sisa utang')),
        );
      }
      return;
    }

    final idempotencyKey = const Uuid().v4();
    try {
      final res = await ref.read(transactionsRepositoryProvider).addPayment(
            transactionId: tx.id,
            amount: amount,
            paymentMethod: method,
            notes: notesCtrl.text.trim(),
            idempotencyKey: idempotencyKey,
          );
      if (mounted) {
        setState(() => _itemsExpanded = true);
      }
      ref.invalidate(customerDebtDetailProvider(widget.customerId));
      ref.invalidate(debtsListProvider);
      ref.invalidate(debtSummaryProvider);
      ref.invalidate(dashboardSummaryProvider);

      if (!context.mounted) return;
      final newRem = (res['remaining_debt'] as num).toInt();
      final newStatus = res['payment_status'] as String;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
              'Pembayaran berhasil • Sisa ${Formatters.rupiah(newRem)} ($newStatus)'),
          action: detail.whatsappPhone != null
              ? SnackBarAction(
                  label: 'Kirim WA',
                  onPressed: () {
                    final msg =
                        'Halo ${detail.customerName},\nPembayaran sebesar ${Formatters.rupiah(amount)} untuk ${tx.transactionNumber} telah diterima.\nSisa utang: ${Formatters.rupiah(newRem)}\nStatus: $newStatus.\nTerima kasih.';
                    WhatsAppLauncher.launchClickToChat(
                      phone: detail.whatsappPhone!,
                      message: msg,
                    );
                  },
                )
              : null,
        ),
      );
    } catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final detailAsync =
        ref.watch(customerDebtDetailProvider(widget.customerId));

    return Scaffold(
      appBar: AppBar(title: const Text('Detail Transaksi Utang')),
      body: detailAsync.when(
        loading: () => const AppLoadingView(),
        error: (err, _) => AppErrorView(
          message: err.toString(),
          onRetry: () => ref.invalidate(
            customerDebtDetailProvider(widget.customerId),
          ),
        ),
        data: (detail) {
          TransactionSummaryModel? transaction;
          for (final candidate in detail.transactions) {
            if (candidate.id == widget.transactionId) {
              transaction = candidate;
              break;
            }
          }
          if (transaction == null) {
            return AppErrorView(
              message: 'Transaksi utang tidak ditemukan',
              onRetry: () => ref.invalidate(
                customerDebtDetailProvider(widget.customerId),
              ),
            );
          }

          final tx = transaction;
          final isExpanded = _itemsExpanded ?? tx.remainingDebt > 0;
          final payments = detail.paymentHistory
              .where((p) => p.transactionId == tx.id)
              .toList();

          return RefreshIndicator(
            onRefresh: () async => ref.invalidate(
              customerDebtDetailProvider(widget.customerId),
            ),
            child: ListView(
              padding: const EdgeInsets.all(16),
              children: [
                Card(
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          detail.customerName,
                          style: const TextStyle(
                              fontSize: 20, fontWeight: FontWeight.w800),
                        ),
                        const SizedBox(height: 8),
                        Row(
                          children: [
                            Expanded(
                              child: Text(
                                tx.transactionNumber,
                                style: const TextStyle(
                                  fontSize: 15,
                                  fontWeight: FontWeight.w700,
                                  color: AppTheme.primaryDark,
                                ),
                              ),
                            ),
                            const SizedBox(width: 8),
                            StatusBadge.forPayment(tx.paymentStatus),
                          ],
                        ),
                        const SizedBox(height: 4),
                        Text(
                          Formatters.tanggalWaktu(tx.createdAt),
                          style: TextStyle(
                              fontSize: 12.5, color: Colors.grey.shade700),
                        ),
                        if ((tx.notes ?? '').trim().isNotEmpty) ...[
                          const SizedBox(height: 10),
                          Container(
                            width: double.infinity,
                            padding: const EdgeInsets.symmetric(
                                horizontal: 10, vertical: 8),
                            decoration: BoxDecoration(
                              color: AppTheme.background,
                              borderRadius: BorderRadius.circular(10),
                            ),
                            child: Row(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Icon(Icons.notes_rounded,
                                    size: 16, color: Colors.grey.shade600),
                                const SizedBox(width: 6),
                                Expanded(
                                  child: Text(
                                    tx.notes!.trim(),
                                    style: TextStyle(
                                      fontSize: 12.5,
                                      color: Colors.grey.shade800,
                                    ),
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ],
                        const Divider(height: 24),
                        Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            _stat('Total', tx.totalAmount,
                                AppTheme.primaryDark),
                            _stat('Dibayar', tx.totalPaid, AppTheme.success),
                            _stat(
                              'Sisa',
                              tx.remainingDebt,
                              tx.remainingDebt > 0
                                  ? AppTheme.danger
                                  : AppTheme.success,
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                ),
                if (tx.items.isNotEmpty) ...[
                  const SizedBox(height: 12),
                  _DebtOrderItemsCard(
                    items: tx.items,
                    expanded: isExpanded,
                    onToggle: () =>
                        setState(() => _itemsExpanded = !isExpanded),
                  ),
                ],
                if (payments.isNotEmpty) ...[
                  const SizedBox(height: 16),
                  const Text(
                    'Riwayat Pembayaran',
                    style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700),
                  ),
                  const SizedBox(height: 8),
                  Card(
                    child: Column(
                      children: payments
                          .map(
                            (p) => ListTile(
                              title: Text(
                                Formatters.rupiah(p.amount),
                                style: const TextStyle(
                                    fontWeight: FontWeight.w700),
                              ),
                              subtitle: Text(
                                '${p.paymentMethod} • ${Formatters.tanggalWaktu(p.paidAt)}'
                                '${(p.notes ?? '').trim().isNotEmpty ? '\n${p.notes!.trim()}' : ''}',
                              ),
                            ),
                          )
                          .toList(),
                    ),
                  ),
                ],
                const SizedBox(height: 16),
                if (tx.remainingDebt > 0)
                  FilledButton.icon(
                    onPressed: () =>
                        _openPaymentDialog(context, ref, detail, tx),
                    icon: const Icon(Icons.payments_outlined),
                    label: const Text('Bayar Utang'),
                  )
                else
                  Container(
                    padding: const EdgeInsets.all(12),
                    decoration: BoxDecoration(
                      color: AppTheme.success.withValues(alpha: 0.1),
                      borderRadius: BorderRadius.circular(12),
                      border: Border.all(
                        color: AppTheme.success.withValues(alpha: 0.3),
                      ),
                    ),
                    child: const Row(
                      children: [
                        Icon(Icons.check_circle_outline,
                            color: AppTheme.success, size: 20),
                        SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            'Utang ini sudah lunas',
                            style: TextStyle(
                              fontWeight: FontWeight.w700,
                              color: AppTheme.success,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
              ],
            ),
          );
        },
      ),
    );
  }

  Widget _stat(String label, int amount, Color color) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label,
            style: TextStyle(fontSize: 11.5, color: Colors.grey.shade600)),
        const SizedBox(height: 2),
        Text(
          Formatters.rupiah(amount),
          style: TextStyle(
              fontSize: 14, fontWeight: FontWeight.w800, color: color),
        ),
      ],
    );
  }
}

class _DebtOrderItemsCard extends StatelessWidget {
  const _DebtOrderItemsCard({
    required this.items,
    required this.expanded,
    required this.onToggle,
  });

  final List<TransactionItemModel> items;
  final bool expanded;
  final VoidCallback onToggle;

  @override
  Widget build(BuildContext context) {
    return Card(
      clipBehavior: Clip.antiAlias,
      child: Column(
        children: [
          InkWell(
            onTap: onToggle,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
              child: Row(
                children: [
                  const Icon(Icons.receipt_long_outlined,
                      size: 18, color: AppTheme.primary),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      'Rincian Pesanan (${items.length})',
                      style: const TextStyle(
                        fontSize: 14,
                        fontWeight: FontWeight.w700,
                        color: AppTheme.primaryDark,
                      ),
                    ),
                  ),
                  Text(
                    expanded ? 'Sembunyikan' : 'Tampilkan',
                    style: const TextStyle(
                      fontSize: 12,
                      fontWeight: FontWeight.w600,
                      color: AppTheme.primary,
                    ),
                  ),
                  const SizedBox(width: 2),
                  Icon(
                    expanded ? Icons.expand_less : Icons.expand_more,
                    size: 20,
                    color: Colors.grey.shade700,
                  ),
                ],
              ),
            ),
          ),
          if (expanded) ...[
            const Divider(height: 1, color: Color(0xFFEAE0D5)),
            Padding(
              padding: const EdgeInsets.fromLTRB(14, 12, 14, 14),
              child: Column(
                children: [
                  for (var i = 0; i < items.length; i++) ...[
                    if (i > 0) const SizedBox(height: 10),
                    Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                items[i].productName,
                                style: const TextStyle(
                                  fontSize: 13,
                                  fontWeight: FontWeight.w600,
                                  color: AppTheme.primaryDark,
                                ),
                              ),
                              const SizedBox(height: 2),
                              Text(
                                '${items[i].quantity} × ${Formatters.rupiah(items[i].unitPrice)}',
                                style: TextStyle(
                                    fontSize: 12, color: Colors.grey.shade600),
                              ),
                            ],
                          ),
                        ),
                        const SizedBox(width: 10),
                        Text(
                          Formatters.rupiah(items[i].subtotal),
                          style: const TextStyle(
                            fontSize: 13,
                            fontWeight: FontWeight.w700,
                            color: AppTheme.primaryDark,
                          ),
                        ),
                      ],
                    ),
                  ],
                ],
              ),
            ),
          ],
        ],
      ),
    );
  }
}
