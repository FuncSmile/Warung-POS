import 'package:url_launcher/url_launcher.dart';

/// Opens WhatsApp Click-to-Chat URL per PRD Section 11.1.
/// Note: Opening WhatsApp does NOT mean the message was sent.
class WhatsAppLauncher {
  WhatsAppLauncher._();

  static Uri buildClickToChatUri({
    required String e164Phone,
    required String message,
  }) {
    final digits = e164Phone.replaceAll(RegExp(r'[^0-9]'), '');
    return Uri.https('api.whatsapp.com', '/send/', {
      'phone': digits,
      'text': message,
      'type': 'phone_number',
      'app_absent': '0',
    });
  }

  static Future<bool> launchUrlString(String url) async {
    final uri = Uri.tryParse(url);
    if (uri == null) return false;
    return launchUrl(uri, mode: LaunchMode.externalApplication);
  }

  static Future<bool> launchClickToChat({
    required String phone,
    required String message,
  }) async {
    final uri = buildClickToChatUri(e164Phone: phone, message: message);
    return launchUrl(uri, mode: LaunchMode.externalApplication);
  }
}
