class ShopModel {
  const ShopModel({
    required this.id,
    required this.name,
    this.phone,
    this.address,
    required this.timezone,
  });

  final String id;
  final String name;
  final String? phone;
  final String? address;
  final String timezone;

  factory ShopModel.fromJson(Map<String, dynamic> json) => ShopModel(
        id: json['id'] as String,
        name: json['name'] as String,
        phone: json['phone'] as String?,
        address: json['address'] as String?,
        timezone: (json['timezone'] as String?) ?? 'Asia/Jakarta',
      );
}

class UserProfile {
  const UserProfile({
    required this.id,
    required this.name,
    required this.email,
    required this.shop,
  });

  final String id;
  final String name;
  final String email;
  final ShopModel shop;

  factory UserProfile.fromJson(Map<String, dynamic> json) => UserProfile(
        id: json['id'] as String,
        name: json['name'] as String,
        email: json['email'] as String,
        shop: ShopModel.fromJson(json['shop'] as Map<String, dynamic>),
      );
}

class AuthState {
  const AuthState({
    this.isInitialized = false,
    this.isLoading = false,
    this.user,
    this.errorMessage,
  });

  final bool isInitialized;
  final bool isLoading;
  final UserProfile? user;
  final String? errorMessage;

  bool get isAuthenticated => user != null;

  AuthState copyWith({
    bool? isInitialized,
    bool? isLoading,
    UserProfile? user,
    bool clearUser = false,
    String? errorMessage,
    bool clearError = false,
  }) =>
      AuthState(
        isInitialized: isInitialized ?? this.isInitialized,
        isLoading: isLoading ?? this.isLoading,
        user: clearUser ? null : (user ?? this.user),
        errorMessage: clearError ? null : (errorMessage ?? this.errorMessage),
      );
}
