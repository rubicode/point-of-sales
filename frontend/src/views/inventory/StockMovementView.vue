<template>
  <div>
    <!-- Header Controls -->
    <div class="d-flex flex-column flex-sm-row justify-space-between align-start align-sm-center mb-6">
      <div>
        <h1 class="text-h4 font-weight-black text-white">Stock Movements</h1>
        <p class="text-subtitle-1 text-grey-darken-1">Audit log of all stock increases, reductions, and adjustments</p>
      </div>
      <v-btn
        color="primary"
        prepend-icon="mdi-package-variant-plus"
        rounded="lg"
        size="large"
        class="font-weight-bold mt-4 mt-sm-0"
        @click="openAdjustDialog"
      >
        Adjust Stock
      </v-btn>
    </div>

    <!-- Filters Bar Card -->
    <v-card class="rounded-xl border-card mb-6" elevation="2">
      <v-card-text class="py-4 px-6">
        <v-row align="center">
          <!-- Product filter -->
          <v-col cols="12" md="5" sm="8" class="py-1">
            <v-select
              v-model="selectedProduct"
              :items="products"
              item-title="name"
              item-value="id"
              label="Filter by Product"
              placeholder="Search product..."
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @update:model-value="onFilterChange"
            >
              <!-- Prepend SKU in selection list -->
              <template v-slot:item="{ props, item }">
                <v-list-item v-bind="props" :subtitle="item?.raw?.sku || '-'"></v-list-item>
              </template>
            </v-select>
          </v-col>

          <!-- Refresh & Clear -->
          <v-col cols="12" md="7" sm="4" class="d-flex justify-sm-end py-1">
            <v-btn icon="mdi-refresh" variant="text" color="grey-darken-1" class="mr-2" @click="fetchMovements"></v-btn>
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
        :items="movements"
        :items-length="totalItems"
        :loading="loading"
        :page="page"
        density="default"
        class="bg-transparent"
        @update:options="onOptionsChange"
      >
        <!-- Formatting Dates -->
        <template v-slot:item.created_at="{ item }">
          <span>{{ formatDate(item.created_at) }}</span>
        </template>

        <!-- Formatting Product Info -->
        <template v-slot:item.product_name="{ item }">
          <div class="d-flex flex-column">
            <span class="font-weight-medium text-white">{{ item.product_name || '-' }}</span>
            <span class="text-caption text-grey-darken-1" v-if="item.product_sku">
              SKU: {{ item.product_sku }}
            </span>
          </div>
        </template>

        <!-- Formatting Movement Type chips -->
        <template v-slot:item.movement_type="{ item }">
          <v-chip
            :color="item.movement_type === 'IN' ? 'success' : (item.movement_type === 'OUT' ? 'error' : 'warning')"
            size="small"
            class="font-weight-bold"
            label
          >
            {{ item.movement_type }}
          </v-chip>
        </template>

        <!-- Formatting Quantity (signed) -->
        <template v-slot:item.quantity="{ item }">
          <span
            :class="item.quantity > 0 ? 'text-success font-weight-bold' : 'text-error font-weight-bold'"
          >
            {{ item.quantity > 0 ? '+' : '' }}{{ item.quantity }}
          </span>
        </template>

        <!-- Formatting Reference Type -->
        <template v-slot:item.reference_type="{ item }">
          <v-chip size="x-small" color="primary" variant="tonal" class="text-capitalize" label>
            {{ item.reference_type }}
          </v-chip>
        </template>

        <!-- Formatting Description -->
        <template v-slot:item.description="{ item }">
          <span class="text-body-2 text-grey-lighten-1">{{ item.description || '-' }}</span>
        </template>

        <!-- Table Loading State -->
        <template v-slot:loading>
          <div class="text-center py-10">
            <v-progress-circular indeterminate color="primary" size="48"></v-progress-circular>
            <p class="text-subtitle-2 text-grey-darken-1 mt-4">Retrieving stock movement logs...</p>
          </div>
        </template>

        <!-- Empty State -->
        <template v-slot:no-data>
          <div class="text-center py-10">
            <v-icon icon="mdi-package-variant-closed" size="64" color="grey-darken-3" class="mb-3"></v-icon>
            <h3 class="text-h6 font-weight-bold text-white mb-1">No Movements Found</h3>
            <p class="text-subtitle-2 text-grey-darken-1 mb-4">
              {{ selectedProduct ? 'No stock logs record matching the chosen product.' : 'No stock adjustments have been made yet.' }}
            </p>
            <v-btn v-if="!selectedProduct" color="primary" rounded="lg" size="small" @click="openAdjustDialog">
              Adjust Stock
            </v-btn>
          </div>
        </template>
      </v-data-table-server>
    </v-card>

    <!-- Stock Adjust Dialog -->
    <v-dialog v-model="dialog" max-width="500px" persistent rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-2">Adjust Product Stock</v-card-title>
        
        <v-card-text class="pa-2">
          <v-form ref="form" v-model="isFormValid">
            <!-- Product selection -->
            <v-select
              v-model="editedItem.product_id"
              :items="products"
              item-title="name"
              item-value="id"
              label="Select Product"
              placeholder="Choose a product to adjust"
              variant="outlined"
              rounded="lg"
              required
              :rules="[v => !!v || 'Product is required']"
              class="mb-3"
            >
              <template v-slot:item="{ props, item }">
                <v-list-item v-bind="props" :subtitle="'SKU: ' + (item?.raw?.sku || '-') + ' | Current Stock: ' + (item?.raw?.stock ?? 0)"></v-list-item>
              </template>
            </v-select>

            <!-- Movement Type selection -->
            <v-select
              v-model="editedItem.movement_type"
              :items="['IN', 'OUT', 'ADJUSTMENT']"
              label="Adjustment Type"
              variant="outlined"
              rounded="lg"
              required
              :rules="[v => !!v || 'Type is required']"
              class="mb-3"
            ></v-select>

            <!-- Quantity input -->
            <v-text-field
              v-model.number="editedItem.quantity"
              type="number"
              :label="editedItem.movement_type === 'ADJUSTMENT' ? 'Quantity Change (Signed e.g. -5 or 10)' : 'Quantity (Positive number)'"
              placeholder="e.g. 10"
              variant="outlined"
              rounded="lg"
              required
              :rules="quantityRules"
              class="mb-3"
            ></v-text-field>

            <!-- Description -->
            <v-textarea
              v-model="editedItem.description"
              label="Notes / Reason"
              placeholder="e.g. Stock audit adjustment or damaged item"
              variant="outlined"
              rounded="lg"
              rows="3"
              class="mb-2"
            ></v-textarea>
          </v-form>
        </v-card-text>

        <v-card-actions class="px-2 py-4">
          <v-spacer></v-spacer>
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="closeDialog" :disabled="saving">
            Cancel
          </v-btn>
          <v-btn
            rounded="lg"
            color="primary"
            class="px-6 font-weight-bold"
            :loading="saving"
            :disabled="!isFormValid"
            @click="handleSave"
          >
            Submit
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<script setup>
import { ref, onMounted, computed } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import inventoryService from '../../services/inventoryService'
import productService from '../../services/productService'

const notification = useNotificationStore()

// State management
const movements = ref([])
const products = ref([])
const totalItems = ref(0)
const loading = ref(false)
const saving = ref(false)

const page = ref(1)
const itemsPerPage = ref(10)
const selectedProduct = ref(null)
let searchTimeout = null

// Form State
const dialog = ref(false)
const isFormValid = ref(false)
const form = ref(null)

const defaultItem = {
  product_id: null,
  movement_type: 'IN',
  quantity: null,
  description: '',
}

const editedItem = ref({ ...defaultItem })

// Table headers
const headers = [
  { title: 'Date & Time', key: 'created_at', align: 'start', sortable: false },
  { title: 'Product SKU & Name', key: 'product_name', align: 'start', sortable: false },
  { title: 'Type', key: 'movement_type', align: 'start', sortable: false },
  { title: 'Qty Change', key: 'quantity', align: 'start', sortable: false },
  { title: 'Ref Category', key: 'reference_type', align: 'start', sortable: false },
  { title: 'Description / Notes', key: 'description', align: 'start', sortable: false },
]

// Dynamic rules based on selection type
const quantityRules = computed(() => {
  return [
    (v) => v !== undefined && v !== null && v !== '' || 'Quantity is required',
    (v) => {
      const type = editedItem.value.movement_type
      const num = Number(v)
      if (!Number.isInteger(num)) return 'Quantity must be an integer'
      if (num === 0) return 'Quantity cannot be zero'
      if ((type === 'IN' || type === 'OUT') && num <= 0) {
        return 'Quantity must be greater than zero for IN or OUT actions'
      }
      return true
    }
  ]
})

// Load products for filters and selection dropdowns
const loadProducts = async () => {
  try {
    const res = await productService.list({ page: 1, limit: 100 })
    if (res.data.success) {
      products.value = res.data.data.items
    }
  } catch (error) {
    console.error('Failed to load products list', error)
  }
}

// Fetch stock movements
const fetchMovements = async () => {
  loading.value = true
  try {
    const params = {
      page: page.value,
      limit: itemsPerPage.value,
      product_id: selectedProduct.value || undefined,
    }
    const response = await inventoryService.list(params)
    if (response.data.success) {
      movements.value = response.data.data.items
      totalItems.value = response.data.data.total
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to fetch movements logs.'
    notification.showError(msg)
  } finally {
    loading.value = false
  }
}

// Actions & Event triggers
const onOptionsChange = (options) => {
  page.value = options.page
  itemsPerPage.value = options.itemsPerPage
  fetchMovements()
}

const onFilterChange = () => {
  clearTimeout(searchTimeout)
  searchTimeout = setTimeout(() => {
    page.value = 1
    fetchMovements()
  }, 400) // Debounce
}

const clearFilters = () => {
  selectedProduct.value = null
  page.value = 1
  fetchMovements()
}

// Dialog Actions
const openAdjustDialog = () => {
  loadProducts() // refresh options
  editedItem.value = { ...defaultItem }
  dialog.value = true
}

const closeDialog = () => {
  dialog.value = false
  setTimeout(() => {
    editedItem.value = { ...defaultItem }
    if (form.value) form.value.reset()
  }, 300)
}

// Save adjustment mutation
const handleSave = async () => {
  if (!isFormValid.value) return
  saving.value = true
  
  try {
    const payload = {
      product_id: editedItem.value.product_id,
      movement_type: editedItem.value.movement_type,
      quantity: parseInt(editedItem.value.quantity),
      description: editedItem.value.description || null,
    }

    const response = await inventoryService.adjust(payload)
    if (response.data.success) {
      notification.showSuccess('Stock adjusted successfully!')
      closeDialog()
      fetchMovements()
      loadProducts() // refresh current stock quantities in list dropdown
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'An error occurred during adjustment.'
    notification.showError(msg)
  } finally {
    saving.value = false
  }
}

// Formatting helpers
const formatDate = (dateString) => {
  if (!dateString) return '-'
  return new Date(dateString).toLocaleDateString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

onMounted(() => {
  loadProducts()
})
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}
</style>
