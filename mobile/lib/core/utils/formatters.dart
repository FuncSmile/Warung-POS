class Formatters {
  Formatters._();

  static const _bulanIndo = [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
  ];

  /// Formats integer rupiah amount as `Rp12.000` (no decimals).
  static String rupiah(int amount) {
    final isNeg = amount < 0;
    final digits = amount.abs().toString();
    final buf = StringBuffer();
    for (var i = 0; i < digits.length; i++) {
      final posFromEnd = digits.length - i;
      buf.write(digits[i]);
      if (posFromEnd > 1 && posFromEnd % 3 == 1) {
        buf.write('.');
      }
    }
    return '${isNeg ? '-' : ''}Rp$buf';
  }

  /// Formats date in Indonesian style: `24 Desember 2026`.
  static String tanggal(DateTime dateTime) {
    final local = dateTime.toUtc().add(const Duration(hours: 7));
    return '${local.day} ${_bulanIndo[local.month - 1]} ${local.year}';
  }

  /// Formats date and time in Asia/Jakarta (WIB).
  static String tanggalWaktu(DateTime dateTime) {
    final wib = dateTime.toUtc().add(const Duration(hours: 7));
    final hh = wib.hour.toString().padLeft(2, '0');
    final mm = wib.minute.toString().padLeft(2, '0');
    return '${tanggal(dateTime)}, $hh:$mm WIB';
  }

  /// Formats countdown duration as `01j 15m 20d` or `Segera diproses`.
  static String countdown(Duration remaining) {
    if (remaining.isNegative || remaining.inSeconds <= 0) {
      return 'Jatuh tempo';
    }
    final hours = remaining.inHours;
    final minutes = remaining.inMinutes.remainder(60);
    final seconds = remaining.inSeconds.remainder(60);
    if (hours > 0) {
      return '${hours}j ${minutes}m ${seconds}d';
    }
    if (minutes > 0) {
      return '${minutes}m ${seconds}d';
    }
    return '${seconds}d';
  }

  /// Formats ISO date string (`YYYY-MM-DD`) for query parameters.
  static String isoDate(DateTime dt) {
    final y = dt.year.toString().padLeft(4, '0');
    final m = dt.month.toString().padLeft(2, '0');
    final d = dt.day.toString().padLeft(2, '0');
    return '$y-$m-$d';
  }
}
