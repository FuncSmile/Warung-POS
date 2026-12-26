import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/theme.dart';
import '../../core/network/dio_client.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';

class WhatsAppSettingsModel {
  const WhatsAppSettingsModel({
    required this.provider,
    required this.isEnabled,
    this.phoneNumberId,
    this.businessAccountId,
    required this.hasAccessToken,
    required this.connectionStatus,
    required this.notifyOnTransaction,
    required this.notifyOnPayment,
  });

  final String provider;
  final bool isEnabled;
  final String? phoneNumberId;
  final String? businessAccountId;
  final bool hasAccessToken;
  final String connectionStatus;
  final bool notifyOnTransaction;
  final bool notifyOnPayment;

  factory WhatsAppSettingsModel.fromJson(Map<String, dynamic> json) =>
      WhatsAppSettingsModel(
        provider: (json['provider'] as String?) ?? 'FONNTE',
        isEnabled: (json['is_enabled'] as bool?) ?? false,
        phoneNumberId: json['phone_number_id'] as String?,
        businessAccountId: json['business_account_id'] as String?,
        hasAccessToken: (json['has_access_token'] as bool?) ?? false,
        connectionStatus:
            (json['connection_status'] as String?) ?? 'NOT_CONNECTED',
        notifyOnTransaction: (json['notify_on_transaction'] as bool?) ?? false,
        notifyOnPayment: (json['notify_on_payment'] as bool?) ?? false,
      );
}

class WhatsAppMessageLogModel {
  const WhatsAppMessageLogModel({
    required this.id,
    this.customerName,
    required this.recipientPhone,
    required this.messageType,
    required this.deliveryMethod,
    required this.status,
    this.errorMessage,
    required this.createdAt,
  });

  final String id;
  final String? customerName;
  final String recipientPhone;
  final String messageType;
  final String deliveryMethod;
  final String status;
  final String? errorMessage;
  final DateTime createdAt;

  factory WhatsAppMessageLogModel.fromJson(Map<String, dynamic> json) =>
      WhatsAppMessageLogModel(
        id: json['id'] as String,
        customerName: json['customer_name'] as String?,
        recipientPhone: json['recipient_phone'] as String,
        messageType: json['message_type'] as String,
        deliveryMethod: json['delivery_method'] as String,
        status: json['status'] as String,
        errorMessage: json['error_message'] as String?,
        createdAt: DateTime.parse(json['created_at'] as String),
      );
}

class WhatsAppRepository {
  WhatsAppRepository(this._client);
  final DioClient _client;

  Future<WhatsAppSettingsModel> getSettings() async {
    try {
      final res =
          await _client.raw.get<Map<String, dynamic>>('/whatsapp/settings');
      return WhatsAppSettingsModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<WhatsAppSettingsModel> updateSettings({
    required String provider,
    required bool isEnabled,
    String? phoneNumberId,
    String? businessAccountId,
    String? accessToken,
    required bool notifyOnTransaction,
    required bool notifyOnPayment,
  }) async {
    try {
      final res = await _client.raw.put<Map<String, dynamic>>(
        '/whatsapp/settings',
        data: {
          'provider': provider,
          'is_enabled': isEnabled,
          'phone_number_id': phoneNumberId,
          'business_account_id': businessAccountId,
          if (accessToken != null && accessToken.isNotEmpty)
            'access_token': accessToken,
          'notify_on_transaction': notifyOnTransaction,
          'notify_on_payment': notifyOnPayment,
        },
      );
      return WhatsAppSettingsModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<void> testMessage(String phone) async {
    try {
      await _client.raw.post<Map<String, dynamic>>(
        '/whatsapp/test',
        data: {'recipient_phone': phone},
      );
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<List<WhatsAppMessageLogModel>> listMessages() async {
    try {
      final res =
          await _client.raw.get<Map<String, dynamic>>('/whatsapp/messages');
      final list = res.data!['data'] as List<dynamic>;
      return list
          .map((e) =>
              WhatsAppMessageLogModel.fromJson(e as Map<String, dynamic>))
          .toList();
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }
}

final whatsAppRepositoryProvider = Provider<WhatsAppRepository>((ref) {
  return WhatsAppRepository(ref.watch(dioClientProvider));
});

class WhatsAppSettingsScreen extends ConsumerStatefulWidget {
  const WhatsAppSettingsScreen({super.key});

  @override
  ConsumerState<WhatsAppSettingsScreen> createState() =>
      _WhatsAppSettingsScreenState();
}

class _WhatsAppSettingsScreenState
    extends ConsumerState<WhatsAppSettingsScreen> {
  final _phoneIdCtrl = TextEditingController();
  final _wabaCtrl = TextEditingController();
  final _tokenCtrl = TextEditingController();
  final _testPhoneCtrl = TextEditingController();
  String _provider = 'FONNTE';
  bool _enabled = false;
  bool _notifyTx = false;
  bool _notifyPay = false;
  bool _hasToken = false;
  String _connStatus = 'NOT_CONNECTED';
  bool _loading = true;
  bool _saving = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() => _loading = true);
    try {
      final s = await ref.read(whatsAppRepositoryProvider).getSettings();
      _provider = s.provider;
      _enabled = s.isEnabled;
      _phoneIdCtrl.text = s.phoneNumberId ?? '';
      _wabaCtrl.text = s.businessAccountId ?? '';
      _hasToken = s.hasAccessToken;
      _connStatus = s.connectionStatus;
      _notifyTx = s.notifyOnTransaction;
      _notifyPay = s.notifyOnPayment;
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _save() async {
    setState(() => _saving = true);
    try {
      final s = await ref.read(whatsAppRepositoryProvider).updateSettings(
            provider: _provider,
            isEnabled: _enabled,
            phoneNumberId: _phoneIdCtrl.text.trim(),
            businessAccountId: _wabaCtrl.text.trim(),
            accessToken: _tokenCtrl.text.trim(),
            notifyOnTransaction: _notifyTx,
            notifyOnPayment: _notifyPay,
          );
      _tokenCtrl.clear();
      setState(() {
        _hasToken = s.hasAccessToken;
        _connStatus = s.connectionStatus;
      });
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
              content: Text('Konfigurasi WhatsApp disimpan aman di backend')),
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

  Future<void> _testSend() async {
    if (_testPhoneCtrl.text.trim().isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Masukkan nomor WhatsApp tujuan tes')),
      );
      return;
    }
    try {
      await ref
          .read(whatsAppRepositoryProvider)
          .testMessage(_testPhoneCtrl.text.trim());
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Pesan uji berhasil dikirim ke API')),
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
  void dispose() {
    _phoneIdCtrl.dispose();
    _wabaCtrl.dispose();
    _tokenCtrl.dispose();
    _testPhoneCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Integrasi WhatsApp'),
        actions: [
          IconButton(
            tooltip: 'Riwayat Pesan',
            icon: const Icon(Icons.history),
            onPressed: () => context.push('/whatsapp-messages'),
          ),
        ],
      ),
      body: _loading
          ? const AppLoadingView()
          : ListView(
              padding: const EdgeInsets.all(16),
              children: [
                Card(
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            const Text('Status Gateway WA',
                                style: TextStyle(fontWeight: FontWeight.w700)),
                            StatusBadge(
                              label: _connStatus,
                              color: _connStatus == 'CONNECTED'
                                  ? AppTheme.success
                                  : Colors.grey,
                            ),
                          ],
                        ),
                        const SizedBox(height: 8),
                        const Text(
                          'Token disimpan terenkripsi di server backend dan tidak pernah disimpan di perangkat ini.',
                          style: TextStyle(fontSize: 12.5, color: Colors.black54),
                        ),
                        const SizedBox(height: 12),
                        DropdownButtonFormField<String>(
                          initialValue: _provider,
                          decoration:
                              const InputDecoration(labelText: 'Provider WhatsApp'),
                          items: const [
                            DropdownMenuItem(
                              value: 'FONNTE',
                              child: Text('Fonnte (Direkomendasikan)'),
                            ),
                            DropdownMenuItem(
                              value: 'META_CLOUD_API',
                              child: Text('Meta Cloud API'),
                            ),
                          ],
                          onChanged: (v) {
                            if (v != null) setState(() => _provider = v);
                          },
                        ),
                        SwitchListTile(
                          contentPadding: EdgeInsets.zero,
                          title: const Text('Aktifkan Pengiriman Otomatis WA'),
                          value: _enabled,
                          onChanged: (v) => setState(() => _enabled = v),
                        ),
                        if (_provider == 'FONNTE') ...[
                          const Padding(
                            padding: EdgeInsets.only(bottom: 10),
                            child: Text(
                              'Ambil Device Token dari dashboard Fonnte. Untuk update status DELIVERED/READ, arahkan Webhook Status Fonnte ke /api/v1/webhooks/fonnte?token=<FONNTE_WEBHOOK_TOKEN>.',
                              style: TextStyle(fontSize: 12, color: Colors.black54),
                            ),
                          ),
                          TextField(
                            controller: _phoneIdCtrl,
                            keyboardType: TextInputType.phone,
                            decoration: const InputDecoration(
                              labelText: 'Nomor Perangkat Fonnte (opsional)',
                              hintText: '081234567890',
                            ),
                          ),
                          const SizedBox(height: 12),
                          TextField(
                            controller: _tokenCtrl,
                            obscureText: true,
                            decoration: InputDecoration(
                              labelText: _hasToken
                                  ? 'Device Token Fonnte Baru (kosongkan jika tidak diubah)'
                                  : 'Device Token Fonnte',
                              helperText: _hasToken
                                  ? 'Token tersimpan dengan aman di backend'
                                  : null,
                            ),
                          ),
                        ] else ...[
                          TextField(
                            controller: _phoneIdCtrl,
                            decoration: const InputDecoration(
                                labelText: 'Phone Number ID'),
                          ),
                          const SizedBox(height: 12),
                          TextField(
                            controller: _wabaCtrl,
                            decoration: const InputDecoration(
                                labelText: 'Business Account ID (opsional)'),
                          ),
                          const SizedBox(height: 12),
                          TextField(
                            controller: _tokenCtrl,
                            obscureText: true,
                            decoration: InputDecoration(
                              labelText: _hasToken
                                  ? 'Access Token Baru (kosongkan jika tidak diubah)'
                                  : 'Access Token Cloud API',
                              helperText: _hasToken
                                  ? 'Token tersimpan dengan aman di backend'
                                  : null,
                            ),
                          ),
                        ],
                        const SizedBox(height: 8),
                        SwitchListTile(
                          contentPadding: EdgeInsets.zero,
                          title: const Text('Notifikasi Transaksi Otomatis'),
                          value: _notifyTx,
                          onChanged: (v) => setState(() => _notifyTx = v),
                        ),
                        SwitchListTile(
                          contentPadding: EdgeInsets.zero,
                          title: const Text('Konfirmasi Pembayaran Otomatis'),
                          value: _notifyPay,
                          onChanged: (v) => setState(() => _notifyPay = v),
                        ),
                        const SizedBox(height: 12),
                        FilledButton(
                          onPressed: _saving ? null : _save,
                          child: const Text('Simpan Konfigurasi'),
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
                        const Text('Tes Pengiriman Pesan',
                            style: TextStyle(fontWeight: FontWeight.w700)),
                        const SizedBox(height: 10),
                        TextField(
                          controller: _testPhoneCtrl,
                          keyboardType: TextInputType.phone,
                          decoration: const InputDecoration(
                            labelText: 'Nomor WhatsApp Tujuan',
                            hintText: '081234567890',
                          ),
                        ),
                        const SizedBox(height: 12),
                        OutlinedButton(
                          onPressed: _testSend,
                          child: const Text('Kirim Pesan Uji'),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
            ),
    );
  }
}

class WhatsAppMessagesScreen extends ConsumerWidget {
  const WhatsAppMessagesScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Scaffold(
      appBar: AppBar(title: const Text('Riwayat Pesan WhatsApp')),
      body: FutureBuilder<List<WhatsAppMessageLogModel>>(
        future: ref.read(whatsAppRepositoryProvider).listMessages(),
        builder: (ctx, snap) {
          if (snap.connectionState == ConnectionState.waiting) {
            return const AppLoadingView();
          }
          if (snap.hasError) {
            return AppErrorView(message: snap.error.toString());
          }
          final logs = snap.data ?? [];
          if (logs.isEmpty) {
            return const AppEmptyView(
              icon: Icons.chat_bubble_outline,
              title: 'Belum ada riwayat pesan',
            );
          }
          return ListView.separated(
            padding: const EdgeInsets.all(16),
            itemCount: logs.length,
            separatorBuilder: (_, __) => const SizedBox(height: 8),
            itemBuilder: (_, i) {
              final l = logs[i];
              return Card(
                child: ListTile(
                  title: Text(l.customerName ?? l.recipientPhone,
                      style: const TextStyle(fontWeight: FontWeight.w700)),
                  subtitle: Text(
                    '${l.messageType} • ${l.deliveryMethod}\n${Formatters.tanggalWaktu(l.createdAt)}'
                    '${l.errorMessage != null ? '\nError: ${l.errorMessage}' : ''}',
                  ),
                  trailing: StatusBadge.forReminder(l.status),
                ),
              );
            },
          );
        },
      ),
    );
  }
}
