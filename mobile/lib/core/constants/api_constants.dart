import 'package:flutter/foundation.dart';

class ApiConstants {
  ApiConstants._();

  /// Optional build/run time override:
  /// `--dart-define=API_BASE_URL=https://api.domain-anda.com/api/v1`
  static const String _envBaseUrl = String.fromEnvironment(
    'API_BASE_URL',
    defaultValue: '',
  );

  /// Backend ngrok URL used automatically for Android APK builds.
  static const String _defaultAndroidBaseUrl =
      'https://selection-polyester-negligent.ngrok-free.dev/api/v1';
  static const int _defaultPort = 8080;

  static String get baseUrl {
    if (_envBaseUrl.isNotEmpty) {
      return _envBaseUrl;
    }
    if (kIsWeb) {
      return 'http://localhost:$_defaultPort/api/v1';
    }
    if (defaultTargetPlatform == TargetPlatform.android) {
      return _defaultAndroidBaseUrl;
    }
    return 'http://127.0.0.1:$_defaultPort/api/v1';
  }

  static String get serverOrigin {
    final uri = Uri.parse(baseUrl);
    return '${uri.scheme}://${uri.authority}';
  }

  static String resolveMediaUrl(String? path) {
    if (path == null || path.isEmpty) return '';
    if (path.startsWith('http://') || path.startsWith('https://')) {
      return path;
    }
    if (path.startsWith('/')) {
      return '$serverOrigin$path';
    }
    return '$serverOrigin/$path';
  }
}
