import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/theme.dart';
import '../../core/network/dio_client.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import '../whatsapp/whatsapp_launcher.dart';

class ReminderSettingsModel {
  const ReminderSettingsModel({
    required this.isEnabled,
    required this.deliveryMode,
    required this.fallbackEnabled,
    required this.fallbackDelayMinutes,
    this.reminderTemplate,
    required this.whatsappConfigured,
  });

  final bool isEnabled;
  final String deliveryMode;
  final bool fallbackEnabled;
  final int fallbackDelayMinutes;
  final String? reminderTemplate;
  final bool whatsappConfigured;

  factory ReminderSettingsModel.fromJson(Map<String, dynamic> json) =>
      ReminderSettingsModel(
        isEnabled: (json['is_enabled'] as bool?) ?? false,
        deliveryMode: (json['delivery_mode'] as String?) ?? 'MANUAL_ONLY',
        fallbackEnabled: (json['fallback_enabled'] as bool?) ?? false,
        fallbackDelayMinutes:
            (json['fallback_delay_minutes'] as num?)?.toInt() ?? 60,
        reminderTemplate: json['reminder_template'] as String?,
        whatsappConfigured: (json['whatsapp_configured'] as bool?) ?? false,
      );
}

class ReminderJobModel {
  const ReminderJobModel({
    required this.id,
    required this.customerId,
    required this.customerName,
    this.customerWhatsappPhone,
    required this.customerOptIn,
    required this.deliveryMode,
    required this.status,
    this.scheduledAt,
    this.manualOpenedAt,
    required this.remainingDebt,
    this.errorMessage,
    this.clickToChatUrl,
  });

  final String id;
  final String customerId;
  final String customerName;
  final String? customerWhatsappPhone;
  final bool customerOptIn;
  final String deliveryMode;
  final String status;
  final DateTime? scheduledAt;
  final DateTime? manualOpenedAt;
  final int remainingDebt;
  final String? errorMessage;
  final String? clickToChatUrl;

  factory ReminderJobModel.fromJson(Map<String, dynamic> json) =>
      ReminderJobModel(
        id: json['id'] as String,
        customerId: json['customer_id'] as String,
        customerName: json['customer_name'] as String,
        customerWhatsappPhone: json['customer_whatsapp_phone'] as String?,
        customerOptIn: (json['customer_opt_in'] as bool?) ?? false,
        deliveryMode: (json['delivery_mode'] as String?) ?? 'MANUAL_ONLY',
        status: (json['status'] as String?) ?? 'PENDING',
        scheduledAt: json['scheduled_at'] != null
            ? DateTime.parse(json['scheduled_at'] as String)
            : null,
        manualOpenedAt: json['manual_opened_at'] != null
            ? DateTime.parse(json['manual_opened_at'] as String)
            : null,
        remainingDebt: (json['remaining_debt'] as num?)?.toInt() ?? 0,
        errorMessage: json['error_message'] as String?,
        clickToChatUrl: json['click_to_chat_url'] as String?,
      );
}

class RemindersRepository {
  RemindersRepository(this._client);
  final DioClient _client;

  Future<List<ReminderJobModel>> listReminders({bool history = false}) async {
    try {
      final path = history ? '/reminders/history' : '/reminders';
      final res = await _client.raw.get<Map<String, dynamic>>(path);
      final list = res.data!['data'] as List<dynamic>;
      return list
          .map((e) => ReminderJobModel.fromJson(e as Map<String, dynamic>))
          .toList();
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<ReminderSettingsModel> getSettings() async {
    try {
      final res =
          await _client.raw.get<Map<String, dynamic>>('/reminders/settings');
      return ReminderSettingsModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<ReminderSettingsModel> updateSettings({
    required bool isEnabled,
    required String deliveryMode,
    required bool fallbackEnabled,
    required int fallbackDelayMinutes,
    String? reminderTemplate,
  }) async {
    try {
      final res = await _client.raw.put<Map<String, dynamic>>(
        '/reminders/settings',
        data: {
          'is_enabled': isEnabled,
          'delivery_mode': deliveryMode,
          'fallback_enabled': fallbackEnabled,
          'fallback_delay_minutes': fallbackDelayMinutes,
          'reminder_template': reminderTemplate,
        },
      );
      return ReminderSettingsModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<Map<String, dynamic>> manualOpen(String id) async {
    try {
      final res = await _client.raw
          .post<Map<String, dynamic>>('/reminders/$id/manual/open');
      return res.data!['data'] as Map<String, dynamic>;
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<void> manualConfirm(String id) async {
    try {
      await _client.raw
          .post<Map<String, dynamic>>('/reminders/$id/manual/confirm');
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<void> cancel(String id) async {
    try {
      await _client.raw.post<Map<String, dynamic>>('/reminders/$id/cancel');
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }
}

final remindersRepositoryProvider = Provider<RemindersRepository>((ref) {
  return RemindersRepository(ref.watch(dioClientProvider));
});

/// UI countdown label anchored strictly to backend `scheduledAt` timestamp.
class ReminderCountdownText extends StatefulWidget {
  const ReminderCountdownText({super.key, required this.scheduledAt});
  final DateTime scheduledAt;

  @override
  State<ReminderCountdownText> createState() => _ReminderCountdownTextState();
}

class _ReminderCountdownTextState extends State<ReminderCountdownText> {
  Timer? _ticker;

  @override
  void initState() {
    super.initState();
    _ticker = Timer.periodic(const Duration(seconds: 1), (_) {
      if (mounted) setState(() {});
    });
  }

  @override
  void dispose() {
    _ticker?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final remaining = widget.scheduledAt.difference(DateTime.now().toUtc());
    return Text(
      'Jadwal otomatis: ${Formatters.countdown(remaining)}',
      style: TextStyle(
        fontSize: 12.5,
        color: remaining.isNegative ? AppTheme.danger : AppTheme.warning,
        fontWeight: FontWeight.w600,
      ),
    );
  }
}

Future<bool> showManualConfirmationDialog(
  BuildContext context, {
  required String customerName,
}) {
  return showAppConfirmDialog(
    context,
    title: 'Konfirmasi Pengiriman WhatsApp',
    message:
        'Apakah pesan pengingat kepada $customerName sudah benar-benar Anda kirim melalui WhatsApp?\n\n'
        'Menekan konfirmasi akan membatalkan pengiriman otomatis (fallback).',
    confirmLabel: 'Sudah Dikirim',
    cancelLabel: 'Belum Dikirim',
  );
}

class RemindersScreen extends ConsumerStatefulWidget {
  const RemindersScreen({super.key});

  @override
  ConsumerState<RemindersScreen> createState() => _RemindersScreenState();
}

class _RemindersScreenState extends ConsumerState<RemindersScreen>
    with WidgetsBindingObserver {
  bool _showHistory = false;
  List<ReminderJobModel> _items = [];
  bool _loading = true;
  String? _error;
  ReminderJobModel? _pendingConfirmReminder;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _load();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed && _pendingConfirmReminder != null) {
      final rem = _pendingConfirmReminder!;
      _pendingConfirmReminder = null;
      _promptManualConfirm(rem);
    }
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final data = await ref
          .read(remindersRepositoryProvider)
          .listReminders(history: _showHistory);
      if (mounted) setState(() => _items = data);
    } catch (e) {
      if (mounted) setState(() => _error = e.toString());
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _openWhatsAppManual(ReminderJobModel rem) async {
    try {
      final data =
          await ref.read(remindersRepositoryProvider).manualOpen(rem.id);
      final url = data['click_to_chat_url'] as String;
      _pendingConfirmReminder = rem;
      await WhatsAppLauncher.launchUrlString(url);
      await _load();
      if (mounted && _pendingConfirmReminder != null) {
        final pending = _pendingConfirmReminder!;
        _pendingConfirmReminder = null;
        await _promptManualConfirm(pending);
      }
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    }
  }

  Future<void> _promptManualConfirm(ReminderJobModel rem) async {
    final confirmed = await showManualConfirmationDialog(
      context,
      customerName: rem.customerName,
    );
    if (!confirmed) return;
    try {
      await ref.read(remindersRepositoryProvider).manualConfirm(rem.id);
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
              content:
                  Text('Pengiriman manual dikonfirmasi & fallback dibatalkan')),
        );
      }
      await _load();
    } catch (e) {
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(e.toString())));
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('Reminder Utang'),
        actions: [
          IconButton(
            tooltip: 'Pengaturan Reminder',
            icon: const Icon(Icons.tune),
            onPressed: () async {
              await context.push('/reminders/settings');
              _load();
            },
          ),
        ],
      ),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 8),
            child: SegmentedButton<bool>(
              segments: const [
                ButtonSegment(value: false, label: Text('Aktif')),
                ButtonSegment(value: true, label: Text('Riwayat')),
              ],
              selected: {_showHistory},
              onSelectionChanged: (s) {
                setState(() => _showHistory = s.first);
                _load();
              },
            ),
          ),
          Expanded(
            child: _loading
                ? const AppLoadingView()
                : _error != null
                    ? AppErrorView(message: _error!, onRetry: _load)
                    : _items.isEmpty
                        ? const AppEmptyView(
                            icon: Icons.notifications_off_outlined,
                            title: 'Belum ada reminder',
                          )
                        : RefreshIndicator(
                            onRefresh: _load,
                            child: ListView.separated(
                              padding: const EdgeInsets.all(16),
                              itemCount: _items.length,
                              separatorBuilder: (_, __) =>
                                  const SizedBox(height: 10),
                              itemBuilder: (ctx, i) {
                                final r = _items[i];
                                final isActionable = r.status == 'PENDING' ||
                                    r.status == 'MANUAL_OPENED';
                                return Card(
                                  child: Padding(
                                    padding: const EdgeInsets.all(14),
                                    child: Column(
                                      crossAxisAlignment:
                                          CrossAxisAlignment.start,
                                      children: [
                                        Row(
                                          mainAxisAlignment:
                                              MainAxisAlignment.spaceBetween,
                                          children: [
                                            Expanded(
                                              child: Text(r.customerName,
                                                  style: const TextStyle(
                                                      fontSize: 16,
                                                      fontWeight:
                                                          FontWeight.w700)),
                                            ),
                                            StatusBadge.forReminder(r.status),
                                          ],
                                        ),
                                        const SizedBox(height: 4),
                                        Text(
                                            'Sisa utang: ${Formatters.rupiah(r.remainingDebt)} • Mode: ${r.deliveryMode}'),
                                        if (isActionable &&
                                            r.scheduledAt != null &&
                                            r.deliveryMode != 'MANUAL_ONLY')
                                          Padding(
                                            padding:
                                                const EdgeInsets.only(top: 4),
                                            child: ReminderCountdownText(
                                                scheduledAt: r.scheduledAt!),
                                          ),
                                        if (r.errorMessage != null)
                                          Padding(
                                            padding:
                                                const EdgeInsets.only(top: 4),
                                            child: Text(
                                              r.errorMessage!,
                                              style: const TextStyle(
                                                  fontSize: 12,
                                                  color: Colors.black54),
                                            ),
                                          ),
                                        if (isActionable) ...[
                                          const SizedBox(height: 10),
                                          Row(
                                            children: [
                                              Expanded(
                                                child: FilledButton.icon(
                                                  onPressed: () =>
                                                      _openWhatsAppManual(r),
                                                  icon: const Icon(
                                                      Icons.chat_outlined,
                                                      size: 18),
                                                  label: const Text(
                                                      'Kirim WhatsApp'),
                                                ),
                                              ),
                                              const SizedBox(width: 8),
                                              if (r.manualOpenedAt != null)
                                                OutlinedButton(
                                                  style:
                                                      OutlinedButton.styleFrom(
                                                    minimumSize:
                                                        const Size(88, 48),
                                                  ),
                                                  onPressed: () =>
                                                      _promptManualConfirm(r),
                                                  child:
                                                      const Text('Konfirmasi'),
                                                ),
                                            ],
                                          ),
                                          TextButton(
                                            onPressed: () async {
                                              await ref
                                                  .read(
                                                      remindersRepositoryProvider)
                                                  .cancel(r.id);
                                              _load();
                                            },
                                            child: const Text(
                                              'Batalkan Reminder',
                                              style: TextStyle(
                                                  color: AppTheme.danger),
                                            ),
                                          ),
                                        ],
                                      ],
                                    ),
                                  ),
                                );
                              },
                            ),
                          ),
          ),
        ],
      ),
    );
  }
}

class ReminderSettingsScreen extends ConsumerStatefulWidget {
  const ReminderSettingsScreen({super.key});

  @override
  ConsumerState<ReminderSettingsScreen> createState() =>
      _ReminderSettingsScreenState();
}

class _ReminderSettingsScreenState
    extends ConsumerState<ReminderSettingsScreen> {
  final _delayCtrl = TextEditingController(text: '60');
  final _templateCtrl = TextEditingController();
  bool _enabled = false;
  String _mode = 'MANUAL_ONLY';
  bool _fallbackEnabled = false;
  bool _waConfigured = false;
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
      final s = await ref.read(remindersRepositoryProvider).getSettings();
      _enabled = s.isEnabled;
      _mode = s.deliveryMode;
      _fallbackEnabled = s.fallbackEnabled;
      _delayCtrl.text = s.fallbackDelayMinutes.toString();
      _templateCtrl.text = s.reminderTemplate ?? '';
      _waConfigured = s.whatsappConfigured;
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
    final delay = int.tryParse(_delayCtrl.text.trim()) ?? 60;
    setState(() => _saving = true);
    try {
      await ref.read(remindersRepositoryProvider).updateSettings(
            isEnabled: _enabled,
            deliveryMode: _mode,
            fallbackEnabled: _fallbackEnabled,
            fallbackDelayMinutes: delay,
            reminderTemplate: _templateCtrl.text.trim(),
          );
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Pengaturan reminder disimpan')),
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
  void dispose() {
    _delayCtrl.dispose();
    _templateCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Pengaturan Reminder')),
      body: _loading
          ? const AppLoadingView()
          : ListView(
              padding: const EdgeInsets.all(16),
              children: [
                if (!_waConfigured)
                  Card(
                    color: AppTheme.warning.withValues(alpha: 0.12),
                    child: const Padding(
                      padding: EdgeInsets.all(12),
                      child: Text(
                        'WhatsApp Gateway (Fonnte / Cloud API) belum dikonfigurasi. Mode otomatis dan fallback memerlukan konfigurasi aktif di menu Integrasi WhatsApp.',
                      ),
                    ),
                  ),
                const SizedBox(height: 12),
                Card(
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        SwitchListTile(
                          contentPadding: EdgeInsets.zero,
                          title: const Text('Aktifkan Reminder Utang'),
                          value: _enabled,
                          onChanged: (v) => setState(() => _enabled = v),
                        ),
                        const SizedBox(height: 8),
                        DropdownButtonFormField<String>(
                          initialValue: _mode,
                          decoration:
                              const InputDecoration(labelText: 'Mode Pengiriman'),
                          items: const [
                            DropdownMenuItem(
                              value: 'MANUAL_ONLY',
                              child: Text('Manual Saja (MANUAL_ONLY)'),
                            ),
                            DropdownMenuItem(
                              value: 'MANUAL_WITH_AUTO_FALLBACK',
                              child: Text(
                                  'Manual + Fallback Otomatis (Direkomendasikan)'),
                            ),
                            DropdownMenuItem(
                              value: 'AUTOMATIC_ONLY',
                              child: Text('Otomatis Saja (AUTOMATIC_ONLY)'),
                            ),
                          ],
                          onChanged: (v) => setState(() {
                            _mode = v ?? 'MANUAL_ONLY';
                            if (_mode == 'MANUAL_WITH_AUTO_FALLBACK') {
                              _fallbackEnabled = true;
                            }
                          }),
                        ),
                        const SizedBox(height: 12),
                        if (_mode == 'MANUAL_WITH_AUTO_FALLBACK')
                          SwitchListTile(
                            contentPadding: EdgeInsets.zero,
                            title: const Text('Aktifkan Automatic Fallback'),
                            subtitle: const Text(
                              'Kirim otomatis via WhatsApp API (Fonnte / Cloud API) jika belum dikonfirmasi manual.',
                            ),
                            value: _fallbackEnabled,
                            onChanged: (v) =>
                                setState(() => _fallbackEnabled = v),
                          ),
                        const SizedBox(height: 12),
                        TextField(
                          controller: _delayCtrl,
                          keyboardType: TextInputType.number,
                          onChanged: (_) => setState(() {}),
                          decoration: const InputDecoration(
                            labelText: 'Delay Fallback (menit)',
                            helperText:
                                'Rentang 1 - 10080 menit (contoh: 5 menit)',
                          ),
                        ),
                        const SizedBox(height: 8),
                        Wrap(
                          spacing: 8,
                          runSpacing: 8,
                          children: [5, 15, 30, 60].map((minutes) {
                            final isSelected =
                                int.tryParse(_delayCtrl.text.trim()) == minutes;
                            return ChoiceChip(
                              label: Text('$minutes menit'),
                              selected: isSelected,
                              onSelected: (_) => setState(() {
                                _delayCtrl.text = minutes.toString();
                              }),
                            );
                          }).toList(),
                        ),
                        const SizedBox(height: 12),
                        TextField(
                          controller: _templateCtrl,
                          decoration: const InputDecoration(
                            labelText: 'Nama Template Meta (opsional)',
                          ),
                        ),
                        const SizedBox(height: 18),
                        FilledButton(
                          onPressed: _saving ? null : _save,
                          child: const Text('Simpan Pengaturan'),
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
