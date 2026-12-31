import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';
import '../transactions/transactions_data.dart';

class DebtSummaryModel {
  const DebtSummaryModel({
    required this.totalOutstandingDebt,
    required this.totalDebtCustomers,
    required this.totalUnpaidTransactions,
    required this.collectedToday,
    required this.collectedThisMonth,
  });

  final int totalOutstandingDebt;
  final int totalDebtCustomers;
  final int totalUnpaidTransactions;
  final int collectedToday;
  final int collectedThisMonth;

  factory DebtSummaryModel.fromJson(Map<String, dynamic> json) =>
      DebtSummaryModel(
        totalOutstandingDebt: (json['total_outstanding_debt'] as num).toInt(),
        totalDebtCustomers: (json['total_debt_customers'] as num).toInt(),
        totalUnpaidTransactions:
            (json['total_unpaid_transactions'] as num).toInt(),
        collectedToday: (json['collected_today'] as num).toInt(),
        collectedThisMonth: (json['collected_this_month'] as num).toInt(),
      );
}

class CustomerDebtSummaryModel {
  const CustomerDebtSummaryModel({
    required this.customerId,
    required this.customerName,
    this.whatsappPhone,
    required this.whatsappOptIn,
    required this.totalDebt,
    required this.totalPaid,
    required this.remainingDebt,
    required this.unpaidTransactionCount,
  });

  final String customerId;
  final String customerName;
  final String? whatsappPhone;
  final bool whatsappOptIn;
  final int totalDebt;
  final int totalPaid;
  final int remainingDebt;
  final int unpaidTransactionCount;

  factory CustomerDebtSummaryModel.fromJson(Map<String, dynamic> json) =>
      CustomerDebtSummaryModel(
        customerId: json['customer_id'] as String,
        customerName: json['customer_name'] as String,
        whatsappPhone: json['whatsapp_phone'] as String?,
        whatsappOptIn: (json['whatsapp_opt_in'] as bool?) ?? false,
        totalDebt: (json['total_debt'] as num).toInt(),
        totalPaid: (json['total_paid'] as num).toInt(),
        remainingDebt: (json['remaining_debt'] as num).toInt(),
        unpaidTransactionCount:
            (json['unpaid_transaction_count'] as num).toInt(),
      );
}

class CustomerDebtDetailModel {
  const CustomerDebtDetailModel({
    required this.customerId,
    required this.customerName,
    this.whatsappPhone,
    required this.whatsappOptIn,
    required this.totalDebt,
    required this.totalPaid,
    required this.remainingDebt,
    required this.transactions,
    required this.paymentHistory,
    this.clickToChatUrl,
    required this.reminderMessage,
  });

  final String customerId;
  final String customerName;
  final String? whatsappPhone;
  final bool whatsappOptIn;
  final int totalDebt;
  final int totalPaid;
  final int remainingDebt;
  final List<TransactionSummaryModel> transactions;
  final List<PaymentRecordModel> paymentHistory;
  final String? clickToChatUrl;
  final String reminderMessage;

  factory CustomerDebtDetailModel.fromJson(Map<String, dynamic> json) =>
      CustomerDebtDetailModel(
        customerId: json['customer_id'] as String,
        customerName: json['customer_name'] as String,
        whatsappPhone: json['whatsapp_phone'] as String?,
        whatsappOptIn: (json['whatsapp_opt_in'] as bool?) ?? false,
        totalDebt: (json['total_debt'] as num).toInt(),
        totalPaid: (json['total_paid'] as num).toInt(),
        remainingDebt: (json['remaining_debt'] as num).toInt(),
        transactions: (json['transactions'] as List<dynamic>)
            .map((e) =>
                TransactionSummaryModel.fromJson(e as Map<String, dynamic>))
            .toList(),
        paymentHistory: (json['payment_history'] as List<dynamic>)
            .map((e) => PaymentRecordModel.fromJson(e as Map<String, dynamic>))
            .toList(),
        clickToChatUrl: json['click_to_chat_url'] as String?,
        reminderMessage: (json['reminder_message'] as String?) ?? '',
      );
}

class CustomerDebtPaymentAllocationModel {
  const CustomerDebtPaymentAllocationModel({
    required this.transactionId,
    required this.transactionNumber,
    required this.amount,
    required this.totalAmount,
    required this.totalPaid,
    required this.remainingDebt,
    required this.paymentStatus,
  });

  final String transactionId;
  final String transactionNumber;
  final int amount;
  final int totalAmount;
  final int totalPaid;
  final int remainingDebt;
  final String paymentStatus;

  factory CustomerDebtPaymentAllocationModel.fromJson(
          Map<String, dynamic> json) =>
      CustomerDebtPaymentAllocationModel(
        transactionId: json['transaction_id'] as String,
        transactionNumber: json['transaction_number'] as String,
        amount: (json['amount'] as num).toInt(),
        totalAmount: (json['total_amount'] as num).toInt(),
        totalPaid: (json['total_paid'] as num).toInt(),
        remainingDebt: (json['remaining_debt'] as num).toInt(),
        paymentStatus: json['payment_status'] as String,
      );
}

class CustomerDebtPaymentResultModel {
  const CustomerDebtPaymentResultModel({
    required this.customerId,
    required this.customerName,
    required this.amount,
    required this.totalDebt,
    required this.totalPaid,
    required this.remainingDebt,
    required this.payments,
  });

  final String customerId;
  final String customerName;
  final int amount;
  final int totalDebt;
  final int totalPaid;
  final int remainingDebt;
  final List<CustomerDebtPaymentAllocationModel> payments;

  factory CustomerDebtPaymentResultModel.fromJson(Map<String, dynamic> json) =>
      CustomerDebtPaymentResultModel(
        customerId: json['customer_id'] as String,
        customerName: json['customer_name'] as String,
        amount: (json['amount'] as num).toInt(),
        totalDebt: (json['total_debt'] as num).toInt(),
        totalPaid: (json['total_paid'] as num).toInt(),
        remainingDebt: (json['remaining_debt'] as num).toInt(),
        payments: (json['payments'] as List<dynamic>? ?? [])
            .map((e) => CustomerDebtPaymentAllocationModel.fromJson(
                e as Map<String, dynamic>))
            .toList(),
      );
}

class DebtsRepository {
  DebtsRepository(this._client);
  final DioClient _client;

  Future<DebtSummaryModel> getSummary() async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>('/debts/summary');
      return DebtSummaryModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<List<CustomerDebtSummaryModel>> listDebts({String? search}) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/debts',
        queryParameters: {
          if (search != null && search.trim().isNotEmpty) 'search': search.trim(),
          'per_page': 100,
        },
      );
      final list = res.data!['data'] as List<dynamic>;
      return list
          .map((e) =>
              CustomerDebtSummaryModel.fromJson(e as Map<String, dynamic>))
          .toList();
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<CustomerDebtDetailModel> getCustomerDebtDetail(
      String customerId) async {
    try {
      final res = await _client.raw
          .get<Map<String, dynamic>>('/debts/customers/$customerId');
      return CustomerDebtDetailModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  /// Bayar cicilan / lunasi seluruh utang pelanggan.
  /// Backend mengalokasikan nominal secara FIFO ke transaksi utang terlama.
  Future<CustomerDebtPaymentResultModel> payCustomerDebt({
    required String customerId,
    required int amount,
    required String paymentMethod,
    String? notes,
    String? idempotencyKey,
  }) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/debts/customers/$customerId/payments',
        options: idempotencyKey != null
            ? Options(headers: {'Idempotency-Key': idempotencyKey})
            : null,
        data: {
          'amount': amount,
          'payment_method': paymentMethod,
          'notes': notes,
        },
      );
      return CustomerDebtPaymentResultModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }
}

final debtsRepositoryProvider = Provider<DebtsRepository>((ref) {
  return DebtsRepository(ref.watch(dioClientProvider));
});

final debtSummaryProvider = FutureProvider<DebtSummaryModel>((ref) {
  return ref.watch(debtsRepositoryProvider).getSummary();
});

final debtsListProvider =
    FutureProvider.family<List<CustomerDebtSummaryModel>, String?>(
        (ref, search) {
  return ref.watch(debtsRepositoryProvider).listDebts(search: search);
});

final customerDebtDetailProvider =
    FutureProvider.family<CustomerDebtDetailModel, String>((ref, customerId) {
  return ref.watch(debtsRepositoryProvider).getCustomerDebtDetail(customerId);
});
