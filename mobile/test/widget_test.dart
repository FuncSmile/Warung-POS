import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:warungpos/core/network/dio_client.dart';
import 'package:warungpos/core/storage/secure_storage.dart';
import 'package:warungpos/core/utils/data_sync.dart';
import 'package:warungpos/core/utils/formatters.dart';
import 'package:warungpos/core/widgets/common_widgets.dart';
import 'package:warungpos/features/app_update/app_update.dart';
import 'package:warungpos/features/auth/auth_models.dart';
import 'package:warungpos/features/auth/auth_provider.dart';
import 'package:warungpos/features/auth/login_screen.dart';
import 'package:warungpos/features/auth/register_screen.dart';
import 'package:warungpos/features/customers/customers_data.dart';
import 'package:warungpos/features/customers/customers_screens.dart';
import 'package:warungpos/features/debts/debt_transaction_detail_screen.dart';
import 'package:warungpos/features/debts/debts_data.dart';
import 'package:warungpos/features/debts/debts_screens.dart';
import 'package:warungpos/features/pos/pos_provider.dart';
import 'package:warungpos/features/products/products_data.dart';
import 'package:warungpos/features/products/products_screens.dart';
import 'package:warungpos/features/reminders/reminders_screens.dart';
import 'package:warungpos/features/transactions/transactions_data.dart';
import 'package:warungpos/features/whatsapp/whatsapp_launcher.dart';

class MockAuthRepo extends Mock implements AuthRepository {}
class MockTransactionsRepo extends Mock implements TransactionsRepository {}
class MockProductsRepo extends Mock implements ProductsRepository {}
class MockStorage extends Mock implements SecureTokenStorage {}

void main() {
  group('Formatters & WhatsApp URL', () {
    test('formats Rupiah and Indonesian date per PRD Section 14.6', () {
      expect(Formatters.rupiah(12000), 'Rp12.000');
      expect(Formatters.rupiah(1500000), 'Rp1.500.000');
      expect(Formatters.tanggal(DateTime.utc(2026, 12, 24, 5)), '24 Desember 2026');
    });

    test('builds exact Click-to-Chat URL', () {
      final uri = WhatsAppLauncher.buildClickToChatUri(
        e164Phone: '+6281234567890',
        message: 'Halo Budi',
      );
      expect(uri.host, 'api.whatsapp.com');
      expect(uri.queryParameters['phone'], '6281234567890');
      expect(uri.queryParameters['type'], 'phone_number');
      expect(uri.queryParameters['app_absent'], '0');
    });
  });

  group('Auth & Forms Widget Tests', () {
    testWidgets('Login form validates empty email and password', (tester) async {
      final mockRepo = MockAuthRepo();
      when(() => mockRepo.restoreSession()).thenAnswer((_) async => null);
      final mockStorage = MockStorage();

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            authRepositoryProvider.overrideWithValue(mockRepo),
            secureStorageProvider.overrideWithValue(mockStorage),
          ],
          child: const MaterialApp(home: LoginScreen()),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('login_submit_button')));
      await tester.pump();
      expect(find.text('Email wajib diisi'), findsOneWidget);
      expect(find.text('Password wajib diisi'), findsOneWidget);
    });

    testWidgets('Register form enforces password policy', (tester) async {
      final mockRepo = MockAuthRepo();
      when(() => mockRepo.restoreSession()).thenAnswer((_) async => null);
      final mockStorage = MockStorage();

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            authRepositoryProvider.overrideWithValue(mockRepo),
            secureStorageProvider.overrideWithValue(mockStorage),
          ],
          child: const MaterialApp(home: RegisterScreen()),
        ),
      );
      await tester.pumpAndSettle();
      await tester.enterText(find.byKey(const Key('register_name_field')), 'Budi');
      await tester.enterText(find.byKey(const Key('register_shop_field')), 'Warkop');
      await tester.enterText(find.byKey(const Key('register_email_field')), 'budi@warkop.id');
      await tester.enterText(find.byKey(const Key('register_password_field')), 'short');
      await tester.tap(find.byKey(const Key('register_submit_button')));
      await tester.pump();
      expect(find.text('Password minimal 8 karakter'), findsOneWidget);
    });

    testWidgets('Product form validates name and selling price', (tester) async {
      final mockProdRepo = MockProductsRepo();
      when(() => mockProdRepo.listCategories()).thenAnswer((_) async => []);

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            productsRepositoryProvider.overrideWithValue(mockProdRepo),
          ],
          child: const MaterialApp(home: ProductFormScreen()),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const Key('product_submit_button')));
      await tester.pump();
      expect(find.text('Nama produk wajib diisi'), findsOneWidget);
      expect(find.text('Masukkan harga jual yang valid'), findsOneWidget);
    });
  });

  group('POS Cart & Transaction Submission', () {
    test('cart adds, updates qty, requires customer for CREDIT, and keeps idempotency key on error', () async {
      final mockTxRepo = MockTransactionsRepo();
      final notifier = PosCartNotifier(mockTxRepo);
      const p = ProductModel(
        id: 'p1',
        name: 'Kopi Susu',
        sellingPrice: 12000,
        isActive: true,
      );

      notifier.addProduct(p);
      notifier.addProduct(p);
      expect(notifier.state.totalItemCount, 2);
      expect(notifier.state.previewTotal, 24000);

      notifier.setTransactionType('CREDIT');
      final creditRes = await notifier.submit();
      expect(creditRes, isNull);
      expect(notifier.state.errorMessage, contains('pelanggan'));

      notifier.setTransactionType('CASH');
      final keyBefore = notifier.state.idempotencyKey;
      when(
        () => mockTxRepo.createTransaction(
          idempotencyKey: any(named: 'idempotencyKey'),
          customerId: any(named: 'customerId'),
          transactionType: any(named: 'transactionType'),
          items: any(named: 'items'),
          initialPayment: any(named: 'initialPayment'),
          paymentMethod: any(named: 'paymentMethod'),
          notes: any(named: 'notes'),
        ),
      ).thenThrow(Exception('Timeout'));

      final failed = await notifier.submit();
      expect(failed, isNull);
      expect(notifier.state.idempotencyKey, keyBefore);

      // Same initialPayment preserves idempotency key; changing or clearing rotates it
      notifier.setInitialPayment(24000);
      final keyAfterSet = notifier.state.idempotencyKey;
      expect(keyAfterSet, isNot(equals(keyBefore)));
      notifier.setInitialPayment(24000);
      expect(notifier.state.idempotencyKey, keyAfterSet);
      notifier.setInitialPayment(null);
      expect(notifier.state.initialPayment, isNull);
      expect(notifier.state.idempotencyKey, isNot(equals(keyAfterSet)));
    });
  });

  group('Debt Detail, Reminder Countdown, Dialog & Error State', () {
    test('TransactionSummaryModel parses ordered items from debt detail JSON', () {
      final tx = TransactionSummaryModel.fromJson({
        'id': 't1',
        'transaction_number': 'TRX-20261228-5E4A6783BF',
        'transaction_type': 'CREDIT',
        'total_amount': 108000,
        'total_paid': 50000,
        'remaining_debt': 58000,
        'payment_status': 'PARTIAL',
        'transaction_status': 'ACTIVE',
        'created_at': '2026-12-28T10:00:00Z',
        'items': [
          {
            'id': 'i1',
            'product_id': 'p1',
            'product_name': 'Kopi Susu',
            'quantity': 3,
            'unit_price': 18000,
            'subtotal': 54000,
          },
          {
            'id': 'i2',
            'product_id': 'p2',
            'product_name': 'Roti Bakar',
            'quantity': 3,
            'unit_price': 18000,
            'subtotal': 54000,
          },
        ],
      });

      expect(tx.items, hasLength(2));
      expect(tx.items.first.productName, 'Kopi Susu');
      expect(tx.items.first.quantity, 3);
      expect(tx.items.first.subtotal, 54000);
      expect(
        TransactionSummaryModel.fromJson({
          'id': 't2',
          'transaction_number': 'TRX-002',
          'transaction_type': 'CREDIT',
          'total_amount': 10000,
          'total_paid': 0,
          'remaining_debt': 10000,
          'payment_status': 'UNPAID',
          'transaction_status': 'ACTIVE',
          'created_at': '2026-12-28T10:00:00Z',
        }).items,
        isEmpty,
      );
    });

    testWidgets('Debt detail list stays compact and navigates to transaction detail',
        (tester) async {
      final detail = CustomerDebtDetailModel(
        customerId: 'c1',
        customerName: 'Andi',
        whatsappPhone: '+6281234567890',
        whatsappOptIn: true,
        totalDebt: 50000,
        totalPaid: 20000,
        remainingDebt: 30000,
        reminderMessage: 'Halo Andi',
        clickToChatUrl: 'https://api.whatsapp.com/send/?phone=6281234567890',
        transactions: [
          TransactionSummaryModel(
            id: 't1',
            transactionNumber: 'TRX-001',
            transactionType: 'CREDIT',
            totalAmount: 50000,
            totalPaid: 20000,
            remainingDebt: 30000,
            paymentStatus: 'PARTIAL',
            transactionStatus: 'ACTIVE',
            createdAt: DateTime.utc(2026, 12, 24),
            items: const [
              TransactionItemModel(
                id: 'i1',
                productName: 'Kopi Susu',
                quantity: 3,
                unitPrice: 10000,
                subtotal: 30000,
              ),
              TransactionItemModel(
                id: 'i2',
                productName: 'Roti Bakar',
                quantity: 1,
                unitPrice: 20000,
                subtotal: 20000,
              ),
            ],
          ),
        ],
        paymentHistory: const [],
      );

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            customerDebtDetailProvider('c1').overrideWith((_) async => detail),
          ],
          child: const MaterialApp(home: CustomerDebtDetailScreen(customerId: 'c1')),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.text('Andi'), findsOneWidget);
      expect(find.text('TRX-001'), findsOneWidget);
      expect(find.textContaining('Total Rp50.000'), findsOneWidget);
      expect(find.text('Rincian Pesanan (2)'), findsNothing);
      expect(find.text('Kopi Susu'), findsNothing);
      expect(find.text('Bayar Utang'), findsNothing);
      expect(find.byIcon(Icons.chevron_right_rounded), findsOneWidget);
    });

    testWidgets('Unpaid debt transaction detail shows items expanded and pay button',
        (tester) async {
      final detail = CustomerDebtDetailModel(
        customerId: 'c1',
        customerName: 'Andi',
        whatsappPhone: '+6281234567890',
        whatsappOptIn: true,
        totalDebt: 50000,
        totalPaid: 20000,
        remainingDebt: 30000,
        reminderMessage: 'Halo Andi',
        clickToChatUrl: 'https://api.whatsapp.com/send/?phone=6281234567890',
        transactions: [
          TransactionSummaryModel(
            id: 't1',
            transactionNumber: 'TRX-001',
            transactionType: 'CREDIT',
            totalAmount: 50000,
            totalPaid: 20000,
            remainingDebt: 30000,
            paymentStatus: 'PARTIAL',
            transactionStatus: 'ACTIVE',
            createdAt: DateTime.utc(2026, 12, 24),
            items: const [
              TransactionItemModel(
                id: 'i1',
                productName: 'Kopi Susu',
                quantity: 3,
                unitPrice: 10000,
                subtotal: 30000,
              ),
              TransactionItemModel(
                id: 'i2',
                productName: 'Roti Bakar',
                quantity: 1,
                unitPrice: 20000,
                subtotal: 20000,
              ),
            ],
          ),
        ],
        paymentHistory: const [],
      );

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            customerDebtDetailProvider('c1').overrideWith((_) async => detail),
          ],
          child: const MaterialApp(
            home: DebtTransactionDetailScreen(
              customerId: 'c1',
              transactionId: 't1',
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.text('Andi'), findsOneWidget);
      expect(find.text('TRX-001'), findsOneWidget);
      expect(find.text('Bayar Utang'), findsOneWidget);
      expect(find.text('Rincian Pesanan (2)'), findsOneWidget);
      expect(find.text('Sembunyikan'), findsOneWidget);
      expect(find.text('Kopi Susu'), findsOneWidget);
      expect(find.text('3 × Rp10.000'), findsOneWidget);
      expect(find.text('Roti Bakar'), findsOneWidget);
      expect(find.text('1 × Rp20.000'), findsOneWidget);
    });

    testWidgets('Paid debt transaction keeps items available via show/hide toggle',
        (tester) async {
      final detail = CustomerDebtDetailModel(
        customerId: 'c1',
        customerName: 'Andi',
        whatsappPhone: '+6281234567890',
        whatsappOptIn: true,
        totalDebt: 50000,
        totalPaid: 50000,
        remainingDebt: 0,
        reminderMessage: 'Halo Andi',
        transactions: [
          TransactionSummaryModel(
            id: 't2',
            transactionNumber: 'TRX-002',
            transactionType: 'CREDIT',
            totalAmount: 50000,
            totalPaid: 50000,
            remainingDebt: 0,
            paymentStatus: 'PAID',
            transactionStatus: 'ACTIVE',
            createdAt: DateTime.utc(2026, 12, 24),
            items: const [
              TransactionItemModel(
                id: 'i1',
                productName: 'Kopi Susu',
                quantity: 3,
                unitPrice: 10000,
                subtotal: 30000,
              ),
              TransactionItemModel(
                id: 'i2',
                productName: 'Roti Bakar',
                quantity: 1,
                unitPrice: 20000,
                subtotal: 20000,
              ),
            ],
          ),
        ],
        paymentHistory: const [],
      );

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            customerDebtDetailProvider('c1').overrideWith((_) async => detail),
          ],
          child: const MaterialApp(
            home: DebtTransactionDetailScreen(
              customerId: 'c1',
              transactionId: 't2',
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Bayar Utang'), findsNothing);
      expect(find.text('Utang ini sudah lunas'), findsOneWidget);
      expect(find.text('Rincian Pesanan (2)'), findsOneWidget);
      expect(find.text('Tampilkan'), findsOneWidget);
      expect(find.text('Kopi Susu'), findsNothing);
      expect(find.text('Roti Bakar'), findsNothing);

      await tester.tap(find.text('Tampilkan'));
      await tester.pumpAndSettle();
      expect(find.text('Sembunyikan'), findsOneWidget);
      expect(find.text('Kopi Susu'), findsOneWidget);
      expect(find.text('3 × Rp10.000'), findsOneWidget);
      expect(find.text('Roti Bakar'), findsOneWidget);
      expect(find.text('1 × Rp20.000'), findsOneWidget);

      await tester.tap(find.text('Sembunyikan'));
      await tester.pumpAndSettle();
      expect(find.text('Tampilkan'), findsOneWidget);
      expect(find.text('Kopi Susu'), findsNothing);
    });

    testWidgets('Reminder countdown renders backend-anchored remaining time', (tester) async {
      final target = DateTime.now().toUtc().add(const Duration(minutes: 45));
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(body: ReminderCountdownText(scheduledAt: target)),
        ),
      );
      expect(find.textContaining('Jadwal otomatis:'), findsOneWidget);
    });

    testWidgets('Manual confirmation dialog returns true on Sudah Dikirim', (tester) async {
      bool? result;
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (ctx) => ElevatedButton(
              onPressed: () async {
                result = await showManualConfirmationDialog(ctx, customerName: 'Budi');
              },
              child: const Text('Open'),
            ),
          ),
        ),
      );
      await tester.tap(find.text('Open'));
      await tester.pumpAndSettle();
      expect(find.textContaining('Budi'), findsOneWidget);
      await tester.tap(find.text('Sudah Dikirim'));
      await tester.pumpAndSettle();
      expect(result, true);
    });

    testWidgets('AppErrorView shows message and triggers retry callback', (tester) async {
      var retried = false;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: AppErrorView(
              message: 'Tidak dapat terhubung ke server',
              onRetry: () => retried = true,
            ),
          ),
        ),
      );
      expect(find.text('Tidak dapat terhubung ke server'), findsOneWidget);
      await tester.tap(find.text('Coba Lagi'));
      expect(retried, true);
    });

    test('Refresh token unauthorized state clears user cleanly', () {
      final mockRepo = MockAuthRepo();
      final storage = MockStorage();
      final client = DioClient(storage: storage, baseUrl: 'http://localhost:9999/api/v1');
      final notifier = AuthNotifier(mockRepo, client);
      notifier.state = const AuthState(
        isInitialized: true,
        user: UserProfile(
          id: 'u1',
          name: 'Owner',
          email: 'o@w.id',
          shop: ShopModel(id: 's1', name: 'Warkop', timezone: 'Asia/Jakarta'),
        ),
      );
      expect(notifier.state.isAuthenticated, true);
      client.onUnauthorized?.call();
      expect(notifier.state.isAuthenticated, false);
    });

    testWidgets('CustomersScreen shows more actions menu with Edit and Hapus',
        (tester) async {
      final customer = const CustomerModel(
        id: 'cust-1',
        name: 'Siti',
        whatsappPhone: '+6281234567890',
        whatsappOptIn: true,
        isActive: true,
        remainingDebt: 0,
      );

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            customersFilteredListProvider((search: null, isActive: true))
                .overrideWith((_) async => [customer]),
          ],
          child: const MaterialApp(home: CustomersScreen()),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Siti'), findsOneWidget);
      await tester.tap(find.byKey(const Key('customer_more_actions_cust-1')));
      await tester.pumpAndSettle();

      expect(find.text('Edit Pelanggan'), findsOneWidget);
      expect(find.text('Hapus Pelanggan'), findsOneWidget);

      await tester.tap(find.text('Hapus Pelanggan'));
      await tester.pumpAndSettle();
      expect(find.text('Hapus'), findsOneWidget);
    });
  });

  group('In-App Update Checker', () {
    test('evaluates upToDate, optionalUpdate, forceUpdate, and empty URL guard',
        () {
      const remote = AppVersionInfo(
        latestVersion: '1.2.0',
        latestBuildNumber: 3,
        minSupportedBuildNumber: 2,
        forceUpdate: false,
        downloadUrl: 'https://example.com/app.apk',
        releaseNotes: 'Bugfix',
      );

      expect(
        evaluateAppUpdate(currentBuildNumber: 3, remote: remote),
        UpdateStatus.upToDate,
      );
      expect(
        evaluateAppUpdate(currentBuildNumber: 2, remote: remote),
        UpdateStatus.optionalUpdate,
      );
      expect(
        evaluateAppUpdate(currentBuildNumber: 1, remote: remote),
        UpdateStatus.forceUpdate,
      );

      const forceFlagRemote = AppVersionInfo(
        latestVersion: '1.2.0',
        latestBuildNumber: 3,
        minSupportedBuildNumber: 1,
        forceUpdate: true,
        downloadUrl: 'https://example.com/app.apk',
        releaseNotes: 'Critical',
      );
      expect(
        evaluateAppUpdate(currentBuildNumber: 2, remote: forceFlagRemote),
        UpdateStatus.forceUpdate,
      );

      const noUrlRemote = AppVersionInfo(
        latestVersion: '2.0.0',
        latestBuildNumber: 9,
        minSupportedBuildNumber: 9,
        forceUpdate: true,
        downloadUrl: '',
        releaseNotes: '',
      );
      expect(
        evaluateAppUpdate(currentBuildNumber: 1, remote: noUrlRemote),
        UpdateStatus.upToDate,
      );
    });

    testWidgets('optional update dialog shows Nanti and Update Sekarang',
        (tester) async {
      const res = UpdateCheckResult(
        status: UpdateStatus.optionalUpdate,
        currentVersion: '1.0.0',
        currentBuildNumber: 1,
        remote: AppVersionInfo(
          latestVersion: '1.1.0',
          latestBuildNumber: 2,
          minSupportedBuildNumber: 1,
          forceUpdate: false,
          downloadUrl: 'https://example.com/warungpos.apk',
          releaseNotes: 'Perbaikan bug Fonnte',
        ),
      );
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (ctx) => ElevatedButton(
              onPressed: () => showAppUpdateDialog(ctx, res),
              child: const Text('Check'),
            ),
          ),
        ),
      );
      await tester.tap(find.text('Check'));
      await tester.pumpAndSettle();
      expect(find.text('Update Tersedia'), findsOneWidget);
      expect(find.text('Nanti'), findsOneWidget);
      expect(find.text('Update Sekarang'), findsOneWidget);
    });

    testWidgets('force update dialog hides Nanti button', (tester) async {
      const res = UpdateCheckResult(
        status: UpdateStatus.forceUpdate,
        currentVersion: '1.0.0',
        currentBuildNumber: 1,
        remote: AppVersionInfo(
          latestVersion: '2.0.0',
          latestBuildNumber: 3,
          minSupportedBuildNumber: 2,
          forceUpdate: true,
          downloadUrl: 'https://example.com/warungpos.apk',
          releaseNotes: 'Wajib upgrade',
        ),
      );
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (ctx) => ElevatedButton(
              onPressed: () => showAppUpdateDialog(ctx, res),
              child: const Text('Check'),
            ),
          ),
        ),
      );
      await tester.tap(find.text('Check'));
      await tester.pumpAndSettle();
      expect(find.text('Wajib Update Aplikasi'), findsOneWidget);
      expect(find.text('Nanti'), findsNothing);
      expect(find.text('Update Sekarang'), findsOneWidget);
    });
  });

  group('Multi-Device Data Sync', () {
    testWidgets('invalidateTabData and invalidateAllTenantData reload cached providers',
        (tester) async {
      var catsCalls = 0;
      var debtsCalls = 0;

      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            categoriesProvider.overrideWith((_) async {
              catsCalls++;
              return [CategoryModel(id: 'c$catsCalls', name: 'Kat $catsCalls')];
            }),
            debtSummaryProvider.overrideWith((_) async {
              debtsCalls++;
              return DebtSummaryModel(
                totalOutstandingDebt: debtsCalls * 10000,
                totalDebtCustomers: 1,
                totalUnpaidTransactions: 1,
                collectedToday: 0,
                collectedThisMonth: 0,
              );
            }),
          ],
          child: MaterialApp(
            home: Consumer(
              builder: (ctx, ref, _) {
                final cats = ref.watch(categoriesProvider);
                final debts = ref.watch(debtSummaryProvider);
                return Scaffold(
                  body: Column(
                    children: [
                      Text(cats.maybeWhen(
                        data: (v) => v.first.name,
                        orElse: () => 'loading-cats',
                      )),
                      Text(debts.maybeWhen(
                        data: (v) => '${v.totalOutstandingDebt}',
                        orElse: () => 'loading-debts',
                      )),
                      ElevatedButton(
                        onPressed: () => invalidateTabData(ref, 2),
                        child: const Text('SyncTab2'),
                      ),
                      ElevatedButton(
                        onPressed: () => invalidateAllTenantData(ref),
                        child: const Text('SyncAll'),
                      ),
                    ],
                  ),
                );
              },
            ),
          ),
        ),
      );

      await tester.pumpAndSettle();
      expect(find.text('Kat 1'), findsOneWidget);
      expect(find.text('10000'), findsOneWidget);

      // Refresh only tab 2 (Utang) -> debts reloads, categories stays cached
      await tester.tap(find.text('SyncTab2'));
      await tester.pumpAndSettle();
      expect(find.text('Kat 1'), findsOneWidget);
      expect(find.text('20000'), findsOneWidget);

      // Refresh all -> both reload
      await tester.tap(find.text('SyncAll'));
      await tester.pumpAndSettle();
      expect(find.text('Kat 2'), findsOneWidget);
      expect(find.text('30000'), findsOneWidget);
    });
  });
}
