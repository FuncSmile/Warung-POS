import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/theme.dart';
import '../../core/widgets/common_widgets.dart';
import '../app_update/app_update.dart';
import '../auth/auth_provider.dart';

class ProfileScreen extends ConsumerStatefulWidget {
  const ProfileScreen({super.key});

  @override
  ConsumerState<ProfileScreen> createState() => _ProfileScreenState();
}

class _ProfileScreenState extends ConsumerState<ProfileScreen> {
  final _nameCtrl = TextEditingController();
  final _shopCtrl = TextEditingController();
  final _phoneCtrl = TextEditingController();
  final _addrCtrl = TextEditingController();
  final _curPassCtrl = TextEditingController();
  final _newPassCtrl = TextEditingController();

  @override
  void initState() {
    super.initState();
    final user = ref.read(authProvider).user;
    if (user != null) {
      _nameCtrl.text = user.name;
      _shopCtrl.text = user.shop.name;
      _phoneCtrl.text = user.shop.phone ?? '';
      _addrCtrl.text = user.shop.address ?? '';
    }
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _shopCtrl.dispose();
    _phoneCtrl.dispose();
    _addrCtrl.dispose();
    _curPassCtrl.dispose();
    _newPassCtrl.dispose();
    super.dispose();
  }

  Future<void> _saveProfile() async {
    final ok = await ref.read(authProvider.notifier).updateProfile(
          name: _nameCtrl.text.trim(),
          shopName: _shopCtrl.text.trim(),
          shopPhone: _phoneCtrl.text.trim(),
          shopAddress: _addrCtrl.text.trim(),
        );
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(ok
            ? 'Profil berhasil diperbarui'
            : (ref.read(authProvider).errorMessage ?? 'Gagal menyimpan')),
      ),
    );
  }

  Future<void> _changePassword() async {
    try {
      await ref.read(authRepositoryProvider).changePassword(
            currentPassword: _curPassCtrl.text,
            newPassword: _newPassCtrl.text,
          );
      _curPassCtrl.clear();
      _newPassCtrl.clear();
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Password berhasil diubah')),
      );
    } catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(e.toString())),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final auth = ref.watch(authProvider);
    final user = auth.user;

    return Scaffold(
      appBar: AppBar(title: const Text('Profil & Akun')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text(user?.email ?? '-',
                      style: TextStyle(color: Colors.grey.shade700)),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _nameCtrl,
                    decoration: const InputDecoration(labelText: 'Nama Pemilik'),
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _shopCtrl,
                    decoration: const InputDecoration(labelText: 'Nama Usaha'),
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _phoneCtrl,
                    keyboardType: TextInputType.phone,
                    decoration: const InputDecoration(
                        labelText: 'No. Telepon Usaha (opsional)'),
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _addrCtrl,
                    maxLines: 2,
                    decoration: const InputDecoration(
                        labelText: 'Alamat Usaha (opsional)'),
                  ),
                  const SizedBox(height: 16),
                  FilledButton(
                    onPressed: auth.isLoading ? null : _saveProfile,
                    child: const Text('Simpan Profil'),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 16),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  const Text('Ubah Password',
                      style:
                          TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _curPassCtrl,
                    obscureText: true,
                    decoration:
                        const InputDecoration(labelText: 'Password Saat Ini'),
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _newPassCtrl,
                    obscureText: true,
                    decoration: const InputDecoration(
                        labelText: 'Password Baru (huruf & angka, min 8)'),
                  ),
                  const SizedBox(height: 16),
                  OutlinedButton(
                    onPressed: _changePassword,
                    child: const Text('Perbarui Password'),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 16),
          FilledButton.icon(
            style: FilledButton.styleFrom(backgroundColor: AppTheme.danger),
            onPressed: () async {
              final confirmed = await showAppConfirmDialog(
                context,
                title: 'Keluar dari Akun',
                message: 'Apakah Anda yakin ingin keluar dari WarungPOS?',
                confirmLabel: 'Keluar',
                isDestructive: true,
              );
              if (confirmed) {
                await ref.read(authProvider.notifier).logout();
                if (context.mounted) context.go('/login');
              }
            },
            icon: const Icon(Icons.logout),
            label: const Text('Keluar'),
          ),
        ],
      ),
    );
  }
}

class AppSettingsScreen extends ConsumerWidget {
  const AppSettingsScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final user = ref.watch(authProvider).user;

    return Scaffold(
      appBar: AppBar(title: const Text('Pengaturan')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Card(
            child: Column(
              children: [
                ListTile(
                  leading: Image.asset(
                    'assets/images/app_logo.png',
                    width: 36,
                    height: 36,
                    fit: BoxFit.contain,
                  ),
                  title: Text(user?.shop.name ?? 'WarungPOS'),
                  subtitle: Text('${user?.name ?? ''} • ${user?.shop.timezone ?? 'Asia/Jakarta'}'),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => context.push('/profile'),
                ),
                const Divider(height: 1),
                ListTile(
                  leading: const Icon(Icons.people_outline, color: AppTheme.primary),
                  title: const Text('Pelanggan'),
                  subtitle: const Text('Kelola kontak & persetujuan WhatsApp'),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => context.push('/customers'),
                ),
                const Divider(height: 1),
                ListTile(
                  leading: const Icon(Icons.bar_chart, color: AppTheme.primary),
                  title: const Text('Laporan Usaha'),
                  subtitle: const Text('Harian, bulanan, tahunan & produk terlaris'),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => context.push('/reports'),
                ),
                const Divider(height: 1),
                ListTile(
                  leading: const Icon(Icons.notifications_active_outlined,
                      color: AppTheme.primary),
                  title: const Text('Reminder Utang'),
                  subtitle: const Text('Daftar reminder & mode pengiriman otomatis'),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => context.push('/reminders'),
                ),
                const Divider(height: 1),
                ListTile(
                  leading: const Icon(Icons.chat_outlined, color: AppTheme.success),
                  title: const Text('Integrasi WhatsApp'),
                  subtitle: const Text('Konfigurasi Cloud API & riwayat pesan'),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () => context.push('/whatsapp-settings'),
                ),
              ],
            ),
          ),
          const SizedBox(height: 16),
          Card(
            child: ListTile(
              leading: const Icon(Icons.system_update_outlined,
                  color: AppTheme.primary),
              title: Text(
                ref.watch(installedPackageInfoProvider).maybeWhen(
                      data: (info) =>
                          'WarungPOS v${info.version} (Build ${info.buildNumber})',
                      orElse: () => 'WarungPOS',
                    ),
              ),
              subtitle: const Text(
                  'Ketuk untuk cek pembaruan aplikasi • Asia/Jakarta'),
              trailing: const Icon(Icons.refresh),
              onTap: () async {
                try {
                  final res = await ref
                      .read(appUpdateRepositoryProvider)
                      .checkForUpdate(silent: false);
                  if (!context.mounted || res == null) return;
                  if (res.status == UpdateStatus.upToDate) {
                    ScaffoldMessenger.of(context).showSnackBar(
                      const SnackBar(
                        content: Text('Aplikasi sudah versi terbaru'),
                      ),
                    );
                  } else {
                    await showAppUpdateDialog(context, res);
                  }
                } catch (e) {
                  if (!context.mounted) return;
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text(e.toString())),
                  );
                }
              },
            ),
          ),
        ],
      ),
    );
  }
}
