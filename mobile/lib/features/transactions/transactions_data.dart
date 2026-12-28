import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';

class TransactionItemModel {
  const TransactionItemModel({
    required this.id,
    this.productId,
    required this.productName,
    required this.quantity,
    required this.unitPrice,
    required this.subtotal,
  });

  final String id;
  final String? productId;
  final String productName;
  final int quantity;
  final int unitPrice;
  final int subtotal;

  factory TransactionItemModel.fromJson(Map<String, dynamic> json) =>
      TransactionItemModel(
        id: json['id'] as String,
        productId: json['product_id'] as String?,
        productName: json['product_name'] as String,
        quantity: (json['quantity'] as num).toInt(),
        unitPrice: (json['unit_price'] as num).toInt(),
        subtotal: (json['subtotal'] as num).toInt(),
      );
}

class PaymentRecordModel {
  const PaymentRecordModel({
    required this.id,
    required this.transactionId,
    this.transactionNumber,
    this.customerName,
    required this.amount,
    required this.paymentMethod,
    this.notes,
    required this.paidAt,
  });

  final String id;
  final String transactionId;
  final String? transactionNumber;
  final String? customerName;
  final int amount;
  final String paymentMethod;
  final String? notes;
  final DateTime paidAt;

  factory PaymentRecordModel.fromJson(Map<String, dynamic> json) =>
      PaymentRecordModel(
        id: json['id'] as String,
        transactionId: json['transaction_id'] as String,
        transactionNumber: json['transaction_number'] as String?,
        customerName: json['customer_name'] as String?,
        amount: (json['amount'] as num).toInt(),
        paymentMethod: json['payment_method'] as String,
        notes: json['notes'] as String?,
        paidAt: DateTime.parse(json['paid_at'] as String),
      );
}

class PaymentAdjustmentModel {
  const PaymentAdjustmentModel({
    required this.id,
    required this.adjustmentType,
    required this.amount,
    required this.reason,
    required this.createdAt,
  });

  final String id;
  final String adjustmentType;
  final int amount;
  final String reason;
  final DateTime createdAt;

  factory PaymentAdjustmentModel.fromJson(Map<String, dynamic> json) =>
      PaymentAdjustmentModel(
        id: json['id'] as String,
        adjustmentType: json['adjustment_type'] as String,
        amount: (json['amount'] as num).toInt(),
        reason: json['reason'] as String,
        createdAt: DateTime.parse(json['created_at'] as String),
      );
}

class TransactionSummaryModel {
  const TransactionSummaryModel({
    required this.id,
    required this.transactionNumber,
    this.customerId,
    this.customerName,
    this.customerWhatsappPhone,
    required this.transactionType,
    required this.totalAmount,
    required this.totalPaid,
    required this.remainingDebt,
    required this.paymentStatus,
    required this.transactionStatus,
    this.notes,
    required this.createdAt,
    this.items = const [],
  });

  final String id;
  final String transactionNumber;
  final String? customerId;
  final String? customerName;
  final String? customerWhatsappPhone;
  final String transactionType;
  final int totalAmount;
  final int totalPaid;
  final int remainingDebt;
  final String paymentStatus;
  final String transactionStatus;
  final String? notes;
  final DateTime createdAt;
  final List<TransactionItemModel> items;

  factory TransactionSummaryModel.fromJson(Map<String, dynamic> json) =>
      TransactionSummaryModel(
        id: json['id'] as String,
        transactionNumber: json['transaction_number'] as String,
        customerId: json['customer_id'] as String?,
        customerName: json['customer_name'] as String?,
        customerWhatsappPhone: json['customer_whatsapp_phone'] as String?,
        transactionType: json['transaction_type'] as String,
        totalAmount: (json['total_amount'] as num).toInt(),
        totalPaid: (json['total_paid'] as num).toInt(),
        remainingDebt: (json['remaining_debt'] as num).toInt(),
        paymentStatus: json['payment_status'] as String,
        transactionStatus: json['transaction_status'] as String,
        notes: json['notes'] as String?,
        createdAt: DateTime.parse(json['created_at'] as String),
        items: (json['items'] as List<dynamic>? ?? const [])
            .map(
                (e) => TransactionItemModel.fromJson(e as Map<String, dynamic>))
            .toList(),
      );
}

class TransactionDetailModel {
  const TransactionDetailModel({
    required this.id,
    required this.transactionNumber,
    this.customerId,
    this.customerName,
    this.customerWhatsappPhone,
    required this.transactionType,
    required this.totalAmount,
    required this.totalPaid,
    required this.remainingDebt,
    required this.changeAmount,
    required this.paymentStatus,
    required this.transactionStatus,
    this.notes,
    this.voidReason,
    this.voidedAt,
    required this.createdAt,
    required this.items,
    required this.payments,
    required this.adjustments,
  });

  final String id;
  final String transactionNumber;
  final String? customerId;
  final String? customerName;
  final String? customerWhatsappPhone;
  final String transactionType;
  final int totalAmount;
  final int totalPaid;
  final int remainingDebt;
  final int changeAmount;
  final String paymentStatus;
  final String transactionStatus;
  final String? notes;
  final String? voidReason;
  final DateTime? voidedAt;
  final DateTime createdAt;
  final List<TransactionItemModel> items;
  final List<PaymentRecordModel> payments;
  final List<PaymentAdjustmentModel> adjustments;

  factory TransactionDetailModel.fromJson(Map<String, dynamic> json) =>
      TransactionDetailModel(
        id: json['id'] as String,
        transactionNumber: json['transaction_number'] as String,
        customerId: json['customer_id'] as String?,
        customerName: json['customer_name'] as String?,
        customerWhatsappPhone: json['customer_whatsapp_phone'] as String?,
        transactionType: json['transaction_type'] as String,
        totalAmount: (json['total_amount'] as num).toInt(),
        totalPaid: (json['total_paid'] as num).toInt(),
        remainingDebt: (json['remaining_debt'] as num).toInt(),
        changeAmount: (json['change_amount'] as num?)?.toInt() ?? 0,
        paymentStatus: json['payment_status'] as String,
        transactionStatus: json['transaction_status'] as String,
        notes: json['notes'] as String?,
        voidReason: json['void_reason'] as String?,
        voidedAt: json['voided_at'] != null
            ? DateTime.parse(json['voided_at'] as String)
            : null,
        createdAt: DateTime.parse(json['created_at'] as String),
        items: (json['items'] as List<dynamic>)
            .map((e) => TransactionItemModel.fromJson(e as Map<String, dynamic>))
            .toList(),
        payments: (json['payments'] as List<dynamic>)
            .map((e) => PaymentRecordModel.fromJson(e as Map<String, dynamic>))
            .toList(),
        adjustments: (json['adjustments'] as List<dynamic>? ?? [])
            .map((e) =>
                PaymentAdjustmentModel.fromJson(e as Map<String, dynamic>))
            .toList(),
      );
}

class TransactionsRepository {
  TransactionsRepository(this._client);
  final DioClient _client;

  Future<TransactionDetailModel> createTransaction({
    required String idempotencyKey,
    String? customerId,
    required String transactionType,
    required List<({String productId, int quantity})> items,
    int? initialPayment,
    String paymentMethod = 'CASH',
    String? notes,
  }) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/transactions',
        options: Options(headers: {'Idempotency-Key': idempotencyKey}),
        data: {
          'customer_id': customerId,
          'transaction_type': transactionType,
          'items': items
              .map((i) => {'product_id': i.productId, 'quantity': i.quantity})
              .toList(),
          'initial_payment': initialPayment,
          'payment_method': paymentMethod,
          'notes': notes,
        },
      );
      return TransactionDetailModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<List<TransactionSummaryModel>> listTransactions({
    String? transactionType,
    String? paymentStatus,
    String? search,
  }) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/transactions',
        queryParameters: {
          if (transactionType != null) 'transaction_type': transactionType,
          if (paymentStatus != null) 'payment_status': paymentStatus,
          if (search != null && search.trim().isNotEmpty) 'search': search.trim(),
          'per_page': 50,
        },
      );
      final list = res.data!['data'] as List<dynamic>;
      return list
          .map((e) =>
              TransactionSummaryModel.fromJson(e as Map<String, dynamic>))
          .toList();
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<TransactionDetailModel> getTransaction(String id) async {
    try {
      final res =
          await _client.raw.get<Map<String, dynamic>>('/transactions/$id');
      return TransactionDetailModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<TransactionDetailModel> voidTransaction(
    String id,
    String reason,
  ) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/transactions/$id/void',
        data: {'reason': reason},
      );
      return TransactionDetailModel.fromJson(
          res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<Map<String, dynamic>> addPayment({
    required String transactionId,
    required int amount,
    required String paymentMethod,
    String? notes,
    String? idempotencyKey,
  }) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/transactions/$transactionId/payments',
        options: idempotencyKey != null
            ? Options(headers: {'Idempotency-Key': idempotencyKey})
            : null,
        data: {
          'amount': amount,
          'payment_method': paymentMethod,
          'notes': notes,
        },
      );
      return res.data!['data'] as Map<String, dynamic>;
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }
}

final transactionsRepositoryProvider = Provider<TransactionsRepository>((ref) {
  return TransactionsRepository(ref.watch(dioClientProvider));
});

final transactionsListProvider = FutureProvider.family<
    List<TransactionSummaryModel>,
    ({String? type, String? paymentStatus, String? search})>((ref, filter) {
  return ref.watch(transactionsRepositoryProvider).listTransactions(
        transactionType: filter.type,
        paymentStatus: filter.paymentStatus,
        search: filter.search,
      );
});

final transactionDetailProvider =
    FutureProvider.family<TransactionDetailModel, String>((ref, id) {
  return ref.watch(transactionsRepositoryProvider).getTransaction(id);
});
