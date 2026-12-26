import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import '../auth/auth_provider.dart';
import 'reports_data.dart';

class DashboardScreen extends ConsumerWidget {
  const DashboardScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final user = ref.watch(authProvider).user;
    final dashAsync = ref.watch(dashboardSummaryProvider);

    return Scaffold(
      appBar: AppBar(
        title: Row(
          children: [
            Image.asset(
              'assets/images/app_logo.png',
              height: 34,
              fit: BoxFit.contain,
            ),
            const SizedBox(width: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(user?.shop.name ?? 'WarungPOS',
                      style: const TextStyle(
                          fontSize: 18, fontWeight: FontWeight.w800)),
                  Text(
                    'Halo, ${user?.name ?? 'Owner'}',
                    style:
                        TextStyle(fontSize: 12, color: Colors.grey.shade600),
                  ),
                ],
              ),
            ),
          ],
        ),
        actions: [
          IconButton(
            tooltip: 'Reminder Utang',
            icon: const Icon(Icons.notifications_active_outlined),
            onPressed: () => context.push('/reminders'),
          ),
          IconButton(
            tooltip: 'Pengaturan',
            icon: const Icon(Icons.settings_outlined),
            onPressed: () => context.push('/settings'),
          ),
        ],
      ),
      body: dashAsync.when(
        loading: () => const AppLoadingView(),
        error: (err, _) => AppErrorView(
          message: err.toString(),
          onRetry: () => ref.invalidate(dashboardSummaryProvider),
        ),
        data: (d) => RefreshIndicator(
          onRefresh: () async {
            ref.invalidate(dashboardSummaryProvider);
            await ref.read(authProvider.notifier).refreshProfile();
          },
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              // Highlight clearly separating Penjualan vs Uang Diterima (PRD FR-006)
              GridView.count(
                shrinkWrap: true,
                physics: const NeverScrollableScrollPhysics(),
                crossAxisCount: 2,
                mainAxisSpacing: 10,
                crossAxisSpacing: 10,
                childAspectRatio: 1.45,
                children: [
                  _MetricCard(
                    title: 'Penjualan Hari Ini',
                    value: Formatters.rupiah(d.totalSales),
                    subtitle: '${d.transactionCount} transaksi',
                    color: AppTheme.primary,
                    icon: Icons.point_of_sale,
                  ),
                  _MetricCard(
                    title: 'Uang Diterima',
                    value: Formatters.rupiah(d.cashReceived),
                    subtitle: 'Tunai + bayar utang',
                    color: AppTheme.success,
                    icon: Icons.account_balance_wallet_outlined,
                  ),
                  _MetricCard(
                    title: 'Utang Baru Hari Ini',
                    value: Formatters.rupiah(d.newDebt),
                    subtitle: 'Transaksi kredit baru',
                    color: AppTheme.warning,
                    icon: Icons.receipt_long_outlined,
                  ),
                  _MetricCard(
                    title: 'Bayar Utang Hari Ini',
                    value: Formatters.rupiah(d.debtPaymentsReceived),
                    subtitle: 'Penerimaan cicilan',
                    color: AppTheme.info,
                    icon: Icons.payments_outlined,
                  ),
                ],
              ),
              const SizedBox(height: 12),
              Card(
                color: AppTheme.primaryDark,
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          const Text('Total Sisa Utang Pelanggan',
                              style: TextStyle(color: Colors.white70)),
                          const SizedBox(height: 4),
                          Text(
                            Formatters.rupiah(d.outstandingDebt),
                            style: const TextStyle(
                                color: Colors.white,
                                fontSize: 22,
                                fontWeight: FontWeight.w800),
                          ),
                        ],
                      ),
                      TextButton(
                        onPressed: () => context.push('/reports'),
                        style: TextButton.styleFrom(
                            foregroundColor: const Color(0xFFFFD8A8)),
                        child: const Text('Laporan →'),
                      ),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 14),
              Row(
                children: [
                  Expanded(
                    child: OutlinedButton.icon(
                      onPressed: () => context.push('/customers'),
                      icon: const Icon(Icons.people_outline),
                      label: const Text('Pelanggan'),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: OutlinedButton.icon(
                      onPressed: () => context.push('/whatsapp-settings'),
                      icon: const Icon(Icons.chat_outlined),
                      label: const Text('WhatsApp'),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 18),
              const Text('Produk Terlaris Hari Ini',
                  style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
              const SizedBox(height: 8),
              if (d.topProducts.isEmpty)
                const Card(
                  child: Padding(
                    padding: EdgeInsets.all(16),
                    child: Text('Belum ada penjualan hari ini.'),
                  ),
                )
              else
                Card(
                  child: Column(
                    children: d.topProducts
                        .map(
                          (p) => ListTile(
                            dense: true,
                            title: Text(p.productName,
                                style: const TextStyle(
                                    fontWeight: FontWeight.w600)),
                            subtitle: Text('${p.totalQuantity} terjual'),
                            trailing: Text(Formatters.rupiah(p.totalRevenue),
                                style: const TextStyle(
                                    fontWeight: FontWeight.w700)),
                          ),
                        )
                        .toList(),
                  ),
                ),
              const SizedBox(height: 18),
              const Text('Transaksi Terbaru',
                  style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
              const SizedBox(height: 8),
              if (d.recentTransactions.isEmpty)
                const Card(
                  child: Padding(
                    padding: EdgeInsets.all(16),
                    child: Text('Belum ada transaksi hari ini.'),
                  ),
                )
              else
                ...d.recentTransactions.map(
                  (tx) => Card(
                    margin: const EdgeInsets.only(bottom: 8),
                    child: ListTile(
                      dense: true,
                      title: Text(tx.transactionNumber,
                          style: const TextStyle(fontWeight: FontWeight.w700)),
                      subtitle: Text(
                          '${tx.customerName ?? 'Umum'} • ${tx.transactionType == 'CREDIT' ? 'Utang' : 'Tunai'}'),
                      trailing: Column(
                        mainAxisAlignment: MainAxisAlignment.center,
                        crossAxisAlignment: CrossAxisAlignment.end,
                        children: [
                          Text(Formatters.rupiah(tx.totalAmount),
                              style: const TextStyle(
                                  fontWeight: FontWeight.w800)),
                          Text(tx.paymentStatus,
                              style: const TextStyle(fontSize: 11)),
                        ],
                      ),
                      onTap: () => context.push('/transactions/${tx.id}'),
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _MetricCard extends StatelessWidget {
  const _MetricCard({
    required this.title,
    required this.value,
    required this.subtitle,
    required this.color,
    required this.icon,
  });

  final String title;
  final String value;
  final String subtitle;
  final Color color;
  final IconData icon;

  @override
  Widget build(BuildContext context) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Row(
              children: [
                Icon(icon, size: 16, color: color),
                const SizedBox(width: 6),
                Expanded(
                  child: Text(
                    title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style:
                        TextStyle(fontSize: 11.5, color: Colors.grey.shade700),
                  ),
                ),
              ],
            ),
            Text(
              value,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: 16.5,
                fontWeight: FontWeight.w800,
                color: color,
              ),
            ),
            Text(
              subtitle,
              style: TextStyle(fontSize: 10.5, color: Colors.grey.shade600),
            ),
          ],
        ),
      ),
    );
  }
}
