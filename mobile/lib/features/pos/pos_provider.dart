import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:uuid/uuid.dart';

import '../products/products_data.dart';
import '../transactions/transactions_data.dart';

class CartLine {
  const CartLine({required this.product, required this.quantity});
  final ProductModel product;
  final int quantity;

  int get subtotal => product.sellingPrice * quantity;

  CartLine copyWith({int? quantity}) =>
      CartLine(product: product, quantity: quantity ?? this.quantity);
}

class PosCartState {
  PosCartState({
    this.items = const [],
    this.customerId,
    this.customerName,
    this.transactionType = 'CASH',
    this.paymentMethod = 'CASH',
    this.initialPayment,
    String? idempotencyKey,
    this.isSubmitting = false,
    this.errorMessage,
  }) : idempotencyKey = idempotencyKey ?? const Uuid().v4();

  final List<CartLine> items;
  final String? customerId;
  final String? customerName;
  final String transactionType;
  final String paymentMethod;
  final int? initialPayment;
  final String idempotencyKey;
  final bool isSubmitting;
  final String? errorMessage;

  int get totalItemCount => items.fold(0, (s, l) => s + l.quantity);
  int get previewTotal => items.fold(0, (s, l) => s + l.subtotal);

  PosCartState copyWith({
    List<CartLine>? items,
    String? customerId,
    String? customerName,
    bool clearCustomer = false,
    String? transactionType,
    String? paymentMethod,
    int? initialPayment,
    bool clearInitialPayment = false,
    String? idempotencyKey,
    bool? isSubmitting,
    String? errorMessage,
    bool clearError = false,
  }) =>
      PosCartState(
        items: items ?? this.items,
        customerId: clearCustomer ? null : (customerId ?? this.customerId),
        customerName:
            clearCustomer ? null : (customerName ?? this.customerName),
        transactionType: transactionType ?? this.transactionType,
        paymentMethod: paymentMethod ?? this.paymentMethod,
        initialPayment: clearInitialPayment
            ? null
            : (initialPayment ?? this.initialPayment),
        idempotencyKey: idempotencyKey ?? this.idempotencyKey,
        isSubmitting: isSubmitting ?? this.isSubmitting,
        errorMessage: clearError ? null : (errorMessage ?? this.errorMessage),
      );
}

class PosCartNotifier extends StateNotifier<PosCartState> {
  PosCartNotifier(this._txRepo) : super(PosCartState());
  final TransactionsRepository _txRepo;

  void addProduct(ProductModel product) {
    final idx = state.items.indexWhere((i) => i.product.id == product.id);
    final updated = List<CartLine>.from(state.items);
    if (idx >= 0) {
      updated[idx] = updated[idx].copyWith(quantity: updated[idx].quantity + 1);
    } else {
      updated.add(CartLine(product: product, quantity: 1));
    }
    state = state.copyWith(
      items: updated,
      idempotencyKey: const Uuid().v4(),
      clearError: true,
    );
  }

  void updateQuantity(String productId, int quantity) {
    final updated = List<CartLine>.from(state.items);
    final idx = updated.indexWhere((i) => i.product.id == productId);
    if (idx < 0) return;
    if (quantity <= 0) {
      updated.removeAt(idx);
    } else {
      updated[idx] = updated[idx].copyWith(quantity: quantity);
    }
    state = state.copyWith(
      items: updated,
      idempotencyKey: const Uuid().v4(),
      clearError: true,
    );
  }

  void removeProduct(String productId) {
    state = state.copyWith(
      items: state.items.where((i) => i.product.id != productId).toList(),
      idempotencyKey: const Uuid().v4(),
      clearError: true,
    );
  }

  void setCustomer(String? id, String? name) {
    if (id == null) {
      state = state.copyWith(
          clearCustomer: true,
          idempotencyKey: const Uuid().v4(),
          clearError: true);
    } else {
      state = state.copyWith(
          customerId: id,
          customerName: name,
          idempotencyKey: const Uuid().v4(),
          clearError: true);
    }
  }

  void setTransactionType(String type) {
    if (type == state.transactionType) return;
    state = state.copyWith(
      transactionType: type,
      clearInitialPayment: true,
      idempotencyKey: const Uuid().v4(),
      clearError: true,
    );
  }

  void setPaymentMethod(String method) {
    if (method == state.paymentMethod) return;
    state = state.copyWith(
      paymentMethod: method,
      idempotencyKey: const Uuid().v4(),
      clearError: true,
    );
  }

  void setInitialPayment(int? amount) {
    if (amount == state.initialPayment) return;
    if (amount == null) {
      state = state.copyWith(
          clearInitialPayment: true, idempotencyKey: const Uuid().v4());
    } else {
      state = state.copyWith(
          initialPayment: amount, idempotencyKey: const Uuid().v4());
    }
  }

  void clear() {
    state = PosCartState();
  }

  Future<TransactionDetailModel?> submit({String? notes}) async {
    if (state.items.isEmpty) {
      state = state.copyWith(errorMessage: 'Pilih minimal satu produk');
      return null;
    }
    if (state.transactionType == 'CREDIT' && state.customerId == null) {
      state = state.copyWith(
          errorMessage: 'Transaksi utang wajib memilih pelanggan');
      return null;
    }
    state = state.copyWith(isSubmitting: true, clearError: true);
    try {
      final result = await _txRepo.createTransaction(
        idempotencyKey: state.idempotencyKey,
        customerId: state.customerId,
        transactionType: state.transactionType,
        items: state.items
            .map((l) => (productId: l.product.id, quantity: l.quantity))
            .toList(),
        initialPayment: state.initialPayment,
        paymentMethod: state.paymentMethod,
        notes: notes,
      );
      clear();
      return result;
    } catch (e) {
      // Keep the SAME idempotencyKey on failure so retry cannot double-charge!
      state = state.copyWith(isSubmitting: false, errorMessage: e.toString());
      return null;
    }
  }
}

final posCartProvider =
    StateNotifierProvider<PosCartNotifier, PosCartState>((ref) {
  return PosCartNotifier(ref.watch(transactionsRepositoryProvider));
});
