<template>
  <div>
    <!-- Header Controls -->
    <div class="d-flex flex-column flex-sm-row justify-space-between align-start align-sm-center mb-6">
      <div>
        <h1 class="text-h4 font-weight-black text-white">Operating Expenses</h1>
        <p class="text-subtitle-1 text-grey-darken-1">Manage utility bills, salaries, rents, and other operations costs</p>
      </div>
      <v-btn
        color="primary"
        prepend-icon="mdi-plus"
        rounded="lg"
        size="large"
        class="font-weight-bold mt-4 mt-sm-0"
        @click="openCreateDialog"
      >
        Record Expense
      </v-btn>
    </div>

    <!-- Filters Bar Card -->
    <v-card class="rounded-xl border-card mb-6" elevation="2">
      <v-card-text class="py-4 px-6">
        <v-row align="center">
          <!-- Search input -->
          <v-col cols="12" md="3" sm="6" class="py-1">
            <v-text-field
              v-model="search"
              placeholder="Search by notes..."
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
          <v-col cols="12" md="2" sm="6" class="py-1">
            <v-select
              v-model="selectedCategory"
              :items="expenseCategories"
              label="Category"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @update:model-value="onFilterChange"
            ></v-select>
          </v-col>

          <!-- Start Date -->
          <v-col cols="12" md="2" sm="6" class="py-1">
            <v-text-field
              v-model="startDate"
              type="date"
              label="Start Date"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @change="onFilterChange"
            ></v-text-field>
          </v-col>

          <!-- End Date -->
          <v-col cols="12" md="2" sm="6" class="py-1">
            <v-text-field
              v-model="endDate"
              type="date"
              label="End Date"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
              clearable
              @change="onFilterChange"
            ></v-text-field>
          </v-col>

          <!-- Actions -->
          <v-col cols="12" md="3" sm="12" class="d-flex justify-md-end py-1">
            <v-btn icon="mdi-refresh" variant="text" color="grey-darken-1" class="mr-2" @click="fetchExpenses"></v-btn>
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
        :items="expenses"
        :items-length="totalItems"
        :loading="loading"
        :page="page"
        density="default"
        class="bg-transparent"
        @update:options="onOptionsChange"
      >
        <!-- Formatting Dates -->
        <template v-slot:item.expense_date="{ item }">
          <span class="text-white font-weight-bold">{{ formatDate(item.expense_date) }}</span>
        </template>

        <!-- Formatting Category chips -->
        <template v-slot:item.category="{ item }">
          <v-chip :color="getCategoryColor(item.category)" size="small" class="text-uppercase font-weight-bold" label>
            {{ item.category }}
          </v-chip>
        </template>

        <!-- Formatting Amount -->
        <template v-slot:item.amount="{ item }">
          <span class="text-white font-weight-black">{{ formatCurrency(item.amount) }}</span>
        </template>

        <!-- Formatting Description -->
        <template v-slot:item.description="{ item }">
          <span class="text-body-2 text-grey-lighten-1">{{ item.description || '-' }}</span>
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
            <p class="text-subtitle-2 text-grey-darken-1 mt-4">Retrieving operating expenses...</p>
          </div>
        </template>

        <!-- Empty State -->
        <template v-slot:no-data>
          <div class="text-center py-10">
            <v-icon icon="mdi-cash-remove" size="64" color="grey-darken-3" class="mb-3"></v-icon>
            <h3 class="text-h6 font-weight-bold text-white mb-1">No Expenses Recorded</h3>
            <p class="text-subtitle-2 text-grey-darken-1 mb-4">
              {{ search || selectedCategory || startDate || endDate ? 'No expenses match your search filters.' : 'Record utility, rent, or salaries to see logs.' }}
            </p>
            <v-btn v-if="!search && !selectedCategory && !startDate && !endDate" color="primary" rounded="lg" size="small" @click="openCreateDialog">
              Record Expense
            </v-btn>
          </div>
        </template>
      </v-data-table-server>
    </v-card>

    <!-- Dialogs -->

    <!-- Add/Edit Dialog -->
    <v-dialog v-model="dialog" max-width="500px" persistent rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-2">
          {{ isEditMode ? 'Edit Expense' : 'Record Expense' }}
        </v-card-title>
        
        <v-card-text class="pa-2">
          <v-form ref="form" v-model="isFormValid">
            <!-- Category select -->
            <v-select
              v-model="editedItem.category"
              :items="expenseCategories"
              label="Expense Category"
              placeholder="Select category"
              variant="outlined"
              rounded="lg"
              required
              :rules="[v => !!v || 'Category is required']"
              class="mb-3"
            ></v-select>

            <v-row>
              <!-- Amount -->
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  v-model.number="editedItem.amount"
                  type="number"
                  label="Expense Amount"
                  placeholder="0.00"
                  variant="outlined"
                  rounded="lg"
                  prefix="Rp"
                  required
                  :rules="amountRules"
                  class="mb-3"
                ></v-text-field>
              </v-col>
              
              <!-- Date -->
              <v-col cols="12" sm="6" class="py-1">
                <v-text-field
                  v-model="editedItem.expense_date"
                  type="date"
                  label="Expense Date"
                  variant="outlined"
                  rounded="lg"
                  required
                  :rules="[v => !!v || 'Date is required']"
                  class="mb-3"
                ></v-text-field>
              </v-col>
            </v-row>

            <!-- Description -->
            <v-textarea
              v-model="editedItem.description"
              label="Notes / Description"
              placeholder="e.g. Paid electricity bill or employee salaries..."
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
            Save
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>

    <!-- Delete Confirmation Dialog -->
    <v-dialog v-model="deleteDialog" max-width="400px" rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-2">Delete Expense</v-card-title>
        <v-card-text class="text-body-1 text-grey-darken-1 py-2">
          Are you sure you want to delete this expense record of <span class="font-weight-bold text-white">{{ formatCurrency(editedItem.amount) }}</span>?
          This action will permanently remove it from operating expense summaries.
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
import { ref, nextTick } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import expenseService from '../../services/expenseService'
import {
  formatCurrency,
  formatDate,
  getCategoryColor
} from '../../utils/helpers'

const notification = useNotificationStore()

// State management
const expenses = ref([])
const totalItems = ref(0)
const loading = ref(false)
const saving = ref(false)
const deleting = ref(false)

const page = ref(1)
const itemsPerPage = ref(10)
const search = ref('')
const selectedCategory = ref(null)
const startDate = ref('')
const endDate = ref('')
let searchTimeout = null

// Form State
const dialog = ref(false)
const deleteDialog = ref(false)
const isEditMode = ref(false)
const isFormValid = ref(false)
const form = ref(null)

const expenseCategories = ['utility', 'rent', 'salary', 'other']

const getTodayDateString = () => {
  return new Date().toISOString().split('T')[0]
}

const defaultItem = {
  id: null,
  category: 'utility',
  amount: null,
  description: '',
  expense_date: getTodayDateString(),
}

const editedItem = ref({ ...defaultItem })

// Table headers
const headers = [
  { title: 'Date', key: 'expense_date', align: 'start', sortable: false },
  { title: 'Category', key: 'category', align: 'start', sortable: false },
  { title: 'Notes', key: 'description', align: 'start', sortable: false },
  { title: 'Amount', key: 'amount', align: 'start', sortable: false },
  { title: 'Actions', key: 'actions', align: 'end', sortable: false },
]

// Rules
const amountRules = [
  (v) => v !== undefined && v !== null && v !== '' || 'Amount is required',
  (v) => Number(v) > 0 || 'Amount must be greater than zero',
]

// Fetch data
const fetchExpenses = async () => {
  loading.value = true
  try {
    const params = {
      page: page.value,
      limit: itemsPerPage.value,
      search: search.value || undefined,
      category: selectedCategory.value || undefined,
      start_date: startDate.value || undefined,
      end_date: endDate.value || undefined,
    }
    const response = await expenseService.list(params)
    if (response.data.success) {
      expenses.value = response.data.data.items
      totalItems.value = response.data.data.total
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to fetch operating expenses logs.'
    notification.showError(msg)
  } finally {
    loading.value = false
  }
}

// Watchers / Hooks
const onOptionsChange = (options) => {
  page.value = options.page
  itemsPerPage.value = options.itemsPerPage
  fetchExpenses()
}

const onFilterChange = () => {
  clearTimeout(searchTimeout)
  searchTimeout = setTimeout(() => {
    page.value = 1
    fetchExpenses()
  }, 400) // Debounce
}

const clearFilters = () => {
  search.value = ''
  selectedCategory.value = null
  startDate.value = ''
  endDate.value = ''
  page.value = 1
  fetchExpenses()
}

let closeTimeoutId = null

// Dialog Actions
const openCreateDialog = () => {
  if (closeTimeoutId) {
    clearTimeout(closeTimeoutId)
    closeTimeoutId = null
  }
  isEditMode.value = false
  editedItem.value = { ...defaultItem, expense_date: getTodayDateString() }
  dialog.value = true
}

const openEditDialog = async (item) => {
  if (closeTimeoutId) {
    clearTimeout(closeTimeoutId)
    closeTimeoutId = null
  }
  isEditMode.value = true
  const rawItem = item.raw || item
  let formattedDate = rawItem.expense_date
  if (formattedDate && formattedDate.length >= 10) {
    formattedDate = formattedDate.substring(0, 10)
  }
  editedItem.value = { ...rawItem, expense_date: formattedDate }
  dialog.value = true
  await nextTick()
  if (form.value) {
    await form.value.validate()
  }
}

const openDeleteConfirm = (item) => {
  if (closeTimeoutId) {
    clearTimeout(closeTimeoutId)
    closeTimeoutId = null
  }
  editedItem.value = { ...item.raw || item }
  deleteDialog.value = true
}

const closeDialog = () => {
  dialog.value = false
  closeTimeoutId = setTimeout(() => {
    editedItem.value = { ...defaultItem }
    if (form.value) form.value.reset()
    closeTimeoutId = null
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
      category: editedItem.value.category,
      amount: parseFloat(editedItem.value.amount),
      description: editedItem.value.description || null,
      expense_date: editedItem.value.expense_date,
    }

    if (isEditMode.value) {
      const response = await expenseService.update(editedItem.value.id, payload)
      if (response.data.success) {
        notification.showSuccess('Expense record updated successfully!')
      }
    } else {
      const response = await expenseService.create(payload)
      if (response.data.success) {
        notification.showSuccess('Expense record created successfully!')
      }
    }
    
    closeDialog()
    fetchExpenses()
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
    await expenseService.delete(editedItem.value.id)
    notification.showSuccess('Expense record permanently deleted!')
    closeDeleteDialog()
    fetchExpenses()
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to delete expense record.'
    notification.showError(msg)
  } finally {
    deleting.value = false
  }
}


</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}
</style>
