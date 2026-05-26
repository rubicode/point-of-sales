<template>
  <div>
    <!-- Header Controls -->
    <div class="d-flex flex-column flex-sm-row justify-space-between align-start align-sm-center mb-6">
      <div>
        <h1 class="text-h4 font-weight-black text-white">Categories</h1>
        <p class="text-subtitle-1 text-grey-darken-1">Organize your products into catalog departments</p>
      </div>
      <v-btn
        color="primary"
        prepend-icon="mdi-plus"
        rounded="lg"
        size="large"
        class="font-weight-bold mt-4 mt-sm-0"
        @click="openCreateDialog"
      >
        Add Category
      </v-btn>
    </div>

    <!-- Main Table Container Card -->
    <v-card class="rounded-xl border-card" elevation="2">
      <!-- Search and Filters Bar -->
      <v-card-title class="d-flex align-center py-4 px-6">
        <v-text-field
          v-model="search"
          placeholder="Search categories..."
          prepend-inner-icon="mdi-magnify"
          variant="outlined"
          density="compact"
          rounded="lg"
          hide-details
          class="max-width-search"
          @update:model-value="onSearchChange"
          clearable
        ></v-text-field>
        <v-spacer></v-spacer>
        <v-btn icon="mdi-refresh" variant="text" color="grey-darken-1" @click="fetchCategories"></v-btn>
      </v-card-title>

      <v-divider></v-divider>

      <!-- Data Table -->
      <v-data-table-server
        v-model:items-per-page="itemsPerPage"
        :headers="headers"
        :items="categories"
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

        <!-- Custom Row Actions -->
        <template v-slot:item.actions="{ item }">
          <div class="d-flex">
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
            <p class="text-subtitle-2 text-grey-darken-1 mt-4">Retrieving categories catalog...</p>
          </div>
        </template>

        <!-- Empty State -->
        <template v-slot:no-data>
          <div class="text-center py-10">
            <v-icon icon="mdi-shape-outline" size="64" color="grey-darken-3" class="mb-3"></v-icon>
            <h3 class="text-h6 font-weight-bold text-white mb-1">No Categories Found</h3>
            <p class="text-subtitle-2 text-grey-darken-1 mb-4">
              {{ search ? 'No categories match your search criteria.' : 'Start by creating your first product category.' }}
            </p>
            <v-btn v-if="!search" color="primary" rounded="lg" size="small" @click="openCreateDialog">
              Create Category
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
          {{ isEditMode ? 'Edit Category' : 'Create Category' }}
        </v-card-title>
        
        <v-card-text class="pa-2">
          <v-form ref="form" v-model="isFormValid">
            <v-text-field
              v-model="editedItem.name"
              label="Category Name"
              placeholder="e.g. Beverages"
              variant="outlined"
              rounded="lg"
              required
              :rules="nameRules"
              class="mb-3"
            ></v-text-field>

            <v-textarea
              v-model="editedItem.description"
              label="Description (Optional)"
              placeholder="Provide a brief description of the category..."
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
        <v-card-title class="font-weight-black text-h5 text-white mb-2">Delete Category</v-card-title>
        <v-card-text class="text-body-1 text-grey-darken-1 py-2">
          Are you sure you want to delete category <span class="font-weight-bold text-white">"{{ editedItem.name }}"</span>?
          This action performs a soft delete and will hide this category from listings.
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
import { ref, watch } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import categoryService from '../../services/categoryService'

const notification = useNotificationStore()

// State management
const categories = ref([])
const totalItems = ref(0)
const loading = ref(false)
const saving = ref(false)
const deleting = ref(false)

const page = ref(1)
const itemsPerPage = ref(10)
const search = ref('')
let searchTimeout = null

// Form State
const dialog = ref(false)
const deleteDialog = ref(false)
const isEditMode = ref(false)
const isFormValid = ref(false)
const form = ref(null)

const defaultItem = {
  id: null,
  name: '',
  description: '',
}

const editedItem = ref({ ...defaultItem })

// Table headers
const headers = [
  { title: 'Category Name', key: 'name', align: 'start', sortable: false },
  { title: 'Description', key: 'description', align: 'start', sortable: false },
  { title: 'Created At', key: 'created_at', align: 'start', sortable: false },
  { title: 'Actions', key: 'actions', align: 'end', sortable: false },
]

// Rules
const nameRules = [
  (v) => !!v || 'Category Name is required',
  (v) => v.length <= 100 || 'Name must be under 100 characters',
]

// Fetch data
const fetchCategories = async () => {
  loading.value = true
  try {
    const params = {
      page: page.value,
      limit: itemsPerPage.value,
      search: search.value || undefined,
    }
    const response = await categoryService.list(params)
    if (response.data.success) {
      categories.value = response.data.data.items
      totalItems.value = response.data.data.total
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to fetch categories list.'
    notification.showError(msg)
  } finally {
    loading.value = false
  }
}

// Watchers / Hooks
const onOptionsChange = (options) => {
  page.value = options.page
  itemsPerPage.value = options.itemsPerPage
  fetchCategories()
}

const onSearchChange = () => {
  clearTimeout(searchTimeout)
  searchTimeout = setTimeout(() => {
    page.value = 1
    fetchCategories()
  }, 400) // Debounce search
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
      name: editedItem.value.name,
      description: editedItem.value.description || null,
    }

    if (isEditMode.value) {
      const response = await categoryService.update(editedItem.value.id, payload)
      if (response.data.success) {
        notification.showSuccess('Category updated successfully!')
      }
    } else {
      const response = await categoryService.create(payload)
      if (response.data.success) {
        notification.showSuccess('Category created successfully!')
      }
    }
    
    closeDialog()
    fetchCategories()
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
    await categoryService.delete(editedItem.value.id)
    notification.showSuccess('Category soft-deleted successfully!')
    closeDeleteDialog()
    fetchCategories()
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to delete category.'
    notification.showError(msg)
  } finally {
    deleting.value = false
  }
}

// Helper formatting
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
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}

.max-width-search {
  max-width: 320px;
}
</style>
