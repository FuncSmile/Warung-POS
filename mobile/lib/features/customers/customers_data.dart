import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';

class CustomerModel {
  const CustomerModel({
    required this.id,
    required this.name,
    this.phone,
    this.whatsappPhone,
    required this.whatsappOptIn,
    this.whatsappOptInSource,
    required this.isActive,
    required this.remainingDebt,
  });

  final String id;
  final String name;
  final String? phone;
  final String? whatsappPhone;
  final bool whatsappOptIn;
  final String? whatsappOptInSource;
  final bool isActive;
  final int remainingDebt;

  factory CustomerModel.fromJson(Map<String, dynamic> json) => CustomerModel(
        id: json['id'] as String,
        name: json['name'] as String,
        phone: json['phone'] as String?,
        whatsappPhone: json['whatsapp_phone'] as String?,
        whatsappOptIn: (json['whatsapp_opt_in'] as bool?) ?? false,
        whatsappOptInSource: json['whatsapp_opt_in_source'] as String?,
        isActive: (json['is_active'] as bool?) ?? true,
        remainingDebt: (json['remaining_debt'] as num?)?.toInt() ?? 0,
      );
}

class CustomersRepository {
  CustomersRepository(this._client);
  final DioClient _client;

  Future<List<CustomerModel>> listCustomers({
    String? search,
    bool? isActive,
  }) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/customers',
        queryParameters: {
          if (search != null && search.trim().isNotEmpty) 'search': search.trim(),
          if (isActive != null) 'is_active': isActive,
          'per_page': 100,
        },
      );
      final list = res.data!['data'] as List<dynamic>;
      return list
          .map((e) => CustomerModel.fromJson(e as Map<String, dynamic>))
          .toList();
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<CustomerModel> createCustomer({
    required String name,
    String? phone,
    String? whatsappPhone,
    bool whatsappOptIn = false,
    String? optInSource,
  }) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/customers',
        data: {
          'name': name,
          'phone': phone,
          'whatsapp_phone': whatsappPhone,
          'whatsapp_opt_in': whatsappOptIn,
          'whatsapp_opt_in_source': optInSource,
        },
      );
      return CustomerModel.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<CustomerModel> updateCustomer(
    String id, {
    String? name,
    String? phone,
    String? whatsappPhone,
    bool? whatsappOptIn,
    String? optInSource,
    bool? isActive,
  }) async {
    try {
      final res = await _client.raw.patch<Map<String, dynamic>>(
        '/customers/$id',
        data: {
          if (name != null) 'name': name,
          if (phone != null) 'phone': phone,
          if (whatsappPhone != null) 'whatsapp_phone': whatsappPhone,
          if (whatsappOptIn != null) 'whatsapp_opt_in': whatsappOptIn,
          if (optInSource != null) 'whatsapp_opt_in_source': optInSource,
          if (isActive != null) 'is_active': isActive,
        },
      );
      return CustomerModel.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<String> deleteCustomer(String id) async {
    try {
      final res =
          await _client.raw.delete<Map<String, dynamic>>('/customers/$id');
      return (res.data?['message'] as String?) ?? 'Pelanggan berhasil dihapus';
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }
}

final customersRepositoryProvider = Provider<CustomersRepository>((ref) {
  return CustomersRepository(ref.watch(dioClientProvider));
});

/// Active customers only (used by POS checkout dropdown).
final customersListProvider =
    FutureProvider.family<List<CustomerModel>, String?>((ref, search) {
  return ref
      .watch(customersRepositoryProvider)
      .listCustomers(search: search, isActive: true);
});

/// Filtered customers list (used by Pelanggan management screen).
final customersFilteredListProvider = FutureProvider.family<
    List<CustomerModel>, ({String? search, bool? isActive})>((ref, filter) {
  return ref.watch(customersRepositoryProvider).listCustomers(
        search: filter.search,
        isActive: filter.isActive,
      );
});
