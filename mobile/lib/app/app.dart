import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../features/app_update/app_update.dart';
import 'router.dart';
import 'theme.dart';

class WarungPosApp extends ConsumerStatefulWidget {
  const WarungPosApp({super.key});

  @override
  ConsumerState<WarungPosApp> createState() => _WarungPosAppState();
}

class _WarungPosAppState extends ConsumerState<WarungPosApp> {
  bool _checkedUpdate = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) => _checkUpdateOnStart());
  }

  Future<void> _checkUpdateOnStart() async {
    if (_checkedUpdate || !shouldAutoCheckForUpdate) return;
    _checkedUpdate = true;

    final result =
        await ref.read(appUpdateRepositoryProvider).checkForUpdate(silent: true);
    if (result == null || result.status == UpdateStatus.upToDate) return;

    final ctx = rootNavigatorKey.currentContext;
    if (ctx != null && ctx.mounted) {
      await showAppUpdateDialog(ctx, result);
    }
  }

  @override
  Widget build(BuildContext context) {
    final router = ref.watch(routerProvider);
    return MaterialApp.router(
      title: 'WarungPOS',
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light(),
      routerConfig: router,
    );
  }
}
