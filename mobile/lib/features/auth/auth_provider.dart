import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';
import '../../core/storage/secure_storage.dart';
import 'auth_models.dart';

class AuthRepository {
  AuthRepository(this._client, this._storage);

  final DioClient _client;
  final SecureTokenStorage _storage;

  Future<UserProfile> register({
    required String name,
    required String shopName,
    required String email,
    required String password,
  }) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/auth/register',
        data: {
          'name': name,
          'shop_name': shopName,
          'email': email,
          'password': password,
        },
      );
      final data = res.data!['data'] as Map<String, dynamic>;
      final tokens = data['tokens'] as Map<String, dynamic>;
      await _storage.saveTokens(
        accessToken: tokens['access_token'] as String,
        refreshToken: tokens['refresh_token'] as String,
      );
      return UserProfile.fromJson(data['user'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<UserProfile> login({
    required String email,
    required String password,
  }) async {
    try {
      final res = await _client.raw.post<Map<String, dynamic>>(
        '/auth/login',
        data: {'email': email, 'password': password},
      );
      final data = res.data!['data'] as Map<String, dynamic>;
      final tokens = data['tokens'] as Map<String, dynamic>;
      await _storage.saveTokens(
        accessToken: tokens['access_token'] as String,
        refreshToken: tokens['refresh_token'] as String,
      );
      return UserProfile.fromJson(data['user'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<UserProfile?> restoreSession() async {
    final token = await _storage.getAccessToken();
    final refresh = await _storage.getRefreshToken();
    if ((token == null || token.isEmpty) && (refresh == null || refresh.isEmpty)) {
      return null;
    }
    try {
      return await getMe();
    } catch (_) {
      await _storage.clearTokens();
      return null;
    }
  }

  Future<UserProfile> getMe() async {
    try {
      final res = await _client.raw.get<Map<String, dynamic>>('/auth/me');
      return UserProfile.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<UserProfile> updateProfile({
    String? name,
    String? shopName,
    String? shopPhone,
    String? shopAddress,
  }) async {
    try {
      final res = await _client.raw.patch<Map<String, dynamic>>(
        '/auth/me',
        data: {
          if (name != null) 'name': name,
          if (shopName != null) 'shop_name': shopName,
          if (shopPhone != null) 'shop_phone': shopPhone,
          if (shopAddress != null) 'shop_address': shopAddress,
        },
      );
      return UserProfile.fromJson(res.data!['data'] as Map<String, dynamic>);
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<void> changePassword({
    required String currentPassword,
    required String newPassword,
  }) async {
    try {
      await _client.raw.put<Map<String, dynamic>>(
        '/auth/password',
        data: {
          'current_password': currentPassword,
          'new_password': newPassword,
        },
      );
    } catch (e) {
      throw DioClient.mapError(e);
    }
  }

  Future<void> logout() async {
    try {
      final refresh = await _storage.getRefreshToken();
      await _client.raw.post<Map<String, dynamic>>(
        '/auth/logout',
        data: {'refresh_token': refresh},
      );
    } catch (_) {
      // Clear local session regardless of network state.
    } finally {
      await _storage.clearTokens();
    }
  }
}

final authRepositoryProvider = Provider<AuthRepository>((ref) {
  return AuthRepository(
    ref.watch(dioClientProvider),
    ref.watch(secureStorageProvider),
  );
});

class AuthNotifier extends StateNotifier<AuthState> {
  AuthNotifier(this._repo, DioClient client) : super(const AuthState()) {
    client.onUnauthorized = () {
      state = state.copyWith(isInitialized: true, isLoading: false, clearUser: true);
    };
  }

  final AuthRepository _repo;

  Future<void> init() async {
    final user = await _repo.restoreSession();
    state = AuthState(isInitialized: true, user: user);
  }

  Future<bool> login(String email, String password) async {
    state = state.copyWith(isLoading: true, clearError: true);
    try {
      final user = await _repo.login(email: email, password: password);
      state = AuthState(isInitialized: true, user: user);
      return true;
    } catch (e) {
      state = state.copyWith(isLoading: false, errorMessage: e.toString());
      return false;
    }
  }

  Future<bool> register({
    required String name,
    required String shopName,
    required String email,
    required String password,
  }) async {
    state = state.copyWith(isLoading: true, clearError: true);
    try {
      final user = await _repo.register(
        name: name,
        shopName: shopName,
        email: email,
        password: password,
      );
      state = AuthState(isInitialized: true, user: user);
      return true;
    } catch (e) {
      state = state.copyWith(isLoading: false, errorMessage: e.toString());
      return false;
    }
  }

  Future<void> refreshProfile() async {
    try {
      final user = await _repo.getMe();
      state = state.copyWith(user: user);
    } catch (_) {}
  }

  Future<bool> updateProfile({
    String? name,
    String? shopName,
    String? shopPhone,
    String? shopAddress,
  }) async {
    state = state.copyWith(isLoading: true, clearError: true);
    try {
      final user = await _repo.updateProfile(
        name: name,
        shopName: shopName,
        shopPhone: shopPhone,
        shopAddress: shopAddress,
      );
      state = state.copyWith(isLoading: false, user: user);
      return true;
    } catch (e) {
      state = state.copyWith(isLoading: false, errorMessage: e.toString());
      return false;
    }
  }

  Future<void> logout() async {
    await _repo.logout();
    state = const AuthState(isInitialized: true);
  }
}

final authProvider = StateNotifierProvider<AuthNotifier, AuthState>((ref) {
  final notifier = AuthNotifier(
    ref.watch(authRepositoryProvider),
    ref.watch(dioClientProvider),
  );
  notifier.init();
  return notifier;
});
