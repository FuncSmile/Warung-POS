import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../features/customers/customers_data.dart';
import '../../features/debts/debts_data.dart';
import '../../features/products/products_data.dart';
import '../../features/reports/reports_data.dart';
import '../../features/transactions/transactions_data.dart';

/// Invalidates all cached tenant-scoped providers so fresh data is fetched
/// from the backend (used on app resume and account switch).
void invalidateAllTenantData(WidgetRef ref) {
  ref.invalidate(dashboardSummaryProvider);
  ref.invalidate(categoriesProvider);
  ref.invalidate(productsListProvider);
  ref.invalidate(customersListProvider);
  ref.invalidate(customersFilteredListProvider);
  ref.invalidate(debtSummaryProvider);
  ref.invalidate(debtsListProvider);
  ref.invalidate(customerDebtDetailProvider);
  ref.invalidate(transactionsListProvider);
  ref.invalidate(transactionDetailProvider);
}

/// Refreshes the providers belonging to a specific bottom-nav tab branch.
void invalidateTabData(WidgetRef ref, int branchIndex) {
  switch (branchIndex) {
    case 0: // Dashboard
      ref.invalidate(dashboardSummaryProvider);
    case 1: // POS
      ref.invalidate(productsListProvider);
      ref.invalidate(categoriesProvider);
      ref.invalidate(customersListProvider);
    case 2: // Utang
      ref.invalidate(debtSummaryProvider);
      ref.invalidate(debtsListProvider);
      ref.invalidate(customerDebtDetailProvider);
    case 3: // Riwayat
      ref.invalidate(transactionsListProvider);
      ref.invalidate(transactionDetailProvider);
    case 4: // Produk
      ref.invalidate(productsListProvider);
      ref.invalidate(categoriesProvider);
  }
}
