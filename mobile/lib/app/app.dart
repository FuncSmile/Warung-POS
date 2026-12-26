import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../core/utils/data_sync.dart';
import '../features/app_update/app_update.dart';
import '../features/auth/auth_models.dart';
import '../features/auth/auth_provider.dart';
import '../features/pos/pos_provider.dart';
import 'router.dart';
import 'theme.dart';

class WarungPosApp extends ConsumerStatefulWidget {
  const WarungPosApp({super.key});

  @override
  ConsumerState<WarungPosApp> createState() => _WarungPosAppState();
}

class _WarungPosAppState extends ConsumerState<WarungPosApp>
    with WidgetsBindingObserver {
  bool _checkedUpdate = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    WidgetsBinding.instance.addPostFrameCallback((_) => _checkUpdateOnStart());
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed &&
        ref.read(authProvider).isAuthenticated) {
      invalidateAllTenantData(ref);
      ref.read(authProvider.notifier).refreshProfile();
    }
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
    ref.listen<AuthState>(authProvider, (prev, next) {
      if (prev?.user?.id != next.user?.id) {
        invalidateAllTenantData(ref);
        ref.read(posCartProvider.notifier).clear();
      }
    });

    final router = ref.watch(routerProvider);
    return MaterialApp.router(
      title: 'WarungPOS',
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light(),
      routerConfig: router,
    );
  }
}
