import 'package:fl_chart/fl_chart.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/theme.dart';
import '../../core/utils/formatters.dart';
import '../../core/widgets/common_widgets.dart';
import 'reports_data.dart';

class ReportsScreen extends ConsumerStatefulWidget {
  const ReportsScreen({super.key});

  @override
  ConsumerState<ReportsScreen> createState() => _ReportsScreenState();
}

class _ReportsScreenState extends ConsumerState<ReportsScreen> {
  String _preset = 'Bulan Ini';
  PeriodReportModel? _report;
  bool _loading = true;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    final repo = ref.read(reportsRepositoryProvider);
    final now = DateTime.now().toUtc().add(const Duration(hours: 7));
    try {
      PeriodReportModel data;
      switch (_preset) {
        case 'Hari Ini':
          data = await repo.getDailyReport(date: Formatters.isoDate(now));
          break;
        case 'Kemarin':
          final y = now.subtract(const Duration(days: 1));
          data = await repo.getDailyReport(date: Formatters.isoDate(y));
          break;
        case '7 Hari':
          final start = now.subtract(const Duration(days: 6));
          data = await repo.getSalesRange(
            startDate: Formatters.isoDate(start),
            endDate: Formatters.isoDate(now),
          );
          break;
        case '30 Hari':
          final start = now.subtract(const Duration(days: 29));
          data = await repo.getSalesRange(
            startDate: Formatters.isoDate(start),
            endDate: Formatters.isoDate(now),
          );
          break;
        case 'Tahun Ini':
          data = await repo.getYearlyReport(year: now.year);
          break;
        case 'Bulan Ini':
        default:
          data = await repo.getMonthlyReport(year: now.year, month: now.month);
      }
      if (mounted) setState(() => _report = data);
    } catch (e) {
      if (mounted) setState(() => _error = e.toString());
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _pickCustomRange() async {
    final now = DateTime.now();
    final range = await showDateRangePicker(
      context: context,
      firstDate: DateTime(now.year - 2),
      lastDate: now,
    );
    if (range == null) return;
    setState(() {
      _preset = 'Khusus';
      _loading = true;
      _error = null;
    });
    try {
      final data = await ref.read(reportsRepositoryProvider).getSalesRange(
            startDate: Formatters.isoDate(range.start),
            endDate: Formatters.isoDate(range.end),
          );
      if (mounted) setState(() => _report = data);
    } catch (e) {
      if (mounted) setState(() => _error = e.toString());
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    const presets = [
      'Hari Ini',
      'Kemarin',
      '7 Hari',
      '30 Hari',
      'Bulan Ini',
      'Tahun Ini',
    ];

    return Scaffold(
      appBar: AppBar(
        title: const Text('Laporan Usaha'),
        actions: [
          IconButton(
            tooltip: 'Rentang Khusus',
            icon: const Icon(Icons.date_range),
            onPressed: _pickCustomRange,
          ),
        ],
      ),
      body: Column(
        children: [
          SizedBox(
            height: 48,
            child: ListView.separated(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
              scrollDirection: Axis.horizontal,
              itemCount: presets.length,
              separatorBuilder: (_, __) => const SizedBox(width: 8),
              itemBuilder: (ctx, i) {
                final p = presets[i];
                return ChoiceChip(
                  label: Text(p),
                  selected: _preset == p,
                  onSelected: (_) {
                    setState(() => _preset = p);
                    _load();
                  },
                );
              },
            ),
          ),
          Expanded(
            child: _loading
                ? const AppLoadingView()
                : _error != null
                    ? AppErrorView(message: _error!, onRetry: _load)
                    : _buildBody(_report!),
          ),
        ],
      ),
    );
  }

  Widget _buildBody(PeriodReportModel r) {
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              children: [
                _metricRow('Total Penjualan', r.totalSales, AppTheme.primary),
                _metricRow('Uang Diterima', r.cashReceived, AppTheme.success),
                _metricRow('Utang Baru', r.newDebt, AppTheme.warning),
                _metricRow('Pembayaran Utang', r.debtPaymentsReceived,
                    AppTheme.info),
                const Divider(),
                _metricRow(
                    'Saldo Utang Saat Ini', r.outstandingDebt, AppTheme.danger),
              ],
            ),
          ),
        ),
        if (r.chartPoints.isNotEmpty) ...[
          const SizedBox(height: 16),
          Card(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const Text('Grafik Penjualan vs Uang Diterima',
                      style: TextStyle(fontWeight: FontWeight.w700)),
                  const SizedBox(height: 16),
                  SizedBox(
                    height: 220,
                    child: BarChart(
                      BarChartData(
                        borderData: FlBorderData(show: false),
                        gridData: const FlGridData(show: true),
                        titlesData: FlTitlesData(
                          topTitles: const AxisTitles(),
                          rightTitles: const AxisTitles(),
                          bottomTitles: AxisTitles(
                            sideTitles: SideTitles(
                              showTitles: true,
                              getTitlesWidget: (val, _) {
                                final idx = val.toInt();
                                if (idx < 0 || idx >= r.chartPoints.length) {
                                  return const SizedBox.shrink();
                                }
                                if (r.chartPoints.length > 12 && idx % 5 != 0) {
                                  return const SizedBox.shrink();
                                }
                                final lbl = r.chartPoints[idx].label;
                                final short =
                                    lbl.length > 5 ? lbl.substring(8) : lbl;
                                return Text(short,
                                    style: const TextStyle(fontSize: 10));
                              },
                            ),
                          ),
                        ),
                        barGroups: List.generate(r.chartPoints.length, (i) {
                          final pt = r.chartPoints[i];
                          return BarChartGroupData(
                            x: i,
                            barRods: [
                              BarChartRodData(
                                toY: pt.totalSales.toDouble(),
                                color: AppTheme.primary,
                                width: 6,
                              ),
                              BarChartRodData(
                                toY: pt.cashReceived.toDouble(),
                                color: AppTheme.success,
                                width: 6,
                              ),
                            ],
                          );
                        }),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
        if (r.topProducts.isNotEmpty) ...[
          const SizedBox(height: 16),
          const Text('Produk Terlaris',
              style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
          const SizedBox(height: 8),
          Card(
            child: Column(
              children: r.topProducts
                  .map(
                    (p) => ListTile(
                      dense: true,
                      title: Text(p.productName,
                          style: const TextStyle(fontWeight: FontWeight.w600)),
                      subtitle: Text('${p.totalQuantity} terjual'),
                      trailing: Text(Formatters.rupiah(p.totalRevenue),
                          style: const TextStyle(fontWeight: FontWeight.w700)),
                    ),
                  )
                  .toList(),
            ),
          ),
        ],
      ],
    );
  }

  Widget _metricRow(String label, int amount, Color color) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 5),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(label),
          Text(
            Formatters.rupiah(amount),
            style: TextStyle(
                fontWeight: FontWeight.w800, color: color, fontSize: 15),
          ),
        ],
      ),
    );
  }
}
