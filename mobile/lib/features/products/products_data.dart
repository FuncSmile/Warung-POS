import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:dio/dio.dart';

import '../../core/network/dio_client.dart';

class CategoryModel {
  const CategoryModel({required this.id, required this.name});
  final String id;
  final String name;

  factory CategoryModel.fromJson(Map<String, dynamic> json) => CategoryModel(
        id: json['id'] as String,
        name: json['name'] as String,
      );
}

class ProductModel {
  const ProductModel({
    required this.id,
    this.categoryId,
    this.categoryName,
    required this.name,
    required this.sellingPrice,
    this.costPrice,
    this.stock,
    this.imageUrl,
    required this.isActive,
  });

  final String id;
  final String? categoryId;
  final String? categoryName;
  final String name;
  final int sellingPrice;
  final int? costPrice;
  final int? stock;
  final String? imageUrl;
  final bool isActive;

  factory ProductModel.fromJson(Map<String, dynamic> json) => ProductModel(
        id: json['id'] as String,
        categoryId: json['category_id'] as String?,
        categoryName: json['category_name'] as String?,
        name: json['name'] as String,
        sellingPrice: (json['selling_price'] as num).toInt(),
        costPrice: (json['cost_price'] as num?)?.toInt(),
        stock: (json['stock'] as num?)?.toInt(),
        imageUrl: json['image_url'] as String?,
        isActive: (json['is_active'] as bool?) ?? true,
      );
}

class ProductsRepository {
  ProductsRepository(this._client);
  final DioClient _client;

  Future<List<CategoryModel>> listCategories() async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>('/categories');
      final list = (res.data!['data'] as List<dynamic>);
      return list
          .map((e) => CategoryModel.fromJson(e as Map<String, dynamic>))
          .toList();
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<CategoryModel> createCategory(String name) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/categories',
        data: {'name': name},
      );
      return CategoryModel.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<List<ProductModel>> listProducts({
    String? search,
    String? categoryId,
    bool? isActive,
  }) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>(
        '/products',
        queryParameters: {
          if (search != null && search.trim().isNotEmpty) 'search': search.trim(),
          if (categoryId != null) 'category_id': categoryId,
          if (isActive != null) 'is_active': isActive,
          'per_page': 100,
        },
      );
      final list = res.data!['data'] as List<dynamic>;
      return list
          .map((e) => ProductModel.fromJson(e as Map<String, dynamic>))
          .toList();
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<ProductModel> getProduct(String id) async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>('/products/$id');
      return ProductModel.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<String> uploadProductImage(String filePath) async {
    try {
      final form = FormData.fromMap({
        'file': await MultipartFile.fromFile(filePath),
      });
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/uploads/products',
        data: form,
      );
      final data = res.data!['data'] as Map<String, dynamic>;
      return data['image_url'] as String;
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<ProductModel> createProduct({
    required String name,
    String? categoryId,
    required int sellingPrice,
    int? costPrice,
    int? stock,
    String? imageUrl,
  }) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/products',
        data: {
          'name': name,
          'category_id': categoryId,
          'selling_price': sellingPrice,
          'cost_price': costPrice,
          'stock': stock,
          'image_url': imageUrl,
        },
      );
      return ProductModel.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<ProductModel> updateProduct(
    String id, {
    String? name,
    String? categoryId,
    bool updateCategory = false,
    int? sellingPrice,
    int? costPrice,
    bool updateCostPrice = false,
    int? stock,
    bool updateStock = false,
    String? imageUrl,
    bool? isActive,
  }) async {
    try {
      final res = await _client.raw.patch<Map<String, dynamic>>(
        '/products/$id',
        data: {
          if (name != null) 'name': name,
          if (updateCategory) 'category_id': categoryId,
          if (sellingPrice != null) 'selling_price': sellingPrice,
          if (updateCostPrice) 'cost_price': costPrice,
          if (updateStock) 'stock': stock,
          if (imageUrl != null) 'image_url': imageUrl,
          if (isActive != null) 'is_active': isActive,
        },
      );
      return ProductModel.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<ProductModel> archiveProduct(String id) async {
    try {
      final res = await _client.raw.delete<Map<String, dynamic>>('/products/$id');
      return ProductModel.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }
}

final productsRepositoryProvider = Provider<ProductsRepository>((ref) {
  return ProductsRepository(ref.watch(dioClientProvider));
});

final categoriesProvider = FutureProvider<List<CategoryModel>>((ref) {
  return ref.watch(productsRepositoryProvider).listCategories();
});

final productsListProvider =
    FutureProvider.family<List<ProductModel>, ({String? search, String? categoryId, bool? isActive})>(
        (ref, filter) {
  return ref.watch(productsRepositoryProvider).listProducts(
        search: filter.search,
        categoryId: filter.categoryId,
        isActive: filter.isActive,
      );
});
