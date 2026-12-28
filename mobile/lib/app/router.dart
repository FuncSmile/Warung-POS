import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../core/utils/data_sync.dart';
import '../features/auth/auth_provider.dart';
import '../features/auth/login_screen.dart';
import '../features/auth/register_screen.dart';
import '../features/customers/customers_data.dart';
import '../features/customers/customers_screens.dart';
import '../features/debts/debt_transaction_detail_screen.dart';
import '../features/debts/debts_screens.dart';
import '../features/pos/pos_screen.dart';
import '../features/products/products_data.dart';
import '../features/products/products_screens.dart';
import '../features/reminders/reminders_screens.dart';
import '../features/reports/dashboard_screen.dart';
import '../features/reports/reports_screen.dart';
import '../features/settings/settings_screens.dart';
import '../features/transactions/transactions_screens.dart';
import '../features/whatsapp/whatsapp_screens.dart';

final rootNavigatorKey = GlobalKey<NavigatorState>();

final routerProvider = Provider<GoRouter>((ref) {
  final auth = ref.watch(authProvider);

  return GoRouter(
    navigatorKey: rootNavigatorKey,
    initialLocation: '/dashboard',
    redirect: (context, state) {
      if (!auth.isInitialized) return null;
      final isAuthPage = state.matchedLocation == '/login' ||
          state.matchedLocation == '/register';
      if (!auth.isAuthenticated && !isAuthPage) return '/login';
      if (auth.isAuthenticated && isAuthPage) return '/dashboard';
      return null;
    },
    routes: [
      GoRoute(path: '/login', builder: (_, __) => const LoginScreen()),
      GoRoute(path: '/register', builder: (_, __) => const RegisterScreen()),
      StatefulShellRoute.indexedStack(
        builder: (context, state, shell) => Consumer(
          builder: (context, ref, _) => Scaffold(
            body: shell,
            bottomNavigationBar: NavigationBar(
              selectedIndex: shell.currentIndex,
              onDestinationSelected: (idx) {
                shell.goBranch(idx);
                invalidateTabData(ref, idx);
              },
              destinations: const [
                NavigationDestination(
                  icon: Icon(Icons.dashboard_outlined),
                  selectedIcon: Icon(Icons.dashboard),
                  label: 'Dashboard',
                ),
                NavigationDestination(
                  icon: Icon(Icons.point_of_sale_outlined),
                  selectedIcon: Icon(Icons.point_of_sale),
                  label: 'POS',
                ),
                NavigationDestination(
                  icon: Icon(Icons.account_balance_wallet_outlined),
                  selectedIcon: Icon(Icons.account_balance_wallet),
                  label: 'Utang',
                ),
                NavigationDestination(
                  icon: Icon(Icons.receipt_long_outlined),
                  selectedIcon: Icon(Icons.receipt_long),
                  label: 'Riwayat',
                ),
                NavigationDestination(
                  icon: Icon(Icons.inventory_2_outlined),
                  selectedIcon: Icon(Icons.inventory_2),
                  label: 'Produk',
                ),
              ],
            ),
          ),
        ),
        branches: [
          StatefulShellBranch(routes: [
            GoRoute(
                path: '/dashboard',
                builder: (_, __) => const DashboardScreen()),
          ]),
          StatefulShellBranch(routes: [
            GoRoute(path: '/pos', builder: (_, __) => const PosScreen()),
          ]),
          StatefulShellBranch(routes: [
            GoRoute(path: '/debts', builder: (_, __) => const DebtsScreen()),
          ]),
          StatefulShellBranch(routes: [
            GoRoute(
                path: '/transactions',
                builder: (_, __) => const TransactionsScreen()),
          ]),
          StatefulShellBranch(routes: [
            GoRoute(
                path: '/products', builder: (_, __) => const ProductsScreen()),
          ]),
        ],
      ),
      GoRoute(
        path: '/products/new',
        builder: (_, __) => const ProductFormScreen(),
      ),
      GoRoute(
        path: '/products/:id/edit',
        builder: (_, state) =>
            ProductFormScreen(existing: state.extra as ProductModel?),
      ),
      GoRoute(
        path: '/customers',
        builder: (_, __) => const CustomersScreen(),
      ),
      GoRoute(
        path: '/customers/new',
        builder: (_, __) => const CustomerFormScreen(),
      ),
      GoRoute(
        path: '/customers/:id/edit',
        builder: (_, state) =>
            CustomerFormScreen(existing: state.extra as CustomerModel?),
      ),
      GoRoute(
        path: '/transactions/:id',
        builder: (_, state) =>
            TransactionDetailScreen(transactionId: state.pathParameters['id']!),
      ),
      GoRoute(
        path: '/debts/customers/:id',
        builder: (_, state) =>
            CustomerDebtDetailScreen(customerId: state.pathParameters['id']!),
      ),
      GoRoute(
        path: '/debts/customers/:customerId/transactions/:transactionId',
        builder: (_, state) => DebtTransactionDetailScreen(
          customerId: state.pathParameters['customerId']!,
          transactionId: state.pathParameters['transactionId']!,
        ),
      ),
      GoRoute(path: '/reports', builder: (_, __) => const ReportsScreen()),
      GoRoute(path: '/reminders', builder: (_, __) => const RemindersScreen()),
      GoRoute(
        path: '/reminders/settings',
        builder: (_, __) => const ReminderSettingsScreen(),
      ),
      GoRoute(
        path: '/whatsapp-settings',
        builder: (_, __) => const WhatsAppSettingsScreen(),
      ),
      GoRoute(
        path: '/whatsapp-messages',
        builder: (_, __) => const WhatsAppMessagesScreen(),
      ),
      GoRoute(
        path: '/settings',
        builder: (_, __) => const AppSettingsScreen(),
      ),
      GoRoute(path: '/profile', builder: (_, __) => const ProfileScreen()),
    ],
  );
});
