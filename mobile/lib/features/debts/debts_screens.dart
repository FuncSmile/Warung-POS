import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:uuid/uuid.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import '../reports/reports_data.dart';
import '../transactions/transactions_data.dart';
import '../whatsapp/whatsapp_launcher.dart';
import 'debts_data.dart';

class DebtsScreen extends ConsumerStatefulWidget {
  const DebtsScreen({super.key});

  @override
  ConsumerState<DebtsScreen> createState() => _DebtsScreenState();
}

class _DebtsScreenState extends ConsumerState<DebtsScreen> {
  final _searchCtrl = TextEditingController();

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final search = _searchCtrl.text.trim().isEmpty ? null : _searchCtrl.text.trim();
    final summaryAsync = ref.watch(debtSummaryProvider);
    final debtsAsync = ref.watch(debtsListProvider(search));

    return Scaffold(
      appBar: AppBar(
        title: const Text('Utang Pelanggan'),
        actions: [
          IconButton(
            tooltip: 'Reminder Utang',
            icon: const Icon(Icons.notifications_active_outlined),
            onPressed: () => context.push('/reminders'),
          ),
        ],
      ),
      body: RefreshIndicator(
        onRefresh: () async {
          ref.invalidate(debtSummaryProvider);
          ref.invalidate(debtsListProvider(search));
        },
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            summaryAsync.when(
              loading: () => const LinearProgressIndicator(),
              error: (err, _) => Text(err.toString()),
              data: (s) => Card(
                color: AppTheme.primaryDark,
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      const Text('Total Sisa Utang',
                          style: TextStyle(color: Colors.white70)),
                      const SizedBox(height: 4),
                      Text(
                        Formatters.rupiah(s.totalOutstandingDebt),
                        style: const TextStyle(
                            color: Colors.white,
                            fontSize: 26,
                            fontWeight: FontWeight.w800),
                      ),
                      const SizedBox(height: 10),
                      Row(
                        children: [
                          Text(
                            '${s.totalDebtCustomers} pelanggan • ${s.totalUnpaidTransactions} transaksi',
                            style: const TextStyle(
                                color: Colors.white70, fontSize: 12.5),
                          ),
                        ],
                      ),
                      const SizedBox(height: 6),
                      Text(
                        'Tertagih hari ini: ${Formatters.rupiah(s.collectedToday)}',
                        style: const TextStyle(
                            color: Color(0xFFFFD8A8),
                            fontWeight: FontWeight.w600),
                      ),
                    ],
                  ),
                ),
              ),
            ),
            const SizedBox(height: 14),
            TextField(
              controller: _searchCtrl,
              decoration: const InputDecoration(
                hintText: 'Cari nama pelanggan berutang...',
                prefixIcon: Icon(Icons.search),
              ),
              onChanged: (_) => setState(() {}),
            ),
            const SizedBox(height: 12),
            debtsAsync.when(
              loading: () => const AppLoadingView(),
              error: (err, _) => AppErrorView(
                message: err.toString(),
                onRetry: () => ref.invalidate(debtsListProvider(search)),
              ),
              data: (items) {
                if (items.isEmpty) {
                  return const AppEmptyView(
                    icon: Icons.check_circle_outline,
                    title: 'Tidak ada utang aktif',
                    subtitle: 'Semua transaksi utang telah lunas.',
                  );
                }
                return Column(
                  children: items
                      .map(
                        (d) => Card(
                          margin: const EdgeInsets.only(bottom: 10),
                          child: ListTile(
                            leading: CircleAvatar(
                              backgroundColor:
                                  AppTheme.danger.withValues(alpha: 0.12),
                              child: Text(
                                d.customerName.isNotEmpty
                                    ? d.customerName[0].toUpperCase()
                                    : '?',
                                style: const TextStyle(
                                    color: AppTheme.danger,
                                    fontWeight: FontWeight.w700),
                              ),
                            ),
                            title: Text(d.customerName,
                                style: const TextStyle(
                                    fontWeight: FontWeight.w700)),
                            subtitle: Text(
                              '${d.unpaidTransactionCount} transaksi belum lunas • Dibayar ${Formatters.rupiah(d.totalPaid)}',
                            ),
                            trailing: Text(
                              Formatters.rupiah(d.remainingDebt),
                              style: const TextStyle(
                                color: AppTheme.danger,
                                fontSize: 15,
                                fontWeight: FontWeight.w800,
                              ),
                            ),
                            onTap: () async {
                              await context
                                  .push('/debts/customers/${d.customerId}');
                              ref.invalidate(debtsListProvider);
                              ref.invalidate(debtSummaryProvider);
                            },
                          ),
                        ),
                      )
                      .toList(),
                );
              },
            ),
          ],
        ),
      ),
    );
  }
}

class CustomerDebtDetailScreen extends ConsumerWidget {
  const CustomerDebtDetailScreen({super.key, required this.customerId});
  final String customerId;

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
      ref.invalidate(customerDebtDetailProvider(customerId));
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
  Widget build(BuildContext context, WidgetRef ref) {
    final detailAsync = ref.watch(customerDebtDetailProvider(customerId));

    return Scaffold(
      appBar: AppBar(title: const Text('Detail Utang Pelanggan')),
      body: detailAsync.when(
        loading: () => const AppLoadingView(),
        error: (err, _) => AppErrorView(
          message: err.toString(),
          onRetry: () => ref.invalidate(customerDebtDetailProvider(customerId)),
        ),
        data: (detail) => RefreshIndicator(
          onRefresh: () async =>
              ref.invalidate(customerDebtDetailProvider(customerId)),
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(detail.customerName,
                          style: const TextStyle(
                              fontSize: 20, fontWeight: FontWeight.w800)),
                      if (detail.whatsappPhone != null)
                        Text(
                            'WA: ${detail.whatsappPhone} • ${detail.whatsappOptIn ? 'Opt-in aktif' : 'Belum opt-in'}'),
                      const Divider(height: 20),
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          _stat('Total Utang', detail.totalDebt,
                              AppTheme.primaryDark),
                          _stat('Total Bayar', detail.totalPaid,
                              AppTheme.success),
                          _stat('Sisa Utang', detail.remainingDebt,
                              AppTheme.danger),
                        ],
                      ),
                      if (detail.clickToChatUrl != null) ...[
                        const SizedBox(height: 14),
                        OutlinedButton.icon(
                          onPressed: () => WhatsAppLauncher.launchUrlString(
                              detail.clickToChatUrl!),
                          icon: const Icon(Icons.chat_outlined,
                              color: AppTheme.success),
                          label: const Text('Kirim Reminder WhatsApp'),
                        ),
                      ],
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 16),
              const Text('Daftar Transaksi Utang',
                  style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
              const SizedBox(height: 8),
              ...detail.transactions.map(
                (tx) => Card(
                  margin: const EdgeInsets.only(bottom: 10),
                  child: Padding(
                    padding: const EdgeInsets.all(14),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            Text(tx.transactionNumber,
                                style: const TextStyle(
                                    fontWeight: FontWeight.w700)),
                            StatusBadge.forPayment(tx.paymentStatus),
                          ],
                        ),
                        const SizedBox(height: 4),
                        Text(Formatters.tanggalWaktu(tx.createdAt),
                            style: TextStyle(
                                fontSize: 12, color: Colors.grey.shade700)),
                        const SizedBox(height: 6),
                        Text(
                          'Total ${Formatters.rupiah(tx.totalAmount)} • Dibayar ${Formatters.rupiah(tx.totalPaid)} • Sisa ${Formatters.rupiah(tx.remainingDebt)}',
                          style: const TextStyle(fontWeight: FontWeight.w600),
                        ),
                        if (tx.remainingDebt > 0) ...[
                          const SizedBox(height: 10),
                          FilledButton.icon(
                            onPressed: () =>
                                _openPaymentDialog(context, ref, detail, tx),
                            icon: const Icon(Icons.payments_outlined),
                            label: const Text('Bayar Utang'),
                          ),
                        ],
                      ],
                    ),
                  ),
                ),
              ),
              if (detail.paymentHistory.isNotEmpty) ...[
                const SizedBox(height: 12),
                const Text('Riwayat Pembayaran',
                    style:
                        TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
                const SizedBox(height: 8),
                Card(
                  child: Column(
                    children: detail.paymentHistory
                        .map(
                          (p) => ListTile(
                            title: Text(Formatters.rupiah(p.amount),
                                style: const TextStyle(
                                    fontWeight: FontWeight.w700)),
                            subtitle: Text(
                                '${p.transactionNumber ?? ''} • ${p.paymentMethod} • ${Formatters.tanggalWaktu(p.paidAt)}'),
                          ),
                        )
                        .toList(),
                  ),
                ),
              ],
            ],
          ),
        ),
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
