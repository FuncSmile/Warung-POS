import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:uuid/uuid.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import '../customers/customers_data.dart';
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

  Future<void> _openCustomerPaymentDialog(
    BuildContext context,
    WidgetRef ref,
    CustomerDebtDetailModel detail,
  ) async {
    final result = await showDialog<CustomerDebtPaymentResultModel>(
      context: context,
      builder: (ctx) => _CustomerDebtPaymentDialog(detail: detail),
    );
    if (!context.mounted || result == null) return;

    ref.invalidate(customerDebtDetailProvider(customerId));
    ref.invalidate(debtsListProvider);
    ref.invalidate(debtSummaryProvider);
    ref.invalidate(dashboardSummaryProvider);
    ref.invalidate(customersListProvider);
    ref.invalidate(customersFilteredListProvider);
    ref.invalidate(transactionsListProvider);
    ref.invalidate(transactionDetailProvider);

    final phone = detail.whatsappPhone;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(
          'Pembayaran berhasil • Sisa ${Formatters.rupiah(result.remainingDebt)}',
        ),
        action: phone != null
            ? SnackBarAction(
                label: 'Kirim WA',
                onPressed: () {
                  final msg =
                      'Halo ${detail.customerName},\nPembayaran sebesar ${Formatters.rupiah(result.amount)} telah diterima.\nTotal utang: ${Formatters.rupiah(result.totalDebt)}\nSudah dibayar: ${Formatters.rupiah(result.totalPaid)}\nSisa utang: ${Formatters.rupiah(result.remainingDebt)}.\nTerima kasih.';
                  WhatsAppLauncher.launchClickToChat(
                    phone: phone,
                    message: msg,
                  );
                },
              )
            : null,
      ),
    );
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
                      if (detail.remainingDebt > 0) ...[
                        const SizedBox(height: 14),
                        FilledButton.icon(
                          key: const Key('customer_debt_pay_button'),
                          onPressed: () => _openCustomerPaymentDialog(
                              context, ref, detail),
                          style: FilledButton.styleFrom(
                            minimumSize: const Size.fromHeight(46),
                          ),
                          icon: const Icon(Icons.payments_outlined),
                          label: const Text('Cicil / Bayar Utang'),
                        ),
                      ],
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
                  clipBehavior: Clip.antiAlias,
                  child: InkWell(
                    onTap: () => context.push(
                      '/debts/customers/${detail.customerId}/transactions/${tx.id}',
                    ),
                    child: Padding(
                      padding: const EdgeInsets.all(14),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Expanded(
                                child: Text(
                                  tx.transactionNumber,
                                  style: const TextStyle(
                                      fontWeight: FontWeight.w700),
                                ),
                              ),
                              const SizedBox(width: 8),
                              StatusBadge.forPayment(tx.paymentStatus),
                              const SizedBox(width: 2),
                              Icon(Icons.chevron_right_rounded,
                                  size: 20, color: Colors.grey.shade500),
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
                        ],
                      ),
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

class _CustomerDebtPaymentDialog extends ConsumerStatefulWidget {
  const _CustomerDebtPaymentDialog({required this.detail});

  final CustomerDebtDetailModel detail;

  @override
  ConsumerState<_CustomerDebtPaymentDialog> createState() =>
      _CustomerDebtPaymentDialogState();
}

class _CustomerDebtPaymentDialogState
    extends ConsumerState<_CustomerDebtPaymentDialog> {
  final _amountCtrl = TextEditingController();
  final _notesCtrl = TextEditingController();
  String _method = 'CASH';
  bool _submitting = false;
  String? _error;
  String _idempotencyKey = const Uuid().v4();
  String? _lastPayload;

  @override
  void initState() {
    super.initState();
    _amountCtrl.addListener(_onAmountChanged);
  }

  void _onAmountChanged() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    _amountCtrl.removeListener(_onAmountChanged);
    _amountCtrl.dispose();
    _notesCtrl.dispose();
    super.dispose();
  }

  int? _parseAmount() {
    final raw = _amountCtrl.text.trim();
    final isValidDigits = RegExp(r'^\d+$').hasMatch(raw);
    final isValidGrouped = RegExp(r'^\d{1,3}(\.\d{3})*$').hasMatch(raw);
    if (!isValidDigits && !isValidGrouped) return null;
    return int.tryParse(raw.replaceAll('.', ''));
  }

  List<TransactionSummaryModel> _unpaidOldestFirst() {
    final list = widget.detail.transactions
        .where((tx) => tx.remainingDebt > 0)
        .toList();
    list.sort((a, b) => a.createdAt.compareTo(b.createdAt));
    return list;
  }

  List<({TransactionSummaryModel tx, int amount})> _previewAllocation(
      int amount) {
    var left = amount;
    final out = <({TransactionSummaryModel tx, int amount})>[];
    for (final tx in _unpaidOldestFirst()) {
      if (left <= 0) break;
      final alloc = tx.remainingDebt < left ? tx.remainingDebt : left;
      out.add((tx: tx, amount: alloc));
      left -= alloc;
    }
    return out;
  }

  Future<void> _submit() async {
    final amount = _parseAmount();
    if (amount == null ||
        amount <= 0 ||
        amount > widget.detail.remainingDebt) {
      setState(() {
        _error =
            'Nominal pembayaran harus > 0 dan tidak melebihi sisa utang (${Formatters.rupiah(widget.detail.remainingDebt)})';
      });
      return;
    }

    final notes = _notesCtrl.text.trim();
    final payload = '$amount|$_method|$notes';
    if (_lastPayload != payload) {
      _idempotencyKey = const Uuid().v4();
      _lastPayload = payload;
    }

    setState(() {
      _submitting = true;
      _error = null;
    });

    try {
      final result = await ref.read(debtsRepositoryProvider).payCustomerDebt(
            customerId: widget.detail.customerId,
            amount: amount,
            paymentMethod: _method,
            notes: notes.isEmpty ? null : notes,
            idempotencyKey: _idempotencyKey,
          );
      if (mounted) {
        Navigator.of(context).pop(result);
      }
    } catch (e) {
      if (mounted) {
        setState(() {
          _submitting = false;
          _error = e.toString();
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final detail = widget.detail;
    final amount = _parseAmount();
    final preview = (amount != null &&
            amount > 0 &&
            amount <= detail.remainingDebt)
        ? _previewAllocation(amount)
        : const <({TransactionSummaryModel tx, int amount})>[];

    return AlertDialog(
      title: const Text('Cicil / Bayar Utang'),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              detail.customerName,
              style: const TextStyle(fontWeight: FontWeight.w700),
            ),
            const SizedBox(height: 6),
            Text(
              'Total utang: ${Formatters.rupiah(detail.totalDebt)}\n'
              'Sudah dibayar: ${Formatters.rupiah(detail.totalPaid)}\n'
              'Sisa utang: ${Formatters.rupiah(detail.remainingDebt)}',
            ),
            const SizedBox(height: 12),
            TextField(
              key: const Key('customer_debt_payment_amount_field'),
              controller: _amountCtrl,
              enabled: !_submitting,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: 'Jumlah Pembayaran',
                prefixText: 'Rp',
                suffixIcon: TextButton(
                  onPressed: _submitting
                      ? null
                      : () {
                          _amountCtrl.text =
                              detail.remainingDebt.toString();
                        },
                  child: const Text('Lunasi'),
                ),
              ),
            ),
            if (preview.isNotEmpty) ...[
              const SizedBox(height: 10),
              const Text(
                'Alokasi otomatis (utang terlama dulu):',
                style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 4),
              for (final p in preview)
                Padding(
                  padding: const EdgeInsets.only(bottom: 2),
                  child: Row(
                    children: [
                      Expanded(
                        child: Text(
                          p.tx.transactionNumber,
                          style: const TextStyle(fontSize: 12.5),
                        ),
                      ),
                      Text(
                        Formatters.rupiah(p.amount),
                        style: const TextStyle(
                          fontSize: 12.5,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ],
                  ),
                ),
            ],
            const SizedBox(height: 10),
            DropdownButtonFormField<String>(
              initialValue: _method,
              decoration:
                  const InputDecoration(labelText: 'Metode Pembayaran'),
              items: const [
                DropdownMenuItem(value: 'CASH', child: Text('Tunai')),
                DropdownMenuItem(
                    value: 'BANK_TRANSFER', child: Text('Transfer Bank')),
                DropdownMenuItem(value: 'QRIS', child: Text('QRIS')),
                DropdownMenuItem(value: 'OTHER', child: Text('Lainnya')),
              ],
              onChanged: _submitting
                  ? null
                  : (v) => setState(() => _method = v ?? 'CASH'),
            ),
            const SizedBox(height: 10),
            TextField(
              controller: _notesCtrl,
              enabled: !_submitting,
              decoration:
                  const InputDecoration(labelText: 'Catatan (opsional)'),
            ),
            if (_error != null) ...[
              const SizedBox(height: 10),
              Text(
                _error!,
                style: const TextStyle(
                  color: AppTheme.danger,
                  fontSize: 12.5,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _submitting ? null : () => Navigator.pop(context),
          child: const Text('Batal'),
        ),
        FilledButton(
          key: const Key('customer_debt_payment_submit_button'),
          style: FilledButton.styleFrom(minimumSize: const Size(100, 40)),
          onPressed: _submitting ? null : _submit,
          child: _submitting
              ? const SizedBox(
                  width: 18,
                  height: 18,
                  child: CircularProgressIndicator(strokeWidth: 2),
                )
              : const Text('Simpan'),
        ),
      ],
    );
  }
}
