import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:image_picker/image_picker.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import 'products_data.dart';

class ProductsScreen extends ConsumerStatefulWidget {
  const ProductsScreen({super.key});

  @override
  ConsumerState<ProductsScreen> createState() => _ProductsScreenState();
}

class _ProductsScreenState extends ConsumerState<ProductsScreen> {
  final _searchCtrl = TextEditingController();
  String? _selectedCategory;
  bool? _isActiveFilter = true;

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  Future<void> _showAddCategoryDialog() async {
    final ctrl = TextEditingController();
    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Tambah Kategori'),
        content: TextField(
          controller: ctrl,
          decoration: const InputDecoration(labelText: 'Nama Kategori'),
          autofocus: true,
        ),
        actions: [
          TextButton(
              onPressed: () => Navigator.pop(ctx, false),
              child: const Text('Batal')),
          FilledButton(
            style: FilledButton.styleFrom(minimumSize: const Size(88, 40)),
            onPressed: () => Navigator.pop(ctx, true),
            child: const Text('Simpan'),
          ),
        ],
      ),
    );
    if (ok == true && ctrl.text.trim().isNotEmpty) {
      try {
        await ref
            .read(productsRepositoryProvider)
            .createCategory(ctrl.text.trim());
        ref.invalidate(categoriesProvider);
      } catch (e) {
        if (mounted) {
          ScaffoldMessenger.of(context)
              .showSnackBar(SnackBar(content: Text(e.toString())));
        }
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final categoriesAsync = ref.watch(categoriesProvider);
    final filter = (
      search: _searchCtrl.text.trim().isEmpty ? null : _searchCtrl.text.trim(),
      categoryId: _selectedCategory,
      isActive: _isActiveFilter,
    );
    final productsAsync = ref.watch(productsListProvider(filter));

    return Scaffold(
      appBar: AppBar(
        title: const Text('Produk'),
        actions: [
          IconButton(
            tooltip: 'Tambah Kategori',
            onPressed: _showAddCategoryDialog,
            icon: const Icon(Icons.category_outlined),
          ),
        ],
      ),
      floatingActionButton: FloatingActionButton.extended(
        onPressed: () async {
          await context.push('/products/new');
          ref.invalidate(productsListProvider);
        },
        icon: const Icon(Icons.add),
        label: const Text('Tambah'),
      ),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 8),
            child: TextField(
              controller: _searchCtrl,
              decoration: const InputDecoration(
                hintText: 'Cari nama produk...',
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
                  return const AppEmptyView(
                    icon: Icons.inventory_2_outlined,
                    title: 'Belum ada produk',
                    subtitle: 'Tambahkan produk pertama warung Anda.',
                  );
                }
                return RefreshIndicator(
                  onRefresh: () async {
                    ref.invalidate(productsListProvider(filter));
                    ref.invalidate(categoriesProvider);
                  },
                  child: ListView.separated(
                    padding: const EdgeInsets.fromLTRB(16, 4, 16, 96),
                    itemCount: products.length,
                    separatorBuilder: (_, __) => const SizedBox(height: 10),
                    itemBuilder: (ctx, i) {
                      final p = products[i];
                      return Card(
                        child: ListTile(
                          leading: CircleAvatar(
                            backgroundColor:
                                AppTheme.secondary.withValues(alpha: 0.2),
                            child: const Icon(Icons.local_cafe,
                                color: AppTheme.primary),
                          ),
                          title: Text(
                            p.name,
                            style: const TextStyle(fontWeight: FontWeight.w700),
                          ),
                          subtitle: Text(
                            [
                              if (p.categoryName != null) p.categoryName!,
                              if (p.stock != null) 'Stok: ${p.stock}',
                              if (!p.isActive) 'Nonaktif',
                            ].join(' • '),
                          ),
                          trailing: Text(
                            Formatters.rupiah(p.sellingPrice),
                            style: const TextStyle(
                              fontWeight: FontWeight.w800,
                              color: AppTheme.primaryDark,
                            ),
                          ),
                          onTap: () async {
                            await context.push('/products/${p.id}/edit', extra: p);
                            ref.invalidate(productsListProvider);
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

class ProductFormScreen extends ConsumerStatefulWidget {
  const ProductFormScreen({super.key, this.existing});
  final ProductModel? existing;

  @override
  ConsumerState<ProductFormScreen> createState() => _ProductFormScreenState();
}

class _ProductFormScreenState extends ConsumerState<ProductFormScreen> {
  final _formKey = GlobalKey<FormState>();
  final _nameCtrl = TextEditingController();
  final _priceCtrl = TextEditingController();
  final _costCtrl = TextEditingController();
  final _stockCtrl = TextEditingController();
  String? _categoryId;
  String? _imageUrl;
  bool _isActive = true;
  bool _saving = false;

  bool get _isEdit => widget.existing != null;

  @override
  void initState() {
    super.initState();
    final p = widget.existing;
    if (p != null) {
      _nameCtrl.text = p.name;
      _priceCtrl.text = p.sellingPrice.toString();
      _costCtrl.text = p.costPrice?.toString() ?? '';
      _stockCtrl.text = p.stock?.toString() ?? '';
      _categoryId = p.categoryId;
      _imageUrl = p.imageUrl;
      _isActive = p.isActive;
    }
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _priceCtrl.dispose();
    _costCtrl.dispose();
    _stockCtrl.dispose();
    super.dispose();
  }

  Future<void> _pickAndUploadImage() async {
    final picker = ImagePicker();
    final file = await picker.pickImage(
      source: ImageSource.gallery,
      imageQuality: 80,
      maxWidth: 1024,
    );
    if (file == null) return;
    setState(() => _saving = true);
    try {
      final url =
          await ref.read(productsRepositoryProvider).uploadProductImage(file.path);
      setState(() => _imageUrl = url);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Gambar berhasil diunggah')),
        );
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

  Future<void> _save() async {
    if (!_formKey.currentState!.validate()) return;
    setState(() => _saving = true);
    try {
      final repo = ref.read(productsRepositoryProvider);
      final name = _nameCtrl.text.trim();
      final price = int.parse(_priceCtrl.text.trim());
      final cost = _costCtrl.text.trim().isEmpty
          ? null
          : int.parse(_costCtrl.text.trim());
      final stock = _stockCtrl.text.trim().isEmpty
          ? null
          : int.parse(_stockCtrl.text.trim());

      if (_isEdit) {
        await repo.updateProduct(
          widget.existing!.id,
          name: name,
          categoryId: _categoryId,
          updateCategory: true,
          sellingPrice: price,
          costPrice: cost,
          updateCostPrice: true,
          stock: stock,
          updateStock: true,
          imageUrl: _imageUrl,
          isActive: _isActive,
        );
      } else {
        await repo.createProduct(
          name: name,
          categoryId: _categoryId,
          sellingPrice: price,
          costPrice: cost,
          stock: stock,
          imageUrl: _imageUrl,
        );
      }
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(_isEdit
                ? 'Produk berhasil diperbarui'
                : 'Produk berhasil ditambahkan'),
          ),
        );
        context.pop();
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
    final categoriesAsync = ref.watch(categoriesProvider);

    return Scaffold(
      appBar: AppBar(title: Text(_isEdit ? 'Edit Produk' : 'Tambah Produk')),
      body: Form(
        key: _formKey,
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            TextFormField(
              key: const Key('product_name_field'),
              controller: _nameCtrl,
              decoration: const InputDecoration(labelText: 'Nama Produk'),
              validator: (v) => (v == null || v.trim().isEmpty)
                  ? 'Nama produk wajib diisi'
                  : null,
            ),
            const SizedBox(height: 14),
            categoriesAsync.maybeWhen(
              data: (cats) => DropdownButtonFormField<String?>(
                initialValue: _categoryId,
                decoration:
                    const InputDecoration(labelText: 'Kategori (opsional)'),
                items: [
                  const DropdownMenuItem(value: null, child: Text('Tanpa Kategori')),
                  ...cats.map(
                    (c) => DropdownMenuItem(value: c.id, child: Text(c.name)),
                  ),
                ],
                onChanged: (v) => setState(() => _categoryId = v),
              ),
              orElse: () => const SizedBox.shrink(),
            ),
            const SizedBox(height: 14),
            TextFormField(
              key: const Key('product_price_field'),
              controller: _priceCtrl,
              keyboardType: TextInputType.number,
              decoration: const InputDecoration(
                labelText: 'Harga Jual (Rupiah)',
                prefixText: 'Rp',
              ),
              validator: (v) {
                final parsed = int.tryParse((v ?? '').trim());
                if (parsed == null || parsed < 0) {
                  return 'Masukkan harga jual yang valid';
                }
                return null;
              },
            ),
            const SizedBox(height: 14),
            TextFormField(
              controller: _costCtrl,
              keyboardType: TextInputType.number,
              decoration: const InputDecoration(
                labelText: 'Harga Modal (opsional)',
                prefixText: 'Rp',
              ),
              validator: (v) {
                if (v == null || v.trim().isEmpty) return null;
                final parsed = int.tryParse(v.trim());
                if (parsed == null || parsed < 0) {
                  return 'Harga modal tidak valid';
                }
                return null;
              },
            ),
            const SizedBox(height: 14),
            TextFormField(
              controller: _stockCtrl,
              keyboardType: TextInputType.number,
              decoration: const InputDecoration(
                labelText: 'Stok (opsional)',
                helperText: 'Kosongkan jika produk tidak melacak stok',
              ),
              validator: (v) {
                if (v == null || v.trim().isEmpty) return null;
                final parsed = int.tryParse(v.trim());
                if (parsed == null || parsed < 0) {
                  return 'Stok tidak boleh negatif';
                }
                return null;
              },
            ),
            const SizedBox(height: 14),
            OutlinedButton.icon(
              onPressed: _saving ? null : _pickAndUploadImage,
              icon: const Icon(Icons.image_outlined),
              label: Text(_imageUrl == null
                  ? 'Unggah Gambar Produk (opsional)'
                  : 'Gambar Terpasang — Ganti'),
            ),
            if (_isEdit) ...[
              const SizedBox(height: 10),
              SwitchListTile(
                title: const Text('Produk Aktif'),
                subtitle: const Text('Produk nonaktif tidak tampil di POS'),
                value: _isActive,
                onChanged: (v) => setState(() => _isActive = v),
              ),
            ],
            const SizedBox(height: 22),
            FilledButton(
              key: const Key('product_submit_button'),
              onPressed: _saving ? null : _save,
              child: Text(_saving ? 'Menyimpan...' : 'Simpan Produk'),
            ),
            if (_isEdit && _isActive) ...[
              const SizedBox(height: 12),
              OutlinedButton.icon(
                style: OutlinedButton.styleFrom(
                    foregroundColor: AppTheme.danger,
                    side: const BorderSide(color: AppTheme.danger)),
                onPressed: _saving
                    ? null
                    : () async {
                        final ok = await showAppConfirmDialog(
                          context,
                          title: 'Arsipkan Produk',
                          message:
                              'Produk akan dinonaktifkan dan tidak bisa ditambahkan ke transaksi baru. Riwayat transaksi lama tetap aman.',
                          confirmLabel: 'Arsipkan',
                          isDestructive: true,
                        );
                        if (!ok) return;
                        try {
                          await ref
                              .read(productsRepositoryProvider)
                              .archiveProduct(widget.existing!.id);
                          if (context.mounted) context.pop();
                        } catch (e) {
                          if (context.mounted) {
                            ScaffoldMessenger.of(context).showSnackBar(
                                SnackBar(content: Text(e.toString())));
                          }
                        }
                      },
                icon: const Icon(Icons.archive_outlined),
                label: const Text('Arsipkan Produk'),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
