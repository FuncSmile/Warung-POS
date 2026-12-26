import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';
import '../transactions/transactions_data.dart';

class TopProductModel {
  const TopProductModel({
    this.productId,
    required this.productName,
    required this.totalQuantity,
    required this.totalRevenue,
  });

  final String? productId;
  final String productName;
  final int totalQuantity;
  final int totalRevenue;

  factory TopProductModel.fromJson(Map<String, dynamic> json) =>
      TopProductModel(
        productId: json['product_id'] as String?,
        productName: json['product_name'] as String,
        totalQuantity: (json['total_quantity'] as num).toInt(),
        totalRevenue: (json['total_revenue'] as num).toInt(),
      );
}

class ChartPointModel {
  const ChartPointModel({
    required this.label,
    required this.totalSales,
    required this.cashReceived,
    required this.newDebt,
    required this.debtPaymentsReceived,
  });

  final String label;
  final int totalSales;
  final int cashReceived;
  final int newDebt;
  final int debtPaymentsReceived;

  factory ChartPointModel.fromJson(Map<String, dynamic> json) =>
      ChartPointModel(
        label: json['label'] as String,
        totalSales: (json['total_sales'] as num).toInt(),
        cashReceived: (json['cash_received'] as num).toInt(),
        newDebt: (json['new_debt'] as num).toInt(),
        debtPaymentsReceived: (json['debt_payments_received'] as num).toInt(),
      );
}

class DashboardSummaryModel {
  const DashboardSummaryModel({
    required this.date,
    required this.timezone,
    required this.totalSales,
    required this.cashReceived,
    required this.newDebt,
    required this.debtPaymentsReceived,
    required this.transactionCount,
    required this.outstandingDebt,
    required this.topProducts,
    required this.recentTransactions,
  });

  final String date;
  final String timezone;
  final int totalSales;
  final int cashReceived;
  final int newDebt;
  final int debtPaymentsReceived;
  final int transactionCount;
  final int outstandingDebt;
  final List<TopProductModel> topProducts;
  final List<TransactionSummaryModel> recentTransactions;

  factory DashboardSummaryModel.fromJson(Map<String, dynamic> json) =>
      DashboardSummaryModel(
        date: json['date'] as String,
        timezone: (json['timezone'] as String?) ?? 'Asia/Jakarta',
        totalSales: (json['total_sales'] as num).toInt(),
        cashReceived: (json['cash_received'] as num).toInt(),
        newDebt: (json['new_debt'] as num).toInt(),
        debtPaymentsReceived: (json['debt_payments_received'] as num).toInt(),
        transactionCount: (json['transaction_count'] as num).toInt(),
        outstandingDebt: (json['outstanding_debt'] as num).toInt(),
        topProducts: (json['top_products'] as List<dynamic>? ?? [])
            .map((e) => TopProductModel.fromJson(e as Map<String, dynamic>))
            .toList(),
        recentTransactions:
            (json['recent_transactions'] as List<dynamic>? ?? [])
                .map((e) =>
                    TransactionSummaryModel.fromJson(e as Map<String, dynamic>))
                .toList(),
      );
}

class PeriodReportModel {
  const PeriodReportModel({
    required this.totalSales,
    required this.cashReceived,
    required this.newDebt,
    required this.debtPaymentsReceived,
    required this.transactionCount,
    required this.outstandingDebt,
    required this.chartPoints,
    required this.topProducts,
  });

  final int totalSales;
  final int cashReceived;
  final int newDebt;
  final int debtPaymentsReceived;
  final int transactionCount;
  final int outstandingDebt;
  final List<ChartPointModel> chartPoints;
  final List<TopProductModel> topProducts;

  factory PeriodReportModel.fromJson(Map<String, dynamic> json) {
    final metrics = json['metrics'] as Map<String, dynamic>?;
    final src = metrics ?? json;
    return PeriodReportModel(
      totalSales: (src['total_sales'] as num).toInt(),
      cashReceived: (src['cash_received'] as num).toInt(),
      newDebt: (src['new_debt'] as num).toInt(),
      debtPaymentsReceived: (src['debt_payments_received'] as num).toInt(),
      transactionCount: (src['transaction_count'] as num).toInt(),
      outstandingDebt: (src['outstanding_debt'] as num).toInt(),
      chartPoints: (json['chart_points'] as List<dynamic>? ?? [])
          .map((e) => ChartPointModel.fromJson(e as Map<String, dynamic>))
          .toList(),
      topProducts: (json['top_products'] as List<dynamic>? ?? [])
          .map((e) => TopProductModel.fromJson(e as Map<String, dynamic>))
          .toList(),
    );
  }
}

class ReportsRepository {
  ReportsRepository(this._client);
  final DioClient _client;

  Future<DashboardSummaryModel> getDashboardSummary() async {
    try {
      final res =
          await _client.raw.get<Map<String, dynamic>>('/dashboard/summary');
      return DashboardSummaryModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<PeriodReportModel> getDailyReport({String? date}) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/reports/daily',
        queryParameters: {if (date != null) 'date': date},
      );
      return PeriodReportModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<PeriodReportModel> getMonthlyReport({int? year, int? month}) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/reports/monthly',
        queryParameters: {
          if (year != null) 'year': year,
          if (month != null) 'month': month,
        },
      );
      return PeriodReportModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<PeriodReportModel> getYearlyReport({int? year}) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/reports/yearly',
        queryParameters: {if (year != null) 'year': year},
      );
      return PeriodReportModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<PeriodReportModel> getSalesRange({
    required String startDate,
    required String endDate,
  }) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/reports/sales',
        queryParameters: {'start_date': startDate, 'end_date': endDate},
      );
      return PeriodReportModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }
}

final reportsRepositoryProvider = Provider<ReportsRepository>((ref) {
  return ReportsRepository(ref.watch(dioClientProvider));
});

final dashboardSummaryProvider = FutureProvider<DashboardSummaryModel>((ref) {
  return ref.watch(reportsRepositoryProvider).getDashboardSummary();
});
