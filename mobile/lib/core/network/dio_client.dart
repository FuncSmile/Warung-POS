import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../constants/api_constants.dart';
import '../errors/app_exception.dart';
import '../storage/secure_storage.dart';

final secureStorageProvider = Provider<SecureTokenStorage>((ref) {
  return SecureTokenStorage();
});

final dioClientProvider = Provider<DioClient>((ref) {
  final storage = ref.watch(secureStorageProvider);
  return DioClient(storage: storage);
});

class DioClient {
  DioClient({
    required SecureTokenStorage storage,
    String? baseUrl,
    this.onUnauthorized,
  }) : _storage = storage {
    final resolvedBaseUrl = baseUrl ?? ApiConstants.baseUrl;
    final defaultHeaders = <String, dynamic>{
      'Content-Type': 'application/json',
      if (resolvedBaseUrl.contains('ngrok'))
        'ngrok-skip-browser-warning': 'true',
    };
    _dio = Dio(
      BaseOptions(
        baseUrl: resolvedBaseUrl,
        connectTimeout: const Duration(seconds: 15),
        receiveTimeout: const Duration(seconds: 20),
        sendTimeout: const Duration(seconds: 20),
        headers: defaultHeaders,
      ),
    );
    _refreshDio = Dio(
      BaseOptions(
        baseUrl: resolvedBaseUrl,
        connectTimeout: const Duration(seconds: 15),
        receiveTimeout: const Duration(seconds: 15),
        headers: defaultHeaders,
      ),
    );

    _dio.interceptors.add(
      InterceptorsWrapper(
        onRequest: (options, handler) async {
          final isAuthPublic = options.path.contains('/auth/login') ||
              options.path.contains('/auth/register') ||
              options.path.contains('/auth/refresh');
          if (!isAuthPublic) {
            final token = await _storage.getAccessToken();
            if (token != null && token.isNotEmpty) {
              options.headers['Authorization'] = 'Bearer $token';
            }
          }
          handler.next(options);
        },
        onError: (error, handler) async {
          final req = error.requestOptions;
          final status = error.response?.statusCode;
          final alreadyRetried = req.extra['_retried'] == true;
          final isAuthEndpoint = req.path.contains('/auth/login') ||
              req.path.contains('/auth/register') ||
              req.path.contains('/auth/refresh');

          if (status == 401 && !alreadyRetried && !isAuthEndpoint) {
            final refreshed = await _tryRefreshToken();
            if (refreshed) {
              final newAccess = await _storage.getAccessToken();
              req.extra['_retried'] = true;
              req.headers['Authorization'] = 'Bearer $newAccess';
              try {
                final response = await _dio.fetch<dynamic>(req);
                return handler.resolve(response);
              } on DioException catch (retryErr) {
                return handler.next(retryErr);
              }
            } else {
              await _storage.clearTokens();
              onUnauthorized?.call();
            }
          }
          handler.next(error);
        },
      ),
    );
  }

  final SecureTokenStorage _storage;
  void Function()? onUnauthorized;
  late final Dio _dio;
  late final Dio _refreshDio;
  Completer<bool>? _refreshCompleter;

  Dio get raw => _dio;

  Future<bool> _tryRefreshToken() async {
    if (_refreshCompleter != null) {
      return _refreshCompleter!.future;
    }
    final completer = Completer<bool>();
    _refreshCompleter = completer;

    try {
      final refreshToken = await _storage.getRefreshToken();
      if (refreshToken == null || refreshToken.isEmpty) {
        completer.complete(false);
        return false;
      }

      final response = await _refreshDio.post<Map<String, dynamic>>(
        '/auth/refresh',
        data: {'refresh_token': refreshToken},
      );
      final data = response.data?['data'] as Map<String, dynamic>?;
      final newAccess = data?['access_token'] as String?;
      final newRefresh = data?['refresh_token'] as String?;
      if (newAccess == null || newRefresh == null) {
        completer.complete(false);
        return false;
      }
      await _storage.saveTokens(
        accessToken: newAccess,
        refreshToken: newRefresh,
      );
      completer.complete(true);
      return true;
    } catch (_) {
      completer.complete(false);
      return false;
    } finally {
      _refreshCompleter = null;
    }
  }

  static AppException mapError(Object error) {
    if (error is AppException) return error;
    if (error is DioException) {
      final res = error.response;
      if (res != null && res.data is Map<String, dynamic>) {
        final map = res.data as Map<String, dynamic>;
        final msg = (map['message'] as String?) ?? 'Terjadi kesalahan pada server';
        final errMap = map['error'] as Map<String, dynamic>?;
        final code = (errMap?['code'] as String?) ?? 'HTTP_${res.statusCode}';
        return AppException(
          message: msg,
          code: code,
          statusCode: res.statusCode,
        );
      }
      if (error.type == DioExceptionType.connectionTimeout ||
          error.type == DioExceptionType.receiveTimeout ||
          error.type == DioExceptionType.sendTimeout) {
        return const AppException(
          message: 'Koneksi ke server melebihi batas waktu. Silakan coba lagi.',
          code: 'TIMEOUT',
        );
      }
      if (error.type == DioExceptionType.connectionError) {
        return const AppException(
          message: 'Tidak dapat terhubung ke server. Periksa koneksi internet Anda.',
          code: 'NETWORK_ERROR',
        );
      }
      return const AppException(
        message: 'Terjadi gangguan jaringan. Silakan coba lagi.',
        code: 'NETWORK_ERROR',
      );
    }
    return const AppException(message: 'Terjadi kesalahan yang tidak diketahui');
  }
}
