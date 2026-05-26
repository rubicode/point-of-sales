<template>
  <div>
    <!-- Main Dashboard Row -->
    <v-row>
      <!-- Left Column: Cart & Scanning Workspace (8/12 width) -->
      <v-col cols="12" lg="8" md="7">
        <!-- Input & Search controls -->
        <v-card class="rounded-xl border-card mb-6" elevation="2">
          <v-card-text class="pa-4">
            <v-row>
              <!-- Barcode scan field -->
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  ref="barcodeInputRef"
                  v-model="barcodeQuery"
                  placeholder="Scan barcode or type SKU... [F2]"
                  prepend-inner-icon="mdi-barcode"
                  variant="outlined"
                  density="comfortable"
                  rounded="lg"
                  hide-details
                  @keyup.enter="handleBarcodeSubmit"
                  clearable
                ></v-text-field>
              </v-col>

              <!-- Product Autocomplete selector -->
              <v-col cols="12" sm="6" class="py-1">
                <v-autocomplete
                  v-model="selectedProduct"
                  :items="products"
                  :loading="loadingProducts"
                  item-title="name"
                  item-value="id"
                  placeholder="Search product by name..."
                  prepend-inner-icon="mdi-magnify"
                  variant="outlined"
                  density="comfortable"
                  rounded="lg"
                  hide-details
                  return-object
                  @update:model-value="handleProductSelect"
                  clearable
                >
                  <template v-slot:item="{ props, item }">
                    <v-list-item
                      v-bind="props"
                      :subtitle="'SKU: ' + (item?.raw?.sku || '-') + ' | Stock: ' + (item?.raw?.stock ?? 0) + ' | Price: ' + formatCurrency(item?.raw?.selling_price || 0)"
                    ></v-list-item>
                  </template>
                </v-autocomplete>
              </v-col>
            </v-row>
          </v-card-text>
        </v-card>

        <!-- Cart items card -->
        <v-card class="rounded-xl border-card" elevation="2">
          <v-card-title class="py-4 px-6 d-flex align-center">
            <v-icon icon="mdi-cart-outline" class="mr-2" color="primary"></v-icon>
            <span class="font-weight-black text-white">Cart items</span>
            <v-chip class="ml-2 font-weight-bold" color="primary" size="small">
              {{ cartItems.length }} items
            </v-chip>
            <v-spacer></v-spacer>
            <v-btn
              variant="text"
              color="error"
              size="small"
              class="font-weight-bold"
              prepend-icon="mdi-trash-can-outline"
              :disabled="cartItems.length === 0"
              @click="clearCart"
            >
              Clear Cart
            </v-btn>
          </v-card-title>

          <v-divider></v-divider>

          <!-- Empty State -->
          <div v-if="cartItems.length === 0" class="text-center py-16">
            <v-icon icon="mdi-cart-arrow-down" size="80" color="grey-darken-3" class="mb-4"></v-icon>
            <h3 class="text-h5 font-weight-bold text-white mb-2">Cart is Empty</h3>
            <p class="text-subtitle-1 text-grey-darken-1 max-width-empty mx-auto px-4">
              Scan a barcode or use the search field to add products to this transaction workspace.
            </p>
          </div>

          <!-- Items list -->
          <v-list class="bg-transparent pa-4" v-else>
            <v-list-item
              v-for="item in cartItems"
              :key="item.product_id"
              class="rounded-xl border-card mb-3 px-4 py-3 bg-surface"
            >
              <div class="d-flex align-center w-100 flex-column flex-sm-row">
                <!-- Item detail -->
                <div class="d-flex flex-column flex-grow-1 mb-2 mb-sm-0 align-start">
                  <span class="font-weight-bold text-white text-h6">{{ item.name }}</span>
                  <span class="text-caption text-grey-darken-1">SKU: {{ item.sku }}</span>
                  <!-- Stock status / alert -->
                  <v-chip
                    size="x-small"
                    class="mt-1 font-weight-bold"
                    :color="item.quantity > item.stock ? 'error' : 'secondary'"
                    label
                  >
                    Stock: {{ item.stock }} | Requested: {{ item.quantity }}
                  </v-chip>
                  <span v-if="item.quantity > item.stock" class="text-error text-caption mt-1 font-weight-bold d-block">
                    <v-icon icon="mdi-alert-circle-outline" size="x-small" class="mr-1"></v-icon>
                    Exceeds maximum available store stock!
                  </span>
                </div>

                <!-- Quantity adjuster -->
                <div class="d-flex align-center mx-4 mb-2 mb-sm-0">
                  <v-btn
                    icon="mdi-minus"
                    variant="tonal"
                    color="grey-darken-1"
                    size="small"
                    rounded="lg"
                    @click="updateQty(item, -1)"
                  ></v-btn>
                  <input
                    v-model.number="item.quantity"
                    type="number"
                    min="1"
                    class="qty-input mx-2 text-center text-white font-weight-bold text-h6"
                    @change="validateItemQty(item)"
                  />
                  <v-btn
                    icon="mdi-plus"
                    variant="tonal"
                    color="grey-darken-1"
                    size="small"
                    rounded="lg"
                    @click="updateQty(item, 1)"
                  ></v-btn>
                </div>

                <!-- Price and Subtotal -->
                <div class="d-flex flex-column align-end mx-4">
                  <span class="text-white font-weight-black text-h6">{{ formatCurrency(item.selling_price * item.quantity) }}</span>
                  <span class="text-caption text-grey-darken-1">
                    {{ formatCurrency(item.selling_price) }} each
                  </span>
                </div>

                <!-- Remove item button -->
                <div>
                  <v-btn
                    icon="mdi-close-circle-outline"
                    variant="text"
                    color="error"
                    @click="removeItem(item)"
                  ></v-btn>
                </div>
              </div>
            </v-list-item>
          </v-list>
        </v-card>
      </v-col>

      <!-- Right Column: Checkout Billing & Payment Panel (4/12 width) -->
      <v-col cols="12" lg="4" md="5">
        <v-card class="rounded-xl border-card sticky-sidebar" elevation="4">
          <v-card-title class="py-4 px-6">
            <span class="font-weight-black text-white text-h5">Checkout</span>
          </v-card-title>

          <v-divider></v-divider>

          <v-card-text class="pa-6">
            <!-- Totals Overview -->
            <div class="d-flex justify-space-between align-center mb-4">
              <span class="text-subtitle-1 text-grey-darken-1">Subtotal</span>
              <span class="text-subtitle-1 text-white font-weight-bold">{{ formatCurrency(subtotal) }}</span>
            </div>

            <!-- Discount field -->
            <div class="mb-6">
              <v-text-field
                v-model.number="discountAmount"
                type="number"
                min="0"
                label="Discount (Optional)"
                variant="outlined"
                rounded="lg"
                density="compact"
                prefix="Rp"
                hide-details
              ></v-text-field>
            </div>

            <v-divider class="mb-4"></v-divider>

            <!-- Grand Total -->
            <div class="d-flex justify-space-between align-center mb-6">
              <span class="text-h6 font-weight-bold text-grey-lighten-1">Grand Total</span>
              <span class="text-h4 font-weight-black text-primary">{{ formatCurrency(grandTotal) }}</span>
            </div>

            <v-divider class="mb-6"></v-divider>

            <!-- Payment cash input -->
            <div class="mb-4">
              <v-text-field
                ref="paymentInputRef"
                v-model.number="paymentAmount"
                type="number"
                min="0"
                label="Received Cash [F4]"
                variant="outlined"
                rounded="lg"
                density="comfortable"
                prefix="Rp"
                class="payment-field"
                required
              ></v-text-field>
            </div>

            <!-- Quick Cash Chips -->
            <div class="d-flex flex-wrap gap-2 mb-6">
              <v-chip
                v-for="cash in quickCashOptions"
                :key="cash"
                color="secondary"
                variant="tonal"
                rounded="lg"
                class="font-weight-bold cursor-pointer"
                @click="setPaymentAmount(cash)"
              >
                {{ formatCurrency(cash) }}
              </v-chip>
              <v-chip
                v-if="grandTotal > 0"
                color="primary"
                variant="tonal"
                rounded="lg"
                class="font-weight-bold cursor-pointer"
                @click="setPaymentAmount(grandTotal)"
              >
                Exact amount
              </v-chip>
            </div>

            <!-- Change display -->
            <div class="d-flex justify-space-between align-center bg-surface pa-4 rounded-xl border-card mb-6">
              <span class="text-subtitle-1 text-grey-darken-1 font-weight-bold">Change Due</span>
              <span
                class="text-h5 font-weight-black"
                :class="changeDue >= 0 ? 'text-success' : 'text-error'"
              >
                {{ formatCurrency(changeDue) }}
              </span>
            </div>

            <!-- Checkout execution -->
            <v-btn
              block
              color="primary"
              size="large"
              rounded="lg"
              class="font-weight-bold py-4"
              prepend-icon="mdi-calculator-variant"
              :loading="checkoutLoading"
              :disabled="!canCheckout"
              @click="submitCheckout"
            >
              Checkout & print receipt
            </v-btn>
          </v-card-text>

          <!-- Keyboard Guide Footnote -->
          <v-divider></v-divider>
          <v-card-text class="bg-surface pa-4 text-caption text-grey-darken-1 font-weight-medium">
            <div class="d-flex flex-column gap-1">
              <span><strong>F2:</strong> Focus barcode / SKU scan input</span>
              <span><strong>F4:</strong> Focus received cash input</span>
              <span><strong>ESC:</strong> Reset / clear checkout workspace</span>
            </div>
          </v-card-text>
        </v-card>
      </v-col>
    </v-row>

    <!-- Dialogs -->

    <!-- Thermal Print Receipt Dialog -->
    <v-dialog v-model="receiptDialog" max-width="400px" persistent scrollable>
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-2 d-flex align-center">
          <v-icon icon="mdi-printer-check" color="success" class="mr-2"></v-icon>
          Transaction success
        </v-card-title>

        <v-card-text class="pa-2">
          <!-- Receipt Area (represents 80mm thermal paper) -->
          <div ref="receiptContainerRef" class="thermal-receipt bg-white text-black pa-6 font-family-mono">
            <!-- Store Head -->
            <div class="text-center mb-4">
              <h2 class="text-subtitle-1 font-weight-bold text-uppercase">Antigravity Grocery</h2>
              <p class="receipt-text-small text-grey">SaaS Point of Sales MVP</p>
              <p class="receipt-text-small text-grey">Depok, West Java</p>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Header Info -->
            <div class="receipt-text-small mb-4">
              <div class="d-flex justify-space-between">
                <span>Invoice:</span>
                <span class="font-weight-bold">{{ currentReceipt?.invoice_number }}</span>
              </div>
              <div class="d-flex justify-space-between">
                <span>Cashier:</span>
                <span>{{ currentReceipt?.cashier_name }}</span>
              </div>
              <div class="d-flex justify-space-between">
                <span>Date:</span>
                <span>{{ formatDate(currentReceipt?.created_at) }}</span>
              </div>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Items -->
            <div class="receipt-text-medium my-4">
              <div v-for="item in currentReceipt?.items" :key="item.id" class="mb-2">
                <div class="d-flex justify-space-between font-weight-bold">
                  <span>{{ item.product_name }}</span>
                  <span>{{ formatReceiptCurrency(item.subtotal) }}</span>
                </div>
                <div class="receipt-text-small text-grey text-left">
                  {{ item.quantity }} x {{ formatReceiptCurrency(item.unit_price) }}
                </div>
              </div>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Totals -->
            <div class="receipt-text-medium my-4">
              <div class="d-flex justify-space-between">
                <span>Subtotal:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.subtotal) }}</span>
              </div>
              <div class="d-flex justify-space-between" v-if="currentReceipt?.discount_amount > 0">
                <span>Discount:</span>
                <span>-{{ formatReceiptCurrency(currentReceipt?.discount_amount) }}</span>
              </div>
              <div class="d-flex justify-space-between font-weight-bold text-subtitle-1">
                <span>GRAND TOTAL:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.grand_total) }}</span>
              </div>
              <div class="divider-dashed my-2"></div>
              <div class="d-flex justify-space-between">
                <span>Cash paid:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.payment_amount) }}</span>
              </div>
              <div class="d-flex justify-space-between font-weight-bold">
                <span>Change:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.change_amount) }}</span>
              </div>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Footer Message -->
            <div class="text-center mt-6">
              <p class="font-weight-bold">THANK YOU FOR YOUR VISIT</p>
              <p class="receipt-text-small text-grey mt-1">Receipt generated via Antigravity POS</p>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="px-2 py-4">
          <v-spacer></v-spacer>
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="closeReceiptDialog">
            Close
          </v-btn>
          <v-btn rounded="lg" color="success" class="px-6 font-weight-bold" prepend-icon="mdi-printer" @click="printReceipt">
            Print
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import productService from '../../services/productService'
import saleService from '../../services/saleService'

const notification = useNotificationStore()

// DOM References
const barcodeInputRef = ref(null)
const paymentInputRef = ref(null)
const receiptContainerRef = ref(null)

// Query / dropdown lists
const products = ref([])
const loadingProducts = ref(false)

// State
const barcodeQuery = ref('')
const selectedProduct = ref(null)
const cartItems = ref([])
const discountAmount = ref(0)
const paymentAmount = ref(null)
const checkoutLoading = ref(false)

// Receipt
const receiptDialog = ref(false)
const currentReceipt = ref(null)

// Constants
const quickCashOptions = [10000, 20000, 50000, 100000, 200000]

// Keyboard listener hook
const handleKeyDown = (e) => {
  if (e.key === 'F2') {
    e.preventDefault()
    focusBarcodeInput()
  } else if (e.key === 'F4') {
    e.preventDefault()
    focusPaymentInput()
  } else if (e.key === 'Escape') {
    e.preventDefault()
    clearCart()
  }
}

const focusBarcodeInput = () => {
  if (barcodeInputRef.value) {
    barcodeInputRef.value.focus()
  }
}

const focusPaymentInput = () => {
  if (paymentInputRef.value) {
    paymentInputRef.value.focus()
  }
}

// Calculations
const subtotal = computed(() => {
  return cartItems.value.reduce((sum, item) => sum + (item.selling_price * item.quantity), 0)
})

const grandTotal = computed(() => {
  const discount = Number(discountAmount.value) || 0
  return Math.max(0, subtotal.value - discount)
})

const changeDue = computed(() => {
  if (paymentAmount.value === null || paymentAmount.value === '') return -grandTotal.value
  return Number(paymentAmount.value) - grandTotal.value
})

const canCheckout = computed(() => {
  if (cartItems.value.length === 0) return false
  if (changeDue.value < 0) return false
  
  // Verify no item exceeds stock limits
  const hasExceedingStock = cartItems.value.some(item => item.quantity > item.stock)
  return !hasExceedingStock
})

// Quick Cash action
const setPaymentAmount = (cash) => {
  paymentAmount.value = Math.ceil(cash)
}

// Load products
const loadProductsList = async () => {
  loadingProducts.value = true
  try {
    const res = await productService.list({ page: 1, limit: 100 })
    if (res.data.success) {
      products.value = res.data.data.items
    }
  } catch (error) {
    console.error('Failed to load products for checkout auto-suggest', error)
  } finally {
    loadingProducts.value = false
  }
}

// Barcode handler
const handleBarcodeSubmit = async () => {
  const code = barcodeQuery.value ? barcodeQuery.value.trim() : ''
  if (!code) return

  try {
    // Search exact matching product in database
    const res = await productService.list({ page: 1, limit: 5, search: code })
    if (res.data.success && res.data.data.items.length > 0) {
      // Find an exact match for barcode or SKU
      const item = res.data.data.items.find(
        (p) => p.barcode === code || p.sku.toUpperCase() === code.toUpperCase()
      ) || res.data.data.items[0]

      addToCart(item)
      barcodeQuery.value = ''
      notification.showSuccess(`Added "${item.name}" to cart`)
    } else {
      notification.showError(`No product found matching code: "${code}"`)
    }
  } catch (error) {
    notification.showError('Error searching barcode catalog.')
  }
}

// Product Selector
const handleProductSelect = (product) => {
  if (!product) return
  addToCart(product)
  // Reset selector
  selectedProduct.value = null
}

// Cart Operations
const addToCart = (product) => {
  if (!product.is_active) {
    notification.showError(`Cannot checkout "${product.name}" because it is currently inactive.`);
    return
  }

  const existing = cartItems.value.find((item) => item.product_id === product.id)
  
  if (existing) {
    existing.quantity += 1
    validateItemQty(existing)
  } else {
    cartItems.value.push({
      product_id: product.id,
      name: product.name,
      sku: product.sku,
      stock: product.stock,
      selling_price: parseFloat(product.selling_price),
      quantity: 1,
    })
  }
}

const updateQty = (item, amt) => {
  item.quantity = Math.max(1, item.quantity + amt)
  validateItemQty(item)
}

const validateItemQty = (item) => {
  if (item.quantity === undefined || item.quantity === null || isNaN(item.quantity) || item.quantity < 1) {
    item.quantity = 1
  }
  if (item.quantity > item.stock) {
    notification.showError(`Warning: "${item.name}" requested quantity (${item.quantity}) exceeds available stock (${item.stock})!`)
  }
}

const removeItem = (item) => {
  cartItems.value = cartItems.value.filter((i) => i.product_id !== item.product_id)
}

const clearCart = () => {
  cartItems.value = []
  discountAmount.value = 0
  paymentAmount.value = null
  selectedProduct.value = null
  barcodeQuery.value = ''
}

// Mutations
const submitCheckout = async () => {
  if (!canCheckout.value) return
  checkoutLoading.value = true

  try {
    const payload = {
      items: cartItems.value.map((item) => ({
        product_id: item.product_id,
        quantity: parseInt(item.quantity),
      })),
      discount_amount: parseFloat(discountAmount.value) || null,
      payment_amount: parseFloat(paymentAmount.value),
    }

    const response = await saleService.checkout(payload)
    if (response.data.success) {
      currentReceipt.value = response.data.data
      receiptDialog.value = true
      clearCart()
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'An error occurred during checkout processing.'
    notification.showError(msg)
  } finally {
    checkoutLoading.value = false
  }
}

const closeReceiptDialog = () => {
  receiptDialog.value = false
  currentReceipt.value = null
  loadProductsList() // Reload fresh product stocks
  focusBarcodeInput()
}

// Printing
const printReceipt = () => {
  const content = receiptContainerRef.value.innerHTML
  const printWindow = window.open('', '_blank', 'width=350,height=600')
  printWindow.document.write(`
    <html>
      <head>
        <title>Receipt</title>
        <style>
          body {
            font-family: monospace;
            padding: 20px;
            width: 80mm;
            color: black;
            background: white;
            font-size: 14px;
          }
          .text-center { text-align: center; }
          .mb-4 { margin-bottom: 16px; }
          .my-2 { margin-top: 8px; margin-bottom: 8px; }
          .d-flex { display: flex; }
          .justify-space-between { justify-content: space-between; }
          .font-weight-bold { font-weight: bold; }
          .divider-dashed { border-top: 1px dashed black; }
          .receipt-text-small { font-size: 11px; }
          .receipt-text-medium { font-size: 13px; }
          .text-uppercase { text-transform: uppercase; }
        </style>
      </head>
      <body onload="window.print(); window.close();">
        ${content}
      </body>
    </html>
  `)
  printWindow.document.close()
}

// Formatting helpers
const formatCurrency = (val) => {
  if (val === undefined || val === null) return 'Rp 0'
  return new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: 0,
  }).format(val)
}

const formatReceiptCurrency = (val) => {
  if (val === undefined || val === null) return '0'
  return new Intl.NumberFormat('id-ID', {
    minimumFractionDigits: 0,
  }).format(val)
}

const formatDate = (dateString) => {
  if (!dateString) return '-'
  return new Date(dateString).toLocaleString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  })
}

// Lifecycle Hooks
onMounted(() => {
  loadProductsList()
  window.addEventListener('keydown', handleKeyDown)
  // Delay focus slightly for DOM rendering
  setTimeout(focusBarcodeInput, 300)
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeyDown)
})
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}

.max-width-empty {
  max-width: 400px;
}

.qty-input {
  width: 60px;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgb(var(--v-theme-border));
  border-radius: 8px;
  padding: 4px 8px;
  outline: none;
}

.qty-input::-webkit-outer-spin-button,
.qty-input::-webkit-inner-spin-button {
  -webkit-appearance: none;
  margin: 0;
}

.qty-input[type=number] {
  -moz-appearance: textfield;
}

.sticky-sidebar {
  position: sticky;
  top: 88px;
}

.payment-field :deep(.v-field__input) {
  font-size: 1.25rem !important;
  font-weight: 800 !important;
  color: rgb(var(--v-theme-primary)) !important;
}

/* Thermal printer print mock styling */
.thermal-receipt {
  font-family: 'Courier New', Courier, monospace;
  box-shadow: inset 0 0 10px rgba(0, 0, 0, 0.05);
  border-radius: 4px;
}

.font-family-mono {
  font-family: monospace;
}

.receipt-text-small {
  font-size: 11px;
}

.receipt-text-medium {
  font-size: 13px;
}

.divider-dashed {
  border-top: 1px dashed #ccc;
}

.gap-1 {
  gap: 4px;
}

.gap-2 {
  gap: 8px;
}
</style>
