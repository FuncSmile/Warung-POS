import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import 'customers_data.dart';

class CustomersScreen extends ConsumerStatefulWidget {
  const CustomersScreen({super.key});

  @override
  ConsumerState<CustomersScreen> createState() => _CustomersScreenState();
}

class _CustomersScreenState extends ConsumerState<CustomersScreen> {
  final _searchCtrl = TextEditingController();
  bool? _isActiveFilter = true;

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  void _refreshLists() {
    ref.invalidate(customersFilteredListProvider);
    ref.invalidate(customersListProvider);
  }

  Future<void> _confirmAndDelete(CustomerModel c) async {
    final ok = await showAppConfirmDialog(
      context,
      title: 'Hapus Pelanggan',
      message: c.remainingDebt > 0
          ? 'Pelanggan ${c.name} masih memiliki sisa utang ${Formatters.rupiah(c.remainingDebt)}. Lunasi utang terlebih dahulu sebelum menghapus atau menonaktifkan pelanggan.'
          : 'Hapus pelanggan ${c.name}? Jika pelanggan sudah memiliki riwayat transaksi, data akan dinonaktifkan (diarsipkan) agar riwayat tetap aman.',
      confirmLabel: 'Hapus',
      isDestructive: true,
    );
    if (!ok || !mounted) return;

    try {
      final msg =
          await ref.read(customersRepositoryProvider).deleteCustomer(c.id);
      _refreshLists();
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(msg)));
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    }
  }

  Future<void> _reactivate(CustomerModel c) async {
    try {
      await ref
          .read(customersRepositoryProvider)
          .updateCustomer(c.id, isActive: true);
      _refreshLists();
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Pelanggan ${c.name} diaktifkan kembali')),
        );
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final filter = (
      search: _searchCtrl.text.trim().isEmpty ? null : _searchCtrl.text.trim(),
      isActive: _isActiveFilter,
    );
    final customersAsync = ref.watch(customersFilteredListProvider(filter));

    return Scaffold(
      appBar: AppBar(title: const Text('Pelanggan')),
      floatingActionButton: FloatingActionButton.extended(
        onPressed: () async {
          await context.push('/customers/new');
          _refreshLists();
        },
        icon: const Icon(Icons.person_add_outlined),
        label: const Text('Tambah'),
      ),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 8),
            child: TextField(
              controller: _searchCtrl,
              decoration: const InputDecoration(
                hintText: 'Cari nama atau nomor pelanggan...',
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
                FilterChip(
                  label: const Text('Aktif'),
                  selected: _isActiveFilter == true,
                  onSelected: (_) => setState(() => _isActiveFilter = true),
                ),
                const SizedBox(width: 8),
                FilterChip(
                  label: const Text('Arsip'),
                  selected: _isActiveFilter == false,
                  onSelected: (_) => setState(() => _isActiveFilter = false),
                ),
                const SizedBox(width: 8),
                FilterChip(
                  label: const Text('Semua'),
                  selected: _isActiveFilter == null,
                  onSelected: (_) => setState(() => _isActiveFilter = null),
                ),
              ],
            ),
          ),
          const SizedBox(height: 8),
          Expanded(
            child: customersAsync.when(
              loading: () => const AppLoadingView(),
              error: (err, _) => AppErrorView(
                message: err.toString(),
                onRetry: () =>
                    ref.invalidate(customersFilteredListProvider(filter)),
              ),
              data: (customers) {
                if (customers.isEmpty) {
                  return const AppEmptyView(
                    icon: Icons.people_outline,
                    title: 'Belum ada pelanggan',
                    subtitle:
                        'Tambahkan pelanggan untuk pencatatan utang & WhatsApp.',
                  );
                }
                return RefreshIndicator(
                  onRefresh: () async => _refreshLists(),
                  child: ListView.separated(
                    padding: const EdgeInsets.fromLTRB(16, 0, 16, 96),
                    itemCount: customers.length,
                    separatorBuilder: (_, __) => const SizedBox(height: 10),
                    itemBuilder: (ctx, i) {
                      final c = customers[i];
                      return Card(
                        child: ListTile(
                          leading: CircleAvatar(
                            backgroundColor: c.isActive
                                ? AppTheme.primary.withValues(alpha: 0.12)
                                : Colors.grey.shade200,
                            child: Text(
                              c.name.isNotEmpty ? c.name[0].toUpperCase() : '?',
                              style: TextStyle(
                                color: c.isActive
                                    ? AppTheme.primaryDark
                                    : Colors.grey.shade600,
                                fontWeight: FontWeight.w700,
                              ),
                            ),
                          ),
                          title: Text(c.name,
                              style:
                                  const TextStyle(fontWeight: FontWeight.w700)),
                          subtitle: Text(
                            [
                              c.whatsappPhone ?? c.phone ?? 'Tanpa nomor',
                              if (c.whatsappOptIn) 'Opt-in WA',
                              if (!c.isActive) 'Nonaktif',
                            ].join(' • '),
                          ),
                          trailing: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              if (c.remainingDebt > 0)
                                Padding(
                                  padding: const EdgeInsets.only(right: 4),
                                  child: Text(
                                    Formatters.rupiah(c.remainingDebt),
                                    style: const TextStyle(
                                      color: AppTheme.danger,
                                      fontWeight: FontWeight.w700,
                                      fontSize: 12.5,
                                    ),
                                  ),
                                ),
                              PopupMenuButton<String>(
                                key: Key('customer_more_actions_${c.id}'),
                                tooltip: 'Aksi lainnya',
                                onSelected: (action) async {
                                  switch (action) {
                                    case 'detail':
                                      context.push('/debts/customers/${c.id}');
                                      break;
                                    case 'edit':
                                      await context.push(
                                        '/customers/${c.id}/edit',
                                        extra: c,
                                      );
                                      _refreshLists();
                                      break;
                                    case 'delete':
                                      await _confirmAndDelete(c);
                                      break;
                                    case 'activate':
                                      await _reactivate(c);
                                      break;
                                  }
                                },
                                itemBuilder: (_) => [
                                  const PopupMenuItem(
                                    value: 'detail',
                                    child: ListTile(
                                      dense: true,
                                      contentPadding: EdgeInsets.zero,
                                      leading: Icon(Icons.account_balance_wallet_outlined),
                                      title: Text('Detail & Utang'),
                                    ),
                                  ),
                                  const PopupMenuItem(
                                    value: 'edit',
                                    child: ListTile(
                                      dense: true,
                                      contentPadding: EdgeInsets.zero,
                                      leading: Icon(Icons.edit_outlined),
                                      title: Text('Edit Pelanggan'),
                                    ),
                                  ),
                                  if (c.isActive)
                                    const PopupMenuItem(
                                      value: 'delete',
                                      child: ListTile(
                                        dense: true,
                                        contentPadding: EdgeInsets.zero,
                                        leading: Icon(Icons.delete_outline,
                                            color: AppTheme.danger),
                                        title: Text('Hapus Pelanggan',
                                            style: TextStyle(
                                                color: AppTheme.danger)),
                                      ),
                                    )
                                  else
                                    const PopupMenuItem(
                                      value: 'activate',
                                      child: ListTile(
                                        dense: true,
                                        contentPadding: EdgeInsets.zero,
                                        leading: Icon(Icons.restore_outlined,
                                            color: AppTheme.success),
                                        title: Text('Aktifkan Kembali',
                                            style: TextStyle(
                                                color: AppTheme.success)),
                                      ),
                                    ),
                                ],
                              ),
                            ],
                          ),
                          onTap: () => context.push('/debts/customers/${c.id}'),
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

class CustomerFormScreen extends ConsumerStatefulWidget {
  const CustomerFormScreen({super.key, this.existing});
  final CustomerModel? existing;

  @override
  ConsumerState<CustomerFormScreen> createState() => _CustomerFormScreenState();
}

class _CustomerFormScreenState extends ConsumerState<CustomerFormScreen> {
  final _formKey = GlobalKey<FormState>();
  final _nameCtrl = TextEditingController();
  final _phoneCtrl = TextEditingController();
  final _waCtrl = TextEditingController();
  final _optInSourceCtrl = TextEditingController();
  bool _optIn = false;
  bool _isActive = true;
  bool _saving = false;

  bool get _isEdit => widget.existing != null;

  @override
  void initState() {
    super.initState();
    final c = widget.existing;
    if (c != null) {
      _nameCtrl.text = c.name;
      _phoneCtrl.text = c.phone ?? '';
      _waCtrl.text = c.whatsappPhone ?? '';
      _optIn = c.whatsappOptIn;
      _optInSourceCtrl.text = c.whatsappOptInSource ?? '';
      _isActive = c.isActive;
    }
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _phoneCtrl.dispose();
    _waCtrl.dispose();
    _optInSourceCtrl.dispose();
    super.dispose();
  }

  void _refreshLists() {
    ref.invalidate(customersFilteredListProvider);
    ref.invalidate(customersListProvider);
  }

  Future<void> _save() async {
    if (!_formKey.currentState!.validate()) return;
    setState(() => _saving = true);
    try {
      final repo = ref.read(customersRepositoryProvider);
      if (_isEdit) {
        await repo.updateCustomer(
          widget.existing!.id,
          name: _nameCtrl.text.trim(),
          phone: _phoneCtrl.text.trim(),
          whatsappPhone: _waCtrl.text.trim(),
          whatsappOptIn: _optIn,
          optInSource: _optInSourceCtrl.text.trim(),
          isActive: _isActive,
        );
      } else {
        await repo.createCustomer(
          name: _nameCtrl.text.trim(),
          phone: _phoneCtrl.text.trim().isEmpty ? null : _phoneCtrl.text.trim(),
          whatsappPhone:
              _waCtrl.text.trim().isEmpty ? null : _waCtrl.text.trim(),
          whatsappOptIn: _optIn,
          optInSource: _optInSourceCtrl.text.trim().isEmpty
              ? null
              : _optInSourceCtrl.text.trim(),
        );
      }
      _refreshLists();
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Data pelanggan berhasil disimpan')),
        );
        context.pop(true);
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _delete() async {
    final c = widget.existing!;
    final ok = await showAppConfirmDialog(
      context,
      title: 'Hapus Pelanggan',
      message: c.remainingDebt > 0
          ? 'Pelanggan ${c.name} masih memiliki sisa utang ${Formatters.rupiah(c.remainingDebt)}. Lunasi utang terlebih dahulu.'
          : 'Hapus pelanggan ${c.name}? Jika memiliki riwayat transaksi, pelanggan akan dinonaktifkan (diarsipkan).',
      confirmLabel: 'Hapus',
      isDestructive: true,
    );
    if (!ok || !mounted) return;
    setState(() => _saving = true);
    try {
      final msg =
          await ref.read(customersRepositoryProvider).deleteCustomer(c.id);
      _refreshLists();
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(msg)));
        context.pop(true);
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text(_isEdit ? 'Edit Pelanggan' : 'Tambah Pelanggan'),
      ),
      body: Form(
        key: _formKey,
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            TextFormField(
              controller: _nameCtrl,
              decoration: const InputDecoration(labelText: 'Nama Pelanggan'),
              validator: (v) => (v == null || v.trim().isEmpty)
                  ? 'Nama pelanggan wajib diisi'
                  : null,
            ),
            const SizedBox(height: 14),
            TextFormField(
              controller: _phoneCtrl,
              keyboardType: TextInputType.phone,
              decoration: const InputDecoration(
                labelText: 'Nomor Telepon (opsional)',
                helperText: 'Contoh: 081234567890 → otomatis +6281234567890',
              ),
            ),
            const SizedBox(height: 14),
            TextFormField(
              controller: _waCtrl,
              keyboardType: TextInputType.phone,
              decoration: const InputDecoration(
                labelText: 'Nomor WhatsApp (opsional)',
                helperText: 'Wajib sebelum pengiriman pesan WhatsApp',
              ),
            ),
            const SizedBox(height: 14),
            CheckboxListTile(
              value: _optIn,
              onChanged: (v) => setState(() => _optIn = v ?? false),
              title: const Text('Pelanggan menyetujui pesan WhatsApp (Opt-in)'),
              subtitle: const Text(
                'Diperlukan sebelum mengirim notifikasi atau reminder otomatis.',
              ),
              controlAffinity: ListTileControlAffinity.leading,
              contentPadding: EdgeInsets.zero,
            ),
            if (_optIn) ...[
              const SizedBox(height: 8),
              TextFormField(
                controller: _optInSourceCtrl,
                decoration: const InputDecoration(
                  labelText: 'Sumber Persetujuan',
                  hintText: 'Contoh: Persetujuan lisan di warung',
                ),
              ),
            ],
            if (_isEdit) ...[
              const SizedBox(height: 10),
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('Pelanggan Aktif'),
                subtitle: const Text(
                    'Pelanggan nonaktif tidak muncul di pilihan kasir (POS)'),
                value: _isActive,
                onChanged: (v) => setState(() => _isActive = v),
              ),
            ],
            const SizedBox(height: 22),
            FilledButton(
              onPressed: _saving ? null : _save,
              child: Text(_saving ? 'Menyimpan...' : 'Simpan Pelanggan'),
            ),
            if (_isEdit) ...[
              const SizedBox(height: 12),
              OutlinedButton.icon(
                style: OutlinedButton.styleFrom(
                  foregroundColor: AppTheme.danger,
                  side: const BorderSide(color: AppTheme.danger),
                ),
                onPressed: _saving ? null : _delete,
                icon: const Icon(Icons.delete_outline),
                label: const Text('Hapus Pelanggan'),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
