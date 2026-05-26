<template>
  <div>
    <!-- Header Controls -->
    <div class="d-flex flex-column flex-sm-row justify-space-between align-start align-sm-center mb-6">
      <div>
        <h1 class="text-h4 font-weight-black text-white">Products</h1>
        <p class="text-subtitle-1 text-grey-darken-1">Manage catalog catalog items, pricing, and stock thresholds</p>
      </div>
      <v-btn
        color="primary"
        prepend-icon="mdi-plus"
        rounded="lg"
        size="large"
        class="font-weight-bold mt-4 mt-sm-0"
        @click="openCreateDialog"
      >
        Add Product
      </v-btn>
    </div>

    <!-- Filters & Search Bar Card -->
    <v-card class="rounded-xl border-card mb-6" elevation="2">
      <v-card-text class="py-4 px-6">
        <v-row align="center">
          <!-- Search input -->
          <v-col cols="12" md="4" sm="6" class="py-1">
            <v-text-field
              v-model="search"
              placeholder="Search by SKU, barcode, name..."
              prepend-inner-icon="mdi-magnify"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @update:model-value="onFilterChange"
            ></v-text-field>
          </v-col>

          <!-- Category filter -->
          <v-col cols="12" md="3" sm="6" class="py-1">
            <v-select
              v-model="selectedCategory"
              :items="categories"
              item-title="name"
              item-value="id"
              label="Filter by Category"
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
              label="Filter by Supplier"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @update:model-value="onFilterChange"
            ></v-select>
          </v-col>

          <!-- Action buttons -->
          <v-col cols="12" md="2" sm="6" class="d-flex justify-end py-1">
            <v-btn icon="mdi-refresh" variant="text" color="grey-darken-1" class="mr-2" @click="fetchProducts"></v-btn>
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
        :items="products"
        :items-length="totalItems"
        :loading="loading"
        :page="page"
        density="default"
        class="bg-transparent"
        @update:options="onOptionsChange"
      >
        <!-- Formatting SKU/Barcode -->
        <template v-slot:item.sku="{ item }">
          <div class="d-flex flex-column">
            <span class="font-weight-bold text-white">{{ item.sku }}</span>
            <span class="text-caption text-grey-darken-1" v-if="item.barcode">
              <v-icon icon="mdi-barcode" size="small" class="mr-1"></v-icon>{{ item.barcode }}
            </span>
          </div>
        </template>

        <!-- Formatting Name/Description -->
        <template v-slot:item.name="{ item }">
          <div class="d-flex flex-column">
            <span class="font-weight-medium text-white">{{ item.name }}</span>
            <span class="text-caption text-grey-darken-1 text-truncate" style="max-width: 200px;" v-if="item.description">
              {{ item.description }}
            </span>
          </div>
        </template>

        <!-- Formatting Category & Supplier chips -->
        <template v-slot:item.category_name="{ item }">
          <v-chip v-if="item.category_name" size="small" color="secondary" variant="tonal" label>
            {{ item.category_name }}
          </v-chip>
          <span v-else class="text-grey-darken-2">-</span>
        </template>

        <template v-slot:item.supplier_name="{ item }">
          <span v-if="item.supplier_name" class="text-subtitle-2 text-grey-lighten-1">{{ item.supplier_name }}</span>
          <span v-else class="text-grey-darken-2">-</span>
        </template>

        <!-- Formatting Prices -->
        <template v-slot:item.purchase_price="{ item }">
          <span>{{ formatCurrency(item.purchase_price) }}</span>
        </template>

        <template v-slot:item.selling_price="{ item }">
          <span class="text-white font-weight-bold">{{ formatCurrency(item.selling_price) }}</span>
        </template>

        <!-- Formatting Stock (Highlighting low stock warnings) -->
        <template v-slot:item.stock="{ item }">
          <v-chip
            :color="item.stock <= item.min_stock ? 'error' : (item.stock <= item.min_stock + 10 ? 'warning' : 'success')"
            size="small"
            class="font-weight-bold"
            label
          >
            {{ item.stock }}
            <v-tooltip activator="parent" location="top" v-if="item.stock <= item.min_stock">
              Low Stock Warning! Threshold is {{ item.min_stock }}
            </v-tooltip>
          </v-chip>
        </template>

        <!-- Formatting Active Status -->
        <template v-slot:item.is_active="{ item }">
          <v-chip :color="item.is_active ? 'success' : 'grey'" size="x-small" class="text-uppercase" label>
            {{ item.is_active ? 'Active' : 'Inactive' }}
          </v-chip>
        </template>

        <!-- Custom Row Actions -->
        <template v-slot:item.actions="{ item }">
          <div class="d-flex justify-end">
            <v-btn
              icon="mdi-pencil-outline"
              variant="text"
              color="secondary"
              size="small"
              class="mr-1"
              @click="openEditDialog(item)"
            ></v-btn>
            <v-btn
              icon="mdi-delete-outline"
              variant="text"
              color="error"
              size="small"
              @click="openDeleteConfirm(item)"
            ></v-btn>
          </div>
        </template>

        <!-- Table Loading State -->
        <template v-slot:loading>
          <div class="text-center py-10">
            <v-progress-circular indeterminate color="primary" size="48"></v-progress-circular>
            <p class="text-subtitle-2 text-grey-darken-1 mt-4">Retrieving product catalog...</p>
          </div>
        </template>

        <!-- Empty State -->
        <template v-slot:no-data>
          <div class="text-center py-10">
            <v-icon icon="mdi-barcode-scan" size="64" color="grey-darken-3" class="mb-3"></v-icon>
            <h3 class="text-h6 font-weight-bold text-white mb-1">No Products Found</h3>
            <p class="text-subtitle-2 text-grey-darken-1 mb-4">
              {{ search || selectedCategory || selectedSupplier ? 'No products match your filter parameters.' : 'Start listing items in your grocery POS system catalog.' }}
            </p>
            <v-btn v-if="!search && !selectedCategory && !selectedSupplier" color="primary" rounded="lg" size="small" @click="openCreateDialog">
              Create Product
            </v-btn>
          </div>
        </template>
      </v-data-table-server>
    </v-card>

    <!-- Dialogs -->

    <!-- Add/Edit Dialog -->
    <v-dialog v-model="dialog" max-width="700px" persistent rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-2">
          {{ isEditMode ? 'Edit Product' : 'Create Product' }}
        </v-card-title>
        
        <v-card-text class="pa-2">
          <v-form ref="form" v-model="isFormValid">
            <v-row>
              <!-- Name -->
              <v-col cols="12" class="py-1">
                <v-text-field
                  v-model="editedItem.name"
                  label="Product Name"
                  placeholder="e.g. Indomie Goreng"
                  variant="outlined"
                  rounded="lg"
                  required
                  :rules="nameRules"
                ></v-text-field>
              </v-col>

              <!-- SKU & Barcode -->
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  v-model="editedItem.sku"
                  label="SKU Code"
                  placeholder="e.g. INDM-GRG"
                  variant="outlined"
                  rounded="lg"
                  required
                  :rules="skuRules"
                  :disabled="isEditMode"
                ></v-text-field>
              </v-col>
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  v-model="editedItem.barcode"
                  label="Barcode (Optional)"
                  placeholder="e.g. 07720921"
                  variant="outlined"
                  rounded="lg"
                  prepend-inner-icon="mdi-barcode"
                  :rules="barcodeRules"
                ></v-text-field>
              </v-col>

              <!-- Category & Supplier Selects -->
              <v-col cols="12" sm="6" class="py-1">
                <v-select
                  v-model="editedItem.category_id"
                  :items="categories"
                  item-title="name"
                  item-value="id"
                  label="Category"
                  placeholder="Select category"
                  variant="outlined"
                  rounded="lg"
                  clearable
                ></v-select>
              </v-col>
              <v-col cols="12" sm="6" class="py-1">
                <v-select
                  v-model="editedItem.supplier_id"
                  :items="suppliers"
                  item-title="name"
                  item-value="id"
                  label="Supplier"
                  placeholder="Select supplier"
                  variant="outlined"
                  rounded="lg"
                  clearable
                ></v-select>
              </v-col>

              <!-- Prices -->
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  v-model.number="editedItem.purchase_price"
                  type="number"
                  label="Purchase Price"
                  placeholder="0.00"
                  variant="outlined"
                  rounded="lg"
                  prefix="Rp"
                  required
                  :rules="priceRules"
                ></v-text-field>
              </v-col>
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  v-model.number="editedItem.selling_price"
                  type="number"
                  label="Selling Price"
                  placeholder="0.00"
                  variant="outlined"
                  rounded="lg"
                  prefix="Rp"
                  required
                  :rules="priceRules"
                ></v-text-field>
              </v-col>

              <!-- Min Stock & Active Switch -->
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  v-model.number="editedItem.min_stock"
                  type="number"
                  label="Minimum Stock Threshold"
                  placeholder="10"
                  variant="outlined"
                  rounded="lg"
                  required
                  :rules="minStockRules"
                ></v-text-field>
              </v-col>
              <v-col cols="12" sm="6" class="d-flex align-center py-1">
                <v-switch
                  v-model="editedItem.is_active"
                  color="primary"
                  label="Product is Available for Sale"
                  hide-details
                  inset
                ></v-switch>
              </v-col>

              <!-- Description -->
              <v-col cols="12" class="py-1">
                <v-textarea
                  v-model="editedItem.description"
                  label="Description (Optional)"
                  placeholder="Provide product details..."
                  variant="outlined"
                  rounded="lg"
                  rows="3"
                ></v-textarea>
              </v-col>
            </v-row>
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
            Save
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Delete Confirmation Dialog -->
    <v-dialog v-model="deleteDialog" max-width="400px" rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-2">Delete Product</v-card-title>
        <v-card-text class="text-body-1 text-grey-darken-1 py-2">
          Are you sure you want to delete product <span class="font-weight-bold text-white">"{{ editedItem.name }}"</span>?
          This action performs a soft delete and will hide this product from the POS catalog.
        </v-card-text>
        <v-card-actions class="px-2 py-4">
          <v-spacer></v-spacer>
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="closeDeleteDialog" :disabled="deleting">
            Cancel
          </v-btn>
          <v-btn
            rounded="lg"
            color="error"
            class="px-6 font-weight-bold"
            :loading="deleting"
            @click="handleDeleteConfirm"
          >
            Delete
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import productService from '../../services/productService'
import categoryService from '../../services/categoryService'
import supplierService from '../../services/supplierService'

const notification = useNotificationStore()

// Dropdowns lists
const categories = ref([])
const suppliers = ref([])

// State management
const products = ref([])
const totalItems = ref(0)
const loading = ref(false)
const saving = ref(false)
const deleting = ref(false)

const page = ref(1)
const itemsPerPage = ref(10)
const search = ref('')
const selectedCategory = ref(null)
const selectedSupplier = ref(null)
let searchTimeout = null

// Form State
const dialog = ref(false)
const deleteDialog = ref(false)
const isEditMode = ref(false)
const isFormValid = ref(false)
const form = ref(null)

const defaultItem = {
  id: null,
  category_id: null,
  supplier_id: null,
  sku: '',
  barcode: '',
  name: '',
  description: '',
  purchase_price: 0,
  selling_price: 0,
  min_stock: 10,
  is_active: true,
}

const editedItem = ref({ ...defaultItem })

// Table headers
const headers = [
  { title: 'SKU / Barcode', key: 'sku', align: 'start', sortable: false },
  { title: 'Product Name', key: 'name', align: 'start', sortable: false },
  { title: 'Category', key: 'category_name', align: 'start', sortable: false },
  { title: 'Supplier', key: 'supplier_name', align: 'start', sortable: false },
  { title: 'Purchase Price', key: 'purchase_price', align: 'start', sortable: false },
  { title: 'Selling Price', key: 'selling_price', align: 'start', sortable: false },
  { title: 'Stock', key: 'stock', align: 'start', sortable: false },
  { title: 'Status', key: 'is_active', align: 'start', sortable: false },
  { title: 'Actions', key: 'actions', align: 'end', sortable: false },
]

// Rules
const nameRules = [
  (v) => !!v || 'Product Name is required',
  (v) => v.length <= 150 || 'Name must be under 150 characters',
]
const skuRules = [
  (v) => !!v || 'SKU Code is required',
  (v) => v.length <= 50 || 'SKU must be under 50 characters',
]
const barcodeRules = [
  (v) => !v || v.length <= 50 || 'Barcode must be under 50 characters',
]
const priceRules = [
  (v) => v !== undefined && v !== null && v !== '' || 'Price is required',
  (v) => Number(v) >= 0 || 'Price cannot be negative',
]
const minStockRules = [
  (v) => v !== undefined && v !== null && v !== '' || 'Minimum stock is required',
  (v) => Number.isInteger(Number(v)) && Number(v) >= 0 || 'Minimum stock must be a positive integer',
]

// Load initial options
const loadDropdowns = async () => {
  try {
    const [catRes, supRes] = await Promise.all([
      categoryService.list({ page: 1, limit: 100 }),
      supplierService.list({ page: 1, limit: 100 })
    ])
    if (catRes.data.success) {
      categories.value = catRes.data.data.items
    }
    if (supRes.data.success) {
      suppliers.value = supRes.data.data.items
    }
  } catch (error) {
    console.error('Failed to load filters dropdowns', error)
  }
}

// Fetch products data
const fetchProducts = async () => {
  loading.value = true
  try {
    const params = {
      page: page.value,
      limit: itemsPerPage.value,
      search: search.value || undefined,
      category_id: selectedCategory.value || undefined,
      supplier_id: selectedSupplier.value || undefined,
    }
    const response = await productService.list(params)
    if (response.data.success) {
      products.value = response.data.data.items
      totalItems.value = response.data.data.total
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to fetch products list.'
    notification.showError(msg)
  } finally {
    loading.value = false
  }
}

// Actions & Event triggers
const onOptionsChange = (options) => {
  page.value = options.page
  itemsPerPage.value = options.itemsPerPage
  fetchProducts()
}

const onFilterChange = () => {
  clearTimeout(searchTimeout)
  searchTimeout = setTimeout(() => {
    page.value = 1
    fetchProducts()
  }, 400) // Debounce
}

const clearFilters = () => {
  search.value = ''
  selectedCategory.value = null
  selectedSupplier.value = null
  page.value = 1
  fetchProducts()
}

// Dialog Actions
const openCreateDialog = () => {
  isEditMode.value = false
  editedItem.value = { ...defaultItem }
  dialog.value = true
}

const openEditDialog = (item) => {
  isEditMode.value = true
  editedItem.value = { ...item }
  dialog.value = true
}

const openDeleteConfirm = (item) => {
  editedItem.value = { ...item }
  deleteDialog.value = true
}

const closeDialog = () => {
  dialog.value = false
  setTimeout(() => {
    editedItem.value = { ...defaultItem }
    if (form.value) form.value.reset()
  }, 300)
}

const closeDeleteDialog = () => {
  deleteDialog.value = false
  setTimeout(() => {
    editedItem.value = { ...defaultItem }
  }, 300)
}

// API Mutations
const handleSave = async () => {
  if (!isFormValid.value) return
  saving.value = true
  
  try {
    const payload = {
      category_id: editedItem.value.category_id || null,
      supplier_id: editedItem.value.supplier_id || null,
      sku: editedItem.value.sku,
      barcode: editedItem.value.barcode || null,
      name: editedItem.value.name,
      description: editedItem.value.description || null,
      purchase_price: parseFloat(editedItem.value.purchase_price),
      selling_price: parseFloat(editedItem.value.selling_price),
      min_stock: parseInt(editedItem.value.min_stock),
      is_active: editedItem.value.is_active,
    }

    if (isEditMode.value) {
      const response = await productService.update(editedItem.value.id, payload)
      if (response.data.success) {
        notification.showSuccess('Product updated successfully!')
      }
    } else {
      const response = await productService.create(payload)
      if (response.data.success) {
        notification.showSuccess('Product created successfully!')
      }
    }
    
    closeDialog()
    fetchProducts()
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'An error occurred during save.'
    notification.showError(msg)
  } finally {
    saving.value = false
  }
}

const handleDeleteConfirm = async () => {
  deleting.value = true
  try {
    await productService.delete(editedItem.value.id)
    notification.showSuccess('Product soft-deleted successfully!')
    closeDeleteDialog()
    fetchProducts()
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to delete product.'
    notification.showError(msg)
  } finally {
    deleting.value = false
  }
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

onMounted(() => {
  loadDropdowns()
})
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}
</style>
