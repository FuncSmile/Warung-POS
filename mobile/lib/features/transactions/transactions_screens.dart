import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import '../debts/debts_data.dart';
import '../products/products_data.dart';
import '../reports/reports_data.dart';
import '../whatsapp/whatsapp_launcher.dart';
import 'transactions_data.dart';

class TransactionsScreen extends ConsumerStatefulWidget {
  const TransactionsScreen({super.key});

  @override
  ConsumerState<TransactionsScreen> createState() => _TransactionsScreenState();
}

class _TransactionsScreenState extends ConsumerState<TransactionsScreen> {
  String? _typeFilter;
  String? _statusFilter;
  final _searchCtrl = TextEditingController();

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final filter = (
      type: _typeFilter,
      paymentStatus: _statusFilter,
      search: _searchCtrl.text.trim().isEmpty ? null : _searchCtrl.text.trim(),
    );
    final txAsync = ref.watch(transactionsListProvider(filter));

    return Scaffold(
      appBar: AppBar(title: const Text('Riwayat Transaksi')),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 8),
            child: TextField(
              controller: _searchCtrl,
              decoration: const InputDecoration(
                hintText: 'Cari nomor transaksi atau pelanggan...',
                prefixIcon: Icon(Icons.search),
              ),
              onChanged: (_) => setState(() {}),
            ),
          ),
          SizedBox(
            height: 44,
            child: ListView(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 16),
              children: [
                ChoiceChip(
                  label: const Text('Semua'),
                  selected: _typeFilter == null && _statusFilter == null,
                  onSelected: (_) => setState(() {
                    _typeFilter = null;
                    _statusFilter = null;
                  }),
                ),
                const SizedBox(width: 8),
                ChoiceChip(
                  label: const Text('Tunai'),
                  selected: _typeFilter == 'CASH',
                  onSelected: (s) =>
                      setState(() => _typeFilter = s ? 'CASH' : null),
                ),
                const SizedBox(width: 8),
                ChoiceChip(
                  label: const Text('Utang'),
                  selected: _typeFilter == 'CREDIT',
                  onSelected: (s) =>
                      setState(() => _typeFilter = s ? 'CREDIT' : null),
                ),
                const SizedBox(width: 8),
                ChoiceChip(
                  label: const Text('Belum Lunas'),
                  selected: _statusFilter == 'UNPAID',
                  onSelected: (s) =>
                      setState(() => _statusFilter = s ? 'UNPAID' : null),
                ),
                const SizedBox(width: 8),
                ChoiceChip(
                  label: const Text('Sebagian'),
                  selected: _statusFilter == 'PARTIAL',
                  onSelected: (s) =>
                      setState(() => _statusFilter = s ? 'PARTIAL' : null),
                ),
              ],
            ),
          ),
          const SizedBox(height: 8),
          Expanded(
            child: txAsync.when(
              loading: () => const AppLoadingView(),
              error: (err, _) => AppErrorView(
                message: err.toString(),
                onRetry: () => ref.invalidate(transactionsListProvider(filter)),
              ),
              data: (items) {
                if (items.isEmpty) {
                  return const AppEmptyView(
                    icon: Icons.receipt_long_outlined,
                    title: 'Belum ada transaksi',
                    subtitle: 'Catat transaksi pertama Anda melalui tab POS.',
                  );
                }
                return RefreshIndicator(
                  onRefresh: () async =>
                      ref.invalidate(transactionsListProvider(filter)),
                  child: ListView.separated(
                    padding: const EdgeInsets.fromLTRB(16, 4, 16, 24),
                    itemCount: items.length,
                    separatorBuilder: (_, __) => const SizedBox(height: 10),
                    itemBuilder: (ctx, i) {
                      final tx = items[i];
                      final isVoided = tx.transactionStatus == 'VOIDED';
                      return Card(
                        child: ListTile(
                          title: Row(
                            children: [
                              Expanded(
                                child: Text(
                                  tx.transactionNumber,
                                  style: TextStyle(
                                    fontWeight: FontWeight.w700,
                                    decoration: isVoided
                                        ? TextDecoration.lineThrough
                                        : null,
                                  ),
                                ),
                              ),
                              isVoided
                                  ? const StatusBadge(
                                      label: 'Dibatalkan',
                                      color: Colors.grey,
                                    )
                                  : StatusBadge.forPayment(tx.paymentStatus),
                            ],
                          ),
                          subtitle: Padding(
                            padding: const EdgeInsets.only(top: 6),
                            child: Row(
                              mainAxisAlignment: MainAxisAlignment.spaceBetween,
                              children: [
                                Expanded(
                                  child: Text(
                                    '${tx.customerName ?? 'Umum'} • ${tx.transactionType == 'CREDIT' ? 'Utang' : 'Tunai'}\n${Formatters.tanggalWaktu(tx.createdAt)}',
                                    style: TextStyle(
                                        fontSize: 12.5,
                                        color: Colors.grey.shade700),
                                  ),
                                ),
                                Text(
                                  Formatters.rupiah(tx.totalAmount),
                                  style: const TextStyle(
                                    fontSize: 15,
                                    fontWeight: FontWeight.w800,
                                    color: AppTheme.primaryDark,
                                  ),
                                ),
                              ],
                            ),
                          ),
                          onTap: () async {
                            await context.push('/transactions/${tx.id}');
                            ref.invalidate(transactionsListProvider);
                          },
                        ),
                      );
                    },
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

class TransactionDetailScreen extends ConsumerWidget {
  const TransactionDetailScreen({super.key, required this.transactionId});
  final String transactionId;

  Future<void> _showVoidDialog(
      BuildContext context, WidgetRef ref, TransactionDetailModel tx) async {
    final reasonCtrl = TextEditingController();
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Batalkan (Void) Transaksi'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text(
              'Transaksi tidak akan dihapus permanen. Pembayaran yang ada akan direkonsiliasi sebagai refund adjustment.',
            ),
            const SizedBox(height: 12),
            TextField(
              controller: reasonCtrl,
              decoration:
                  const InputDecoration(labelText: 'Alasan Pembatalan *'),
              maxLines: 2,
            ),
          ],
        ),
        actions: [
          TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text('Batal')),
          FilledButton(
            style: FilledButton.styleFrom(
                backgroundColor: AppTheme.danger,
                minimumSize: const Size(110, 40)),
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Void Transaksi'),
          ),
        ],
      ),
    );

    if (confirmed != true) return;
    if (reasonCtrl.text.trim().isEmpty) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Alasan pembatalan wajib diisi')),
        );
      }
      return;
    }

    try {
      await ref
          .read(transactionsRepositoryProvider)
          .voidTransaction(tx.id, reasonCtrl.text.trim());
      ref.invalidate(transactionDetailProvider(tx.id));
      ref.invalidate(transactionsListProvider);
      ref.invalidate(dashboardSummaryProvider);
      ref.invalidate(productsListProvider);
      ref.invalidate(debtsListProvider);
      ref.invalidate(debtSummaryProvider);
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Transaksi berhasil dibatalkan')),
        );
      }
    } catch (e) {
      if (context.mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    }
  }

  Future<void> _sendReceiptWa(TransactionDetailModel tx) async {
    final phone = tx.customerWhatsappPhone;
    if (phone == null || phone.isEmpty) return;
    final itemsText = tx.items
        .map((i) => '- ${i.productName} x${i.quantity} = ${Formatters.rupiah(i.subtotal)}')
        .join('\n');
    final msg = 'Halo ${tx.customerName ?? 'Pelanggan'},\n\n'
        'No. Transaksi: ${tx.transactionNumber}\n'
        'Daftar produk:\n$itemsText\n\n'
        'Total: ${Formatters.rupiah(tx.totalAmount)}\n'
        'Dibayar: ${Formatters.rupiah(tx.totalPaid)}\n'
        'Sisa: ${Formatters.rupiah(tx.remainingDebt)}\n'
        'Status: ${tx.paymentStatus}\n\nTerima kasih.';
    await WhatsAppLauncher.launchClickToChat(phone: phone, message: msg);
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final txAsync = ref.watch(transactionDetailProvider(transactionId));

    return Scaffold(
      appBar: AppBar(title: const Text('Detail Transaksi')),
      body: txAsync.when(
        loading: () => const AppLoadingView(),
        error: (err, _) => AppErrorView(
          message: err.toString(),
          onRetry: () =>
              ref.invalidate(transactionDetailProvider(transactionId)),
        ),
        data: (tx) {
          final isVoided = tx.transactionStatus == 'VOIDED';
          return ListView(
            padding: const EdgeInsets.all(16),
            children: [
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        children: [
                          Expanded(
                            child: Text(
                              tx.transactionNumber,
                              style: const TextStyle(
                                  fontSize: 17, fontWeight: FontWeight.w800),
                            ),
                          ),
                          isVoided
                              ? const StatusBadge(
                                  label: 'Dibatalkan', color: Colors.grey)
                              : StatusBadge.forPayment(tx.paymentStatus),
                        ],
                      ),
                      const SizedBox(height: 6),
                      Text(Formatters.tanggalWaktu(tx.createdAt),
                          style: TextStyle(color: Colors.grey.shade700)),
                      const SizedBox(height: 6),
                      Text(
                          'Pelanggan: ${tx.customerName ?? 'Umum'} • Tipe: ${tx.transactionType == 'CREDIT' ? 'Utang' : 'Tunai'}'),
                      if (isVoided && tx.voidReason != null) ...[
                        const SizedBox(height: 8),
                        Text('Alasan void: ${tx.voidReason}',
                            style: const TextStyle(color: AppTheme.danger)),
                      ],
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      const Text('Item Produk',
                          style: TextStyle(fontWeight: FontWeight.w700)),
                      const SizedBox(height: 10),
                      ...tx.items.map(
                        (item) => Padding(
                          padding: const EdgeInsets.symmetric(vertical: 4),
                          child: Row(
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            children: [
                              Expanded(
                                child: Text(
                                    '${item.productName} (${item.quantity}x ${Formatters.rupiah(item.unitPrice)})'),
                              ),
                              Text(Formatters.rupiah(item.subtotal),
                                  style: const TextStyle(
                                      fontWeight: FontWeight.w600)),
                            ],
                          ),
                        ),
                      ),
                      const Divider(height: 20),
                      _row('Total Transaksi', Formatters.rupiah(tx.totalAmount),
                          bold: true),
                      _row('Total Dibayar', Formatters.rupiah(tx.totalPaid)),
                      _row('Sisa Utang', Formatters.rupiah(tx.remainingDebt),
                          color: tx.remainingDebt > 0
                              ? AppTheme.danger
                              : AppTheme.success),
                    ],
                  ),
                ),
              ),
              if (tx.payments.isNotEmpty) ...[
                const SizedBox(height: 12),
                Card(
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text('Riwayat Pembayaran',
                            style: TextStyle(fontWeight: FontWeight.w700)),
                        const SizedBox(height: 8),
                        ...tx.payments.map(
                          (p) => ListTile(
                            contentPadding: EdgeInsets.zero,
                            dense: true,
                            title: Text(Formatters.rupiah(p.amount),
                                style: const TextStyle(
                                    fontWeight: FontWeight.w700)),
                            subtitle: Text(
                                '${p.paymentMethod} • ${Formatters.tanggalWaktu(p.paidAt)}'),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
              if (tx.adjustments.isNotEmpty) ...[
                const SizedBox(height: 12),
                Card(
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text('Penyesuaian / Refund',
                            style: TextStyle(fontWeight: FontWeight.w700)),
                        const SizedBox(height: 8),
                        ...tx.adjustments.map(
                          (a) => Text(
                              '${a.adjustmentType}: ${Formatters.rupiah(a.amount)} — ${a.reason}'),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
              const SizedBox(height: 16),
              if (!isVoided && tx.remainingDebt > 0 && tx.customerId != null)
                Padding(
                  padding: const EdgeInsets.only(bottom: 10),
                  child: FilledButton.icon(
                    onPressed: () async {
                      await context.push('/debts/customers/${tx.customerId}');
                      ref.invalidate(transactionDetailProvider(tx.id));
                    },
                    icon: const Icon(Icons.payments_outlined),
                    label: const Text('Bayar Utang'),
                  ),
                ),
              if (tx.customerWhatsappPhone != null &&
                  tx.customerWhatsappPhone!.isNotEmpty)
                Padding(
                  padding: const EdgeInsets.only(bottom: 10),
                  child: OutlinedButton.icon(
                    onPressed: () => _sendReceiptWa(tx),
                    icon: const Icon(Icons.chat_outlined,
                        color: AppTheme.success),
                    label: const Text('Kirim Info via WhatsApp'),
                  ),
                ),
              if (!isVoided)
                OutlinedButton.icon(
                  style: OutlinedButton.styleFrom(
                    foregroundColor: AppTheme.danger,
                    side: const BorderSide(color: AppTheme.danger),
                  ),
                  onPressed: () => _showVoidDialog(context, ref, tx),
                  icon: const Icon(Icons.cancel_outlined),
                  label: const Text('Batalkan (Void) Transaksi'),
                ),
            ],
          );
        },
      ),
    );
  }

  Widget _row(String label, String value, {bool bold = false, Color? color}) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 3),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(label,
              style: TextStyle(
                  fontWeight: bold ? FontWeight.w700 : FontWeight.w400)),
          Text(value,
              style: TextStyle(
                fontWeight: bold ? FontWeight.w800 : FontWeight.w600,
                color: color,
              )),
        ],
      ),
    );
  }
}
