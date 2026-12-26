import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:package_info_plus/package_info_plus.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../app/theme.dart';
import '../../core/network/dio_client.dart';

enum UpdateStatus {
  upToDate,
  optionalUpdate,
  forceUpdate,
}

class AppVersionInfo {
  const AppVersionInfo({
    required this.latestVersion,
    required this.latestBuildNumber,
    required this.minSupportedBuildNumber,
    required this.forceUpdate,
    required this.downloadUrl,
    required this.releaseNotes,
  });

  final String latestVersion;
  final int latestBuildNumber;
  final int minSupportedBuildNumber;
  final bool forceUpdate;
  final String downloadUrl;
  final String releaseNotes;

  factory AppVersionInfo.fromJson(Map<String, dynamic> json) => AppVersionInfo(
        latestVersion: (json['latest_version'] as String?) ?? '1.0.0',
        latestBuildNumber: (json['latest_build_number'] as num?)?.toInt() ?? 1,
        minSupportedBuildNumber:
            (json['min_supported_build_number'] as num?)?.toInt() ?? 1,
        forceUpdate: (json['force_update'] as bool?) ?? false,
        downloadUrl: ((json['download_url'] as String?) ?? '').trim(),
        releaseNotes: ((json['release_notes'] as String?) ?? '').trim(),
      );
}

class UpdateCheckResult {
  const UpdateCheckResult({
    required this.status,
    required this.currentVersion,
    required this.currentBuildNumber,
    required this.remote,
  });

  final UpdateStatus status;
  final String currentVersion;
  final int currentBuildNumber;
  final AppVersionInfo remote;
}

/// Pure comparison logic for in-app APK update checks.
/// Safety guard: never prompt or lock users out if `downloadUrl` is empty.
UpdateStatus evaluateAppUpdate({
  required int currentBuildNumber,
  required AppVersionInfo remote,
}) {
  if (remote.downloadUrl.trim().isEmpty) {
    return UpdateStatus.upToDate;
  }
  if (currentBuildNumber < remote.minSupportedBuildNumber ||
      (remote.forceUpdate && currentBuildNumber < remote.latestBuildNumber)) {
    return UpdateStatus.forceUpdate;
  }
  if (currentBuildNumber < remote.latestBuildNumber) {
    return UpdateStatus.optionalUpdate;
  }
  return UpdateStatus.upToDate;
}

class AppUpdateRepository {
  AppUpdateRepository(this._client);
  final DioClient _client;

  Future<AppVersionInfo> fetchLatestVersion() async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>('/app/version');
      return AppVersionInfo.fromJson(
        res.data!['data'] as Map<String, dynamic>,
      );
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<UpdateCheckResult?> checkForUpdate({bool silent = true}) async {
    try {
      final pkg = await PackageInfo.fromPlatform();
      final currentBuild = int.tryParse(pkg.buildNumber) ?? 1;
      final remote = await fetchLatestVersion();
      final status = evaluateAppUpdate(
        currentBuildNumber: currentBuild,
        remote: remote,
      );
      return UpdateCheckResult(
        status: status,
        currentVersion: pkg.version,
        currentBuildNumber: currentBuild,
        remote: remote,
      );
    } catch (_) {
      if (silent) return null;
      rethrow;
    }
  }
}

final appUpdateRepositoryProvider = Provider<AppUpdateRepository>((ref) {
  return AppUpdateRepository(ref.watch(dioClientProvider));
});

final installedPackageInfoProvider = FutureProvider<PackageInfo>((ref) {
  return PackageInfo.fromPlatform();
});

Future<void> showAppUpdateDialog(
  BuildContext context,
  UpdateCheckResult result,
) async {
  final isForce = result.status == UpdateStatus.forceUpdate;
  await showDialog<void>(
    context: context,
    barrierDismissible: !isForce,
    builder: (ctx) => PopScope(
      canPop: !isForce,
      child: AlertDialog(
        title: Text(
          isForce ? 'Wajib Update Aplikasi' : 'Update Tersedia',
          style: const TextStyle(fontWeight: FontWeight.w800),
        ),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Versi terpasang: v${result.currentVersion} (Build ${result.currentBuildNumber})\n'
              'Versi terbaru: v${result.remote.latestVersion} (Build ${result.remote.latestBuildNumber})',
              style: const TextStyle(fontWeight: FontWeight.w600),
            ),
            if (result.remote.releaseNotes.isNotEmpty) ...[
              const SizedBox(height: 12),
              const Text(
                'Catatan pembaruan:',
                style: TextStyle(fontWeight: FontWeight.w700, fontSize: 13),
              ),
              const SizedBox(height: 4),
              Text(result.remote.releaseNotes),
            ],
            if (isForce) ...[
              const SizedBox(height: 12),
              const Text(
                'Versi ini sudah tidak didukung. Silakan perbarui aplikasi untuk melanjutkan.',
                style: TextStyle(color: AppTheme.danger, fontSize: 12.5),
              ),
            ],
          ],
        ),
        actions: [
          if (!isForce)
            TextButton(
              onPressed: () => Navigator.of(ctx).pop(),
              child: const Text('Nanti'),
            ),
          FilledButton.icon(
            style: FilledButton.styleFrom(minimumSize: const Size(140, 42)),
            onPressed: () async {
              final uri = Uri.tryParse(result.remote.downloadUrl);
              if (uri != null) {
                await launchUrl(uri, mode: LaunchMode.externalApplication);
              }
              if (!isForce && ctx.mounted) {
                Navigator.of(ctx).pop();
              }
            },
            icon: const Icon(Icons.download_outlined, size: 18),
            label: const Text('Update Sekarang'),
          ),
        ],
      ),
    ),
  );
}

bool get shouldAutoCheckForUpdate => !kIsWeb;
