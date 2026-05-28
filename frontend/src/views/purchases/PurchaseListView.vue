<template>
  <div>
    <!-- Header Controls -->
    <div class="d-flex flex-column flex-sm-row justify-space-between align-start align-sm-center mb-6">
      <div>
        <h1 class="text-h4 font-weight-black text-white">Purchase Orders</h1>
        <p class="text-subtitle-1 text-grey-darken-1">Manage stock replenishment orders from suppliers</p>
      </div>
      <v-btn
        color="primary"
        prepend-icon="mdi-plus"
        rounded="lg"
        size="large"
        class="font-weight-bold mt-4 mt-sm-0"
        @click="openCreateDialog"
      >
        New Purchase Order
      </v-btn>
    </div>

    <!-- Filters Bar Card -->
    <v-card class="rounded-xl border-card mb-6" elevation="2">
      <v-card-text class="py-4 px-6">
        <v-row align="center">
          <!-- Search input -->
          <v-col cols="12" md="4" sm="6" class="py-1">
            <v-text-field
              v-model="search"
              placeholder="Search by invoice number or supplier..."
              prepend-inner-icon="mdi-magnify"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @update:model-value="onFilterChange"
            ></v-text-field>
          </v-col>

          <!-- Status filter -->
          <v-col cols="12" md="2" sm="6" class="py-1">
            <v-select
              v-model="selectedStatus"
              :items="statusOptions"
              item-title="title"
              item-value="value"
              label="Status"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @update:model-value="onFilterChange"
            ></v-select>
          </v-col>

          <!-- Supplier filter -->
          <v-col cols="12" md="3" sm="6" class="py-1">
            <v-select
              v-model="selectedSupplier"
              :items="suppliers"
              item-title="name"
              item-value="id"
              label="Supplier"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              :loading="loadingSuppliers"
              @update:model-value="onFilterChange"
            ></v-select>
          </v-col>

          <!-- Actions -->
          <v-col cols="12" md="3" sm="6" class="d-flex justify-md-end py-1">
            <v-btn icon="mdi-refresh" variant="text" color="grey-darken-1" class="mr-2" @click="fetchPurchases"></v-btn>
            <v-btn variant="tonal" rounded="lg" color="grey-darken-1" class="font-weight-bold" @click="clearFilters">
              Clear
            </v-btn>
          </v-col>
        </v-row>
      </v-card-text>
    </v-card>

    <!-- Main Table Container Card -->
    <v-card class="rounded-xl border-card" elevation="2">
      <!-- Data Table -->
      <v-data-table-server
        v-model:items-per-page="itemsPerPage"
        :headers="headers"
        :items="purchases"
        :items-length="totalItems"
        :loading="loading"
        :page="page"
        density="default"
        class="bg-transparent"
        @update:options="onOptionsChange"
      >
        <!-- Formatting PO Number -->
        <template v-slot:item.invoice_number="{ item }">
          <span class="text-white font-weight-bold text-mono">{{ item.invoice_number }}</span>
        </template>

        <!-- Formatting Date -->
        <template v-slot:item.created_at="{ item }">
          <span class="text-grey-lighten-1">{{ formatDateTime(item.created_at) }}</span>
        </template>

        <!-- Formatting Status chips -->
        <template v-slot:item.status="{ item }">
          <v-chip :color="getStatusColor(item.status)" size="small" class="text-uppercase font-weight-bold" label>
            {{ getStatusLabel(item.status) }}
          </v-chip>
        </template>

        <!-- Formatting Total -->
        <template v-slot:item.total_amount="{ item }">
          <span class="text-white font-weight-black">{{ formatCurrency(item.total_amount) }}</span>
        </template>

        <!-- Custom Row Actions -->
        <template v-slot:item.actions="{ item }">
          <div class="d-flex justify-end">
            <v-btn
              prepend-icon="mdi-eye-outline"
              variant="text"
              color="primary"
              size="small"
              class="font-weight-bold"
              @click="openDetailsDialog(item)"
            >
              Details
            </v-btn>
          </div>
        </template>

        <!-- Table Loading State -->
        <template v-slot:loading>
          <div class="text-center py-10">
            <v-progress-circular indeterminate color="primary" size="48"></v-progress-circular>
            <p class="text-subtitle-2 text-grey-darken-1 mt-4">Retrieving purchase orders...</p>
          </div>
        </template>

        <!-- Empty State -->
        <template v-slot:no-data>
          <div class="text-center py-10">
            <v-icon icon="mdi-cart-remove" size="64" color="grey-darken-3" class="mb-3"></v-icon>
            <h3 class="text-h6 font-weight-bold text-white mb-1">No Purchases Recorded</h3>
            <p class="text-subtitle-2 text-grey-darken-1 mb-4">
              {{ search || selectedStatus || selectedSupplier ? 'No purchase orders match your filters.' : 'Create purchase orders to suppliers to track stock replenishment.' }}
            </p>
            <v-btn v-if="!search && !selectedStatus && !selectedSupplier" color="primary" rounded="lg" size="small" @click="openCreateDialog">
              New Purchase Order
            </v-btn>
          </div>
        </template>
      </v-data-table-server>
    </v-card>

    <!-- Create PO Dialog -->
    <v-dialog v-model="createDialog" max-width="850px" persistent rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-4 d-flex align-center">
          <v-icon icon="mdi-cart-plus" color="primary" class="mr-2"></v-icon>
          New Purchase Order
        </v-card-title>

        <v-card-text class="pa-2">
          <v-form ref="form" v-model="isFormValid">
            <v-row>
              <!-- Supplier Select -->
              <v-col cols="12" md="4" class="py-1">
                <v-select
                  v-model="newOrder.supplier_id"
                  :items="suppliers"
                  item-title="name"
                  item-value="id"
                  label="Supplier"
                  placeholder="Select a supplier"
                  variant="outlined"
                  rounded="lg"
                  required
                  :loading="loadingSuppliers"
                  :rules="[v => !!v || 'Supplier is required']"
                ></v-select>
              </v-col>

              <!-- Custom Invoice/PO Number -->
              <v-col cols="12" md="4" class="py-1">
                <v-text-field
                  v-model="newOrder.invoice_number"
                  label="Invoice / PO Number (Optional)"
                  placeholder="Leave empty for auto-generation"
                  variant="outlined"
                  rounded="lg"
                  clearable
                ></v-text-field>
              </v-col>

              <!-- Status select -->
              <v-col cols="12" md="4" class="py-1">
                <v-select
                  v-model="newOrder.status"
                  :items="createStatusOptions"
                  item-title="title"
                  item-value="value"
                  label="Initial Status"
                  variant="outlined"
                  rounded="lg"
                  required
                ></v-select>
              </v-col>
            </v-row>

            <v-divider class="my-4"></v-divider>

            <!-- Line Items Builder -->
            <div class="mb-4">
              <h3 class="text-subtitle-1 font-weight-bold text-white mb-3">Add Products</h3>
              <v-row align="start">
                <!-- Product selector -->
                <v-col cols="12" md="5" class="py-1">
                  <v-autocomplete
                    v-model="builderItem.product"
                    :items="products"
                    item-title="name"
                    return-object
                    label="Search Product"
                    placeholder="Type to search..."
                    variant="outlined"
                    rounded="lg"
                    :loading="loadingProducts"
                    hide-details
                    @update:model-value="onBuilderProductChange"
                  >
                    <template v-slot:item="{ props, item }">
                      <v-list-item v-bind="props" :subtitle="item.raw ? `SKU: ${item.raw.sku} | Price: Rp ${item.raw.purchase_price} | Stock: ${item.raw.stock}` : ''"></v-list-item>
                    </template>
                  </v-autocomplete>
                </v-col>

                <!-- Cost Price -->
                <v-col cols="12" md="3" sm="5" class="py-1">
                  <v-text-field
                    v-model.number="builderItem.unit_price"
                    type="number"
                    label="Unit Cost Price"
                    variant="outlined"
                    rounded="lg"
                    prefix="Rp"
                    hide-details
                    required
                  ></v-text-field>
                </v-col>

                <!-- Quantity -->
                <v-col cols="12" md="2" sm="4" class="py-1">
                  <v-text-field
                    v-model.number="builderItem.quantity"
                    type="number"
                    label="Quantity"
                    variant="outlined"
                    rounded="lg"
                    hide-details
                    required
                  ></v-text-field>
                </v-col>

                <!-- Add Button -->
                <v-col cols="12" md="2" sm="3" class="py-1 d-flex">
                  <v-btn
                    color="primary"
                    block
                    height="48"
                    rounded="lg"
                    prepend-icon="mdi-plus"
                    class="font-weight-bold"
                    :disabled="!builderItem.product || !builderItem.unit_price || builderItem.quantity <= 0"
                    @click="addBuilderItem"
                  >
                    Add
                  </v-btn>
                </v-col>
              </v-row>
            </div>

            <!-- Added Items list -->
            <v-card variant="outlined" class="rounded-xl border-card mb-4" v-if="newOrder.items.length > 0">
              <v-table class="bg-transparent text-white">
                <thead>
                  <tr>
                    <th class="text-left font-weight-bold text-grey-darken-1">Product</th>
                    <th class="text-left font-weight-bold text-grey-darken-1">SKU</th>
                    <th class="text-right font-weight-bold text-grey-darken-1">Cost Price</th>
                    <th class="text-right font-weight-bold text-grey-darken-1">Qty</th>
                    <th class="text-right font-weight-bold text-grey-darken-1">Subtotal</th>
                    <th class="text-center font-weight-bold text-grey-darken-1" style="width: 80px;">Action</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="(item, index) in newOrder.items" :key="index">
                    <td class="font-weight-semibold">{{ item.product_name }}</td>
                    <td class="text-grey">{{ item.product_sku }}</td>
                    <td class="text-right">{{ formatCurrency(item.unit_price) }}</td>
                    <td class="text-right font-weight-bold">{{ item.quantity }}</td>
                    <td class="text-right font-weight-black text-primary">{{ formatCurrency(item.unit_price * item.quantity) }}</td>
                    <td class="text-center">
                      <v-btn icon="mdi-delete-outline" variant="text" color="error" size="small" @click="removeBuilderItem(index)"></v-btn>
                    </td>
                  </tr>
                </tbody>
              </v-table>
            </v-card>

            <!-- Show PO Total -->
            <div class="d-flex justify-end align-center px-4" v-if="newOrder.items.length > 0">
              <span class="text-subtitle-1 text-grey mr-2 font-weight-semibold">Order Total:</span>
              <span class="text-h5 font-weight-black text-white">{{ formatCurrency(orderTotal) }}</span>
            </div>
          </v-form>
        </v-card-text>

        <v-card-actions class="px-2 py-4">
          <v-spacer></v-spacer>
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="closeCreateDialog" :disabled="saving">
            Cancel
          </v-btn>
          <v-btn
            rounded="lg"
            color="primary"
            class="px-6 font-weight-bold"
            :loading="saving"
            :disabled="!isFormValid || newOrder.items.length === 0"
            @click="handleSave"
          >
            Create PO
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- PO Details Dialog -->
    <v-dialog v-model="detailsDialog" max-width="800px" rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10" v-if="activePO">
        <v-card-title class="font-weight-black text-h5 text-white mb-2 d-flex justify-space-between align-center">
          <div class="d-flex align-center">
            <v-icon icon="mdi-file-document-outline" color="secondary" class="mr-2"></v-icon>
            PO Details: <span class="text-primary text-mono ml-2">{{ activePO.invoice_number }}</span>
          </div>
          <v-chip :color="getStatusColor(activePO.status)" size="small" class="text-uppercase font-weight-bold" label>
            {{ getStatusLabel(activePO.status) }}
          </v-chip>
        </v-card-title>

        <v-card-text class="py-2">
          <!-- Metadata details -->
          <v-row class="mb-4 text-body-2">
            <v-col cols="12" sm="6" class="py-1">
              <span class="text-grey mr-1">Supplier:</span>
              <span class="text-white font-weight-bold">{{ activePO.supplier_name }}</span>
            </v-col>
            <v-col cols="12" sm="6" class="py-1">
              <span class="text-grey mr-1">Date:</span>
              <span class="text-white font-weight-bold">{{ formatDateTime(activePO.created_at) }}</span>
            </v-col>
            <v-col cols="12" sm="6" class="py-1" v-if="activePO.updated_at !== activePO.created_at">
              <span class="text-grey mr-1">Last Update:</span>
              <span class="text-white font-weight-bold">{{ formatDateTime(activePO.updated_at) }}</span>
            </v-col>
            <v-col cols="12" sm="6" class="py-1">
              <span class="text-grey mr-1">Order Total:</span>
              <span class="text-primary font-weight-black">{{ formatCurrency(activePO.total_amount) }}</span>
            </v-col>
          </v-row>

          <v-divider class="mb-4"></v-divider>

          <!-- Items Table -->
          <h3 class="text-subtitle-1 font-weight-bold text-white mb-3">Order Items</h3>
          <v-card variant="outlined" class="rounded-xl border-card" v-if="loadingDetails">
            <div class="text-center py-6">
              <v-progress-circular indeterminate color="secondary"></v-progress-circular>
            </div>
          </v-card>
          
          <v-card variant="outlined" class="rounded-xl border-card" v-else>
            <v-table class="bg-transparent text-white">
              <thead>
                <tr>
                  <th class="text-left font-weight-bold text-grey-darken-1">Product</th>
                  <th class="text-left font-weight-bold text-grey-darken-1">SKU</th>
                  <th class="text-right font-weight-bold text-grey-darken-1">Cost Price</th>
                  <th class="text-right font-weight-bold text-grey-darken-1">Qty</th>
                  <th class="text-right font-weight-bold text-grey-darken-1">Subtotal</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="item in activePO.items" :key="item.id">
                  <td class="font-weight-semibold">{{ item.product_name }}</td>
                  <td class="text-grey">{{ item.product_sku }}</td>
                  <td class="text-right">{{ formatCurrency(item.unit_price) }}</td>
                  <td class="text-right font-weight-bold">{{ item.quantity }}</td>
                  <td class="text-right font-weight-black text-secondary">{{ formatCurrency(item.subtotal) }}</td>
                </tr>
              </tbody>
            </v-table>
          </v-card>
        </v-card-text>

        <!-- Actions -->
        <v-card-actions class="px-2 py-4">
          <!-- Pending order actions -->
          <template v-if="activePO.status === 'pending'">
            <v-btn
              rounded="lg"
              color="error"
              variant="tonal"
              prepend-icon="mdi-close-circle-outline"
              class="font-weight-bold mr-2"
              :loading="updatingStatus"
              @click="openStatusConfirm('cancelled')"
            >
              Cancel PO
            </v-btn>
            <v-btn
              rounded="lg"
              color="success"
              variant="elevated"
              prepend-icon="mdi-checkbox-marked-circle-outline"
              class="font-weight-bold text-white"
              :loading="updatingStatus"
              @click="openStatusConfirm('completed')"
            >
              Mark as Received
            </v-btn>
          </template>

          <!-- Completed order actions -->
          <template v-else-if="activePO.status === 'completed'">
            <v-btn
              rounded="lg"
              color="error"
              variant="tonal"
              prepend-icon="mdi-close-circle-outline"
              class="font-weight-bold"
              :loading="updatingStatus"
              @click="openStatusConfirm('cancelled')"
            >
              Cancel/Reverse PO
            </v-btn>
          </template>

          <v-spacer></v-spacer>
          
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="detailsDialog = false">
            Close
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Status Transition Confirm Dialog -->
    <v-dialog v-model="confirmDialog" max-width="450px" rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10" v-if="activePO">
        <v-card-title class="font-weight-black text-h5 text-white mb-2">
          {{ confirmAction === 'completed' ? 'Receive Purchase Order' : 'Cancel Purchase Order' }}
        </v-card-title>
        
        <v-card-text class="text-body-1 text-grey-darken-1 py-2">
          <div v-if="confirmAction === 'completed'">
            Are you sure you want to mark this purchase order <span class="font-weight-bold text-white">{{ activePO.invoice_number }}</span> as received?
            This will immediately increase product inventory levels by the order quantities.
          </div>
          <div v-else>
            Are you sure you want to cancel purchase order <span class="font-weight-bold text-white">{{ activePO.invoice_number }}</span>?
            <span v-if="activePO.status === 'completed'" class="text-error font-weight-bold d-block mt-2">
              WARNING: This order is already COMPLETED. Cancelling it will immediately decrease/reverse product inventory levels.
            </span>
          </div>
        </v-card-text>

        <v-card-actions class="px-2 py-4">
          <v-spacer></v-spacer>
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="confirmDialog = false" :disabled="updatingStatus">
            No, Back
          </v-btn>
          <v-btn
            rounded="lg"
            :color="confirmAction === 'completed' ? 'success' : 'error'"
            class="px-6 font-weight-bold"
            :loading="updatingStatus"
            @click="handleStatusUpdate"
          >
            Confirm
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import purchaseService from '../../services/purchaseService'
import supplierService from '../../services/supplierService'
import productService from '../../services/productService'
import {
  formatCurrency,
  formatDateTime
} from '../../utils/helpers'

const notification = useNotificationStore()

// State management
const purchases = ref([])
const totalItems = ref(0)
const loading = ref(false)
const saving = ref(false)
const loadingDetails = ref(false)
const updatingStatus = ref(false)

const page = ref(1)
const itemsPerPage = ref(10)
const search = ref('')
const selectedStatus = ref(null)
const selectedSupplier = ref(null)
let searchTimeout = null

// Select items sources
const suppliers = ref([])
const loadingSuppliers = ref(false)
const products = ref([])
const loadingProducts = ref(false)

// Dialogs State
const createDialog = ref(false)
const detailsDialog = ref(false)
const confirmDialog = ref(false)
const isFormValid = ref(false)
const form = ref(null)

const statusOptions = [
  { title: 'All Statuses', value: null },
  { title: 'Pending', value: 'pending' },
  { title: 'Completed', value: 'completed' },
  { title: 'Cancelled', value: 'cancelled' }
]

const createStatusOptions = [
  { title: 'Draft (Pending)', value: 'pending' },
  { title: 'Received (Completed)', value: 'completed' }
]

const defaultOrder = {
  supplier_id: null,
  invoice_number: '',
  status: 'completed',
  items: []
}

const newOrder = ref({ ...defaultOrder })

// Builder for current item adding to order list
const builderItem = ref({
  product: null,
  unit_price: 0,
  quantity: 1
})

const activePO = ref(null)
const confirmAction = ref(null) // 'completed' or 'cancelled'

// Table headers
const headers = [
  { title: 'PO Number', key: 'invoice_number', align: 'start', sortable: false },
  { title: 'Supplier', key: 'supplier_name', align: 'start', sortable: false },
  { title: 'Date', key: 'created_at', align: 'start', sortable: false },
  { title: 'Status', key: 'status', align: 'start', sortable: false },
  { title: 'Total Amount', key: 'total_amount', align: 'end', sortable: false },
  { title: 'Actions', key: 'actions', align: 'end', sortable: false }
]

const orderTotal = computed(() => {
  return newOrder.value.items.reduce((total, item) => total + (item.unit_price * item.quantity), 0)
})

// Lifecycle
onMounted(() => {
  fetchSuppliers()
  fetchProducts()
})

// Fetch supporting data
const fetchSuppliers = async () => {
  loadingSuppliers.value = true
  try {
    const response = await supplierService.list({ limit: 100 })
    if (response.data.success) {
      suppliers.value = response.data.data.items
    }
  } catch (error) {
    console.error('Failed to load suppliers dropdown list', error)
  } finally {
    loadingSuppliers.value = false
  }
}

const fetchProducts = async () => {
  loadingProducts.value = true
  try {
    const response = await productService.list({ limit: 100 })
    if (response.data.success) {
      products.value = response.data.data.items
    }
  } catch (error) {
    console.error('Failed to load products list', error)
  } finally {
    loadingProducts.value = false
  }
}

// Fetch main POs data
const fetchPurchases = async () => {
  loading.value = true
  try {
    const params = {
      page: page.value,
      limit: itemsPerPage.value,
      search: search.value || undefined,
      status: selectedStatus.value || undefined,
      supplier_id: selectedSupplier.value || undefined
    }
    const response = await purchaseService.list(params)
    if (response.data.success) {
      purchases.value = response.data.data.items
      totalItems.value = response.data.data.total
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to retrieve purchase orders.'
    notification.showError(msg)
  } finally {
    loading.value = false
  }
}

const onOptionsChange = (options) => {
  page.value = options.page
  itemsPerPage.value = options.itemsPerPage
  fetchPurchases()
}

const onFilterChange = () => {
  clearTimeout(searchTimeout)
  searchTimeout = setTimeout(() => {
    page.value = 1
    fetchPurchases()
  }, 400)
}

const clearFilters = () => {
  search.value = ''
  selectedStatus.value = null
  selectedSupplier.value = null
  page.value = 1
  fetchPurchases()
}

const getStatusColor = (status) => {
  if (!status) return 'grey'
  switch (status.toLowerCase()) {
    case 'pending': return 'warning'
    case 'completed': return 'success'
    case 'cancelled': return 'error'
    default: return 'grey'
  }
}

const getStatusLabel = (status) => {
  if (!status) return '-'
  switch (status.toLowerCase()) {
    case 'pending': return 'Pending'
    case 'completed': return 'Received'
    case 'cancelled': return 'Cancelled'
    default: return status
  }
}

// Builder actions
const onBuilderProductChange = (prod) => {
  if (prod) {
    builderItem.value.unit_price = prod.purchase_price || 0
    builderItem.value.quantity = 1
  }
}

const addBuilderItem = () => {
  const { product, unit_price, quantity } = builderItem.value
  if (!product) return

  // Check if item already exists in newOrder items list
  const existingIndex = newOrder.value.items.findIndex(item => item.product_id === product.id)
  if (existingIndex > -1) {
    newOrder.value.items[existingIndex].quantity += quantity
  } else {
    newOrder.value.items.push({
      product_id: product.id,
      product_name: product.name,
      product_sku: product.sku,
      unit_price: parseFloat(unit_price),
      quantity: parseInt(quantity)
    })
  }

  // Reset builder item input
  builderItem.value = {
    product: null,
    unit_price: 0,
    quantity: 1
  }
}

const removeBuilderItem = (index) => {
  newOrder.value.items.splice(index, 1)
}

// Dialog flows
const openCreateDialog = () => {
  newOrder.value = { ...defaultOrder, items: [] }
  builderItem.value = { product: null, unit_price: 0, quantity: 1 }
  createDialog.value = true
}

const closeCreateDialog = () => {
  createDialog.value = false
  newOrder.value = { ...defaultOrder, items: [] }
}

const openDetailsDialog = async (item) => {
  activePO.value = item
  detailsDialog.value = true
  loadingDetails.value = true
  try {
    const response = await purchaseService.get(item.id)
    if (response.data.success) {
      activePO.value = response.data.data
    }
  } catch (error) {
    notification.showError('Failed to load purchase order item details.')
  } finally {
    loadingDetails.value = false
  }
}

const openStatusConfirm = (action) => {
  confirmAction.value = action
  confirmDialog.value = true
}

// Save & Actions updates
const handleSave = async () => {
  saving.value = true
  try {
    const payload = {
      supplier_id: newOrder.value.supplier_id,
      invoice_number: newOrder.value.invoice_number || null,
      status: newOrder.value.status,
      items: newOrder.value.items.map(item => ({
        product_id: item.product_id,
        quantity: item.quantity,
        unit_price: item.unit_price
      }))
    }
    const response = await purchaseService.create(payload)
    if (response.data.success) {
      notification.showSuccess('Purchase Order created successfully!')
      closeCreateDialog()
      fetchPurchases()
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'An error occurred during purchase creation.'
    notification.showError(msg)
  } finally {
    saving.value = false
  }
}

const handleStatusUpdate = async () => {
  updatingStatus.value = true
  try {
    const response = await purchaseService.updateStatus(activePO.value.id, confirmAction.value)
    if (response.data.success) {
      notification.showSuccess(`Purchase Order status updated to ${getStatusLabel(confirmAction.value)}!`)
      activePO.value = response.data.data
      confirmDialog.value = false
      fetchPurchases()
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to update status.'
    notification.showError(msg)
  } finally {
    updatingStatus.value = false
  }
}
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}
.text-mono {
  font-family: monospace;
}
</style>
