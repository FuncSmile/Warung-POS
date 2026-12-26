import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import '../customers/customers_data.dart';
import '../debts/debts_data.dart';
import '../products/products_data.dart';
import '../reports/reports_data.dart';
import '../transactions/transactions_data.dart';
import '../whatsapp/whatsapp_launcher.dart';
import 'pos_provider.dart';

class PosScreen extends ConsumerStatefulWidget {
  const PosScreen({super.key});

  @override
  ConsumerState<PosScreen> createState() => _PosScreenState();
}

class _PosScreenState extends ConsumerState<PosScreen> {
  final _searchCtrl = TextEditingController();
  String? _selectedCategory;

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  void _openCheckoutSheet() {
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(20)),
      ),
      builder: (_) => const _CheckoutSheet(),
    );
  }

  @override
  Widget build(BuildContext context) {
    final filter = (
      search: _searchCtrl.text.trim().isEmpty ? null : _searchCtrl.text.trim(),
      categoryId: _selectedCategory,
      isActive: true,
    );
    final productsAsync = ref.watch(productsListProvider(filter));
    final categoriesAsync = ref.watch(categoriesProvider);
    final cart = ref.watch(posCartProvider);

    return Scaffold(
      appBar: AppBar(
        title: const Text('Kasir (POS)'),
        actions: [
          IconButton(
            tooltip: 'Sinkronkan Data',
            icon: const Icon(Icons.refresh),
            onPressed: () {
              ref.invalidate(productsListProvider(filter));
              ref.invalidate(categoriesProvider);
              ref.invalidate(customersListProvider);
            },
          ),
          if (cart.items.isNotEmpty)
            TextButton(
              onPressed: () => ref.read(posCartProvider.notifier).clear(),
              child: const Text('Kosongkan'),
            ),
        ],
      ),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 10, 16, 8),
            child: TextField(
              controller: _searchCtrl,
              decoration: const InputDecoration(
                hintText: 'Cari produk untuk ditambahkan...',
                prefixIcon: Icon(Icons.search),
              ),
              onChanged: (_) => setState(() {}),
            ),
          ),
          SizedBox(
            height: 42,
            child: ListView(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 16),
              children: [
                ChoiceChip(
                  label: const Text('Semua'),
                  selected: _selectedCategory == null,
                  onSelected: (_) => setState(() => _selectedCategory = null),
                ),
                const SizedBox(width: 8),
                ...categoriesAsync.maybeWhen(
                  data: (cats) => cats.map(
                    (c) => Padding(
                      padding: const EdgeInsets.only(right: 8),
                      child: ChoiceChip(
                        label: Text(c.name),
                        selected: _selectedCategory == c.id,
                        onSelected: (sel) => setState(
                            () => _selectedCategory = sel ? c.id : null),
                      ),
                    ),
                  ),
                  orElse: () => const <Widget>[],
                ),
              ],
            ),
          ),
          const SizedBox(height: 8),
          Expanded(
            child: productsAsync.when(
              loading: () => const AppLoadingView(),
              error: (err, _) => AppErrorView(
                message: err.toString(),
                onRetry: () => ref.invalidate(productsListProvider(filter)),
              ),
              data: (products) {
                if (products.isEmpty) {
                  return AppEmptyView(
                    icon: Icons.storefront_outlined,
                    title: 'Tidak ada produk aktif',
                    subtitle: 'Tambahkan produk terlebih dahulu di tab Produk.',
                    action: FilledButton(
                      onPressed: () => context.push('/products/new'),
                      child: const Text('Tambah Produk'),
                    ),
                  );
                }
                return RefreshIndicator(
                  onRefresh: () async {
                    ref.invalidate(productsListProvider(filter));
                    ref.invalidate(categoriesProvider);
                    ref.invalidate(customersListProvider);
                  },
                  child: GridView.builder(
                    physics: const AlwaysScrollableScrollPhysics(),
                    padding: const EdgeInsets.fromLTRB(16, 4, 16, 100),
                  gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                    crossAxisCount: 2,
                    mainAxisSpacing: 10,
                    crossAxisSpacing: 10,
                    childAspectRatio: 1.25,
                  ),
                  itemCount: products.length,
                  itemBuilder: (ctx, i) {
                    final p = products[i];
                    final qtyInCart = cart.items
                        .where((l) => l.product.id == p.id)
                        .fold(0, (s, l) => s + l.quantity);
                    return Card(
                      clipBehavior: Clip.antiAlias,
                      child: InkWell(
                        onTap: () =>
                            ref.read(posCartProvider.notifier).addProduct(p),
                        child: Padding(
                          padding: const EdgeInsets.all(12),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            children: [
                              Row(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Expanded(
                                    child: Text(
                                      p.name,
                                      maxLines: 2,
                                      overflow: TextOverflow.ellipsis,
                                      style: const TextStyle(
                                          fontWeight: FontWeight.w700,
                                          fontSize: 14.5),
                                    ),
                                  ),
                                  if (qtyInCart > 0)
                                    CircleAvatar(
                                      radius: 12,
                                      backgroundColor: AppTheme.primary,
                                      child: Text(
                                        '$qtyInCart',
                                        style: const TextStyle(
                                            color: Colors.white,
                                            fontSize: 11,
                                            fontWeight: FontWeight.w700),
                                      ),
                                    ),
                                ],
                              ),
                              Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  if (p.stock != null)
                                    Text(
                                      'Stok: ${p.stock}',
                                      style: TextStyle(
                                          fontSize: 11.5,
                                          color: Colors.grey.shade600),
                                    ),
                                  Text(
                                    Formatters.rupiah(p.sellingPrice),
                                    style: const TextStyle(
                                      fontSize: 16,
                                      fontWeight: FontWeight.w800,
                                      color: AppTheme.primaryDark,
                                    ),
                                  ),
                                ],
                              ),
                            ],
                          ),
                        ),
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
      bottomSheet: cart.items.isEmpty
          ? null
          : SafeArea(
              child: Container(
                padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
                decoration: const BoxDecoration(
                  color: Colors.white,
                  border: Border(top: BorderSide(color: Color(0xFFEAE0D5))),
                ),
                child: FilledButton(
                  key: const Key('pos_open_cart_button'),
                  onPressed: _openCheckoutSheet,
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Text('${cart.totalItemCount} item'),
                      Text(
                          'Bayar • ${Formatters.rupiah(cart.previewTotal)}'),
                    ],
                  ),
                ),
              ),
            ),
    );
  }
}

class _CheckoutSheet extends ConsumerStatefulWidget {
  const _CheckoutSheet();

  @override
  ConsumerState<_CheckoutSheet> createState() => _CheckoutSheetState();
}

class _CheckoutSheetState extends ConsumerState<_CheckoutSheet> {
  final _paymentCtrl = TextEditingController();
  final _notesCtrl = TextEditingController();

  @override
  void dispose() {
    _paymentCtrl.dispose();
    _notesCtrl.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    final notifier = ref.read(posCartProvider.notifier);
    final raw = _paymentCtrl.text.trim();
    if (raw.isEmpty) {
      notifier.setInitialPayment(null);
    } else {
      final isValidDigits = RegExp(r'^\d+$').hasMatch(raw);
      final isValidGrouped = RegExp(r'^\d{1,3}(\.\d{3})*$').hasMatch(raw);
      if (!isValidDigits && !isValidGrouped) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Nominal pembayaran tidak valid')),
        );
        return;
      }
      final parsed = int.tryParse(raw.replaceAll('.', ''));
      if (parsed == null || parsed < 0) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Nominal pembayaran tidak valid')),
        );
        return;
      }
      notifier.setInitialPayment(parsed);
    }

    final result = await notifier.submit(notes: _notesCtrl.text.trim());
    if (result == null || !mounted) return;

    // Refresh dashboard/reports/debts/history caches
    ref.invalidate(dashboardSummaryProvider);
    ref.invalidate(transactionsListProvider);
    ref.invalidate(debtsListProvider);
    ref.invalidate(debtSummaryProvider);
    ref.invalidate(productsListProvider);

    Navigator.pop(context);
    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Transaksi Berhasil'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('No: ${result.transactionNumber}'),
            Text('Total: ${Formatters.rupiah(result.totalAmount)}'),
            Text('Dibayar: ${Formatters.rupiah(result.totalPaid)}'),
            if (result.changeAmount > 0)
              Text('Kembalian: ${Formatters.rupiah(result.changeAmount)}'),
            if (result.remainingDebt > 0)
              Text(
                'Sisa Utang: ${Formatters.rupiah(result.remainingDebt)}',
                style: const TextStyle(
                    color: AppTheme.danger, fontWeight: FontWeight.w700),
              ),
          ],
        ),
        actions: [
          if (result.customerWhatsappPhone != null &&
              result.customerWhatsappPhone!.isNotEmpty)
            TextButton.icon(
              onPressed: () {
                final msg =
                    'Halo ${result.customerName ?? 'Pelanggan'},\nTransaksi ${result.transactionNumber}\nTotal: ${Formatters.rupiah(result.totalAmount)}\nDibayar: ${Formatters.rupiah(result.totalPaid)}\nSisa: ${Formatters.rupiah(result.remainingDebt)}\nStatus: ${result.paymentStatus}';
                WhatsAppLauncher.launchClickToChat(
                  phone: result.customerWhatsappPhone!,
                  message: msg,
                );
              },
              icon: const Icon(Icons.chat_outlined),
              label: const Text('Kirim WA'),
            ),
          FilledButton(
            style: FilledButton.styleFrom(minimumSize: const Size(88, 40)),
            onPressed: () => Navigator.pop(ctx),
            child: const Text('Selesai'),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final cart = ref.watch(posCartProvider);
    final customersAsync = ref.watch(customersListProvider(null));

    return DraggableScrollableSheet(
      expand: false,
      initialChildSize: 0.85,
      maxChildSize: 0.95,
      builder: (ctx, scrollCtrl) => Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.of(context).viewInsets.bottom,
        ),
        child: ListView(
          controller: scrollCtrl,
          padding: const EdgeInsets.all(16),
          children: [
            const Text('Keranjang & Pembayaran',
                style: TextStyle(fontSize: 18, fontWeight: FontWeight.w800)),
            const SizedBox(height: 12),
            ...cart.items.map(
              (line) => Card(
                margin: const EdgeInsets.only(bottom: 8),
                child: ListTile(
                  title: Text(line.product.name,
                      style: const TextStyle(fontWeight: FontWeight.w700)),
                  subtitle: Text(
                      '${Formatters.rupiah(line.product.sellingPrice)} • Subtotal ${Formatters.rupiah(line.subtotal)}'),
                  trailing: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      IconButton(
                        icon: const Icon(Icons.remove_circle_outline),
                        onPressed: () => ref
                            .read(posCartProvider.notifier)
                            .updateQuantity(line.product.id, line.quantity - 1),
                      ),
                      Text('${line.quantity}',
                          style: const TextStyle(fontWeight: FontWeight.w700)),
                      IconButton(
                        icon: const Icon(Icons.add_circle_outline),
                        onPressed: () => ref
                            .read(posCartProvider.notifier)
                            .updateQuantity(line.product.id, line.quantity + 1),
                      ),
                    ],
                  ),
                ),
              ),
            ),
            const SizedBox(height: 10),
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                const Text('Estimasi Total',
                    style: TextStyle(fontWeight: FontWeight.w600)),
                Text(
                  Formatters.rupiah(cart.previewTotal),
                  style: const TextStyle(
                      fontSize: 18,
                      fontWeight: FontWeight.w800,
                      color: AppTheme.primaryDark),
                ),
              ],
            ),
            const SizedBox(height: 14),
            SegmentedButton<String>(
              segments: const [
                ButtonSegment(value: 'CASH', label: Text('Tunai')),
                ButtonSegment(value: 'CREDIT', label: Text('Utang')),
              ],
              selected: {cart.transactionType},
              onSelectionChanged: (sel) => ref
                  .read(posCartProvider.notifier)
                  .setTransactionType(sel.first),
            ),
            const SizedBox(height: 14),
            customersAsync.when(
              loading: () => const LinearProgressIndicator(),
              error: (_, __) => const Text('Gagal memuat daftar pelanggan'),
              data: (customers) => Row(
                children: [
                  Expanded(
                    child: DropdownButtonFormField<String?>(
                      initialValue: cart.customerId,
                      decoration: InputDecoration(
                        labelText: cart.transactionType == 'CREDIT'
                            ? 'Pelanggan *'
                            : 'Pelanggan (opsional)',
                      ),
                      items: [
                        const DropdownMenuItem(
                            value: null, child: Text('Umum / Tanpa Pelanggan')),
                        ...customers.map((c) => DropdownMenuItem(
                            value: c.id, child: Text(c.name))),
                      ],
                      onChanged: (v) {
                        final matched =
                            customers.where((c) => c.id == v).firstOrNull;
                        ref
                            .read(posCartProvider.notifier)
                            .setCustomer(v, matched?.name);
                      },
                    ),
                  ),
                  IconButton(
                    tooltip: 'Tambah Pelanggan Baru',
                    icon: const Icon(Icons.person_add_outlined),
                    onPressed: () async {
                      await context.push('/customers/new');
                      ref.invalidate(customersListProvider);
                    },
                  ),
                ],
              ),
            ),
            const SizedBox(height: 14),
            DropdownButtonFormField<String>(
              initialValue: cart.paymentMethod,
              decoration:
                  const InputDecoration(labelText: 'Metode Pembayaran'),
              items: const [
                DropdownMenuItem(value: 'CASH', child: Text('Tunai (CASH)')),
                DropdownMenuItem(
                    value: 'BANK_TRANSFER', child: Text('Transfer Bank')),
              ],
              onChanged: (v) {
                if (v != null) {
                  ref.read(posCartProvider.notifier).setPaymentMethod(v);
                }
              },
            ),
            const SizedBox(height: 14),
            TextField(
              controller: _paymentCtrl,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: cart.transactionType == 'CREDIT'
                    ? 'Pembayaran Awal (opsional)'
                    : 'Uang Diterima (opsional, default pas)',
                prefixText: 'Rp',
              ),
            ),
            const SizedBox(height: 14),
            TextField(
              controller: _notesCtrl,
              decoration: const InputDecoration(labelText: 'Catatan (opsional)'),
            ),
            if (cart.errorMessage != null) ...[
              const SizedBox(height: 12),
              Text(cart.errorMessage!,
                  style: const TextStyle(color: AppTheme.danger)),
            ],
            const SizedBox(height: 18),
            FilledButton(
              key: const Key('pos_submit_button'),
              onPressed: cart.isSubmitting ? null : _submit,
              child: Text(
                  cart.isSubmitting ? 'Menyimpan...' : 'Simpan Transaksi'),
            ),
          ],
        ),
      ),
    );
  }
}
