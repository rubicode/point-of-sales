<template>
  <v-app>
    <!-- Navigation Sidebar Drawer -->
    <v-navigation-drawer v-model="drawer" class="border-right" elevation="1">
      <v-list class="py-4 px-3">
        <v-list-item class="mb-4">
          <template v-slot:prepend>
            <v-icon icon="mdi-hand-coin" color="primary" size="large" class="mr-2"></v-icon>
          </template>
          <v-list-item-title class="font-weight-black text-h6">
            <span class="text-indigo">ANTIGRAVITY</span> <span class="text-white">POS</span>
          </v-list-item-title>
        </v-list-item>

        <v-divider class="mb-4"></v-divider>

        <v-list-item
          v-for="item in menuItems"
          :key="item.title"
          :to="item.to"
          link
          color="primary"
          rounded="lg"
          class="mb-1"
        >
          <template v-slot:prepend>
            <v-icon :icon="item.icon"></v-icon>
          </template>
          <v-list-item-title class="font-weight-semibold">{{ item.title }}</v-list-item-title>
        </v-list-item>
      </v-list>

      <template v-slot:append>
        <div class="pa-4">
          <v-btn block color="error" variant="tonal" rounded="lg" prepend-icon="mdi-logout" @click="handleLogout">
            Logout
          </v-btn>
        </div>
      </template>
    </v-navigation-drawer>

    <!-- Top App Bar -->
    <v-app-bar elevation="1" class="border-bottom px-4">
      <v-app-bar-nav-icon @click="drawer = !drawer"></v-app-bar-nav-icon>

      <v-toolbar-title class="font-weight-bold text-h6 d-flex align-center">
        <v-icon icon="mdi-storefront" color="secondary" class="mr-2"></v-icon>
        <span class="text-white">{{ storeName }}</span>
      </v-toolbar-title>

      <v-spacer></v-spacer>

      <!-- Theme Switcher -->
      <v-btn icon @click="toggleTheme" class="mr-2">
        <v-icon :icon="theme.global.name.value === 'customDarkTheme' ? 'mdi-white-balance-sunny' : 'mdi-moon-waning-crescent'"></v-icon>
      </v-btn>

      <!-- Profile Menu -->
      <v-menu min-width="200px" rounded="lg" transition="scale-transition">
        <template v-slot:activator="{ props }">
          <v-btn icon v-bind="props">
            <v-avatar color="primary" size="36">
              <span class="text-subtitle-1 font-weight-bold text-white">{{ userInitials }}</span>
            </v-avatar>
          </v-btn>
        </template>
        <v-card class="pa-2 mt-1">
          <v-card-text>
            <div class="mx-auto text-center py-2">
              <v-avatar color="primary" class="mb-2" size="48">
                <span class="text-h6 font-weight-bold text-white">{{ userInitials }}</span>
              </v-avatar>
              <h3 class="font-weight-bold text-subtitle-1">{{ userName }}</h3>
              <p class="text-caption text-grey-darken-1 mt-1">{{ userEmail }}</p>
              <v-chip class="mt-2 text-capitalize" size="small" color="primary" label>{{ userRole }}</v-chip>
              <v-divider class="my-3"></v-divider>
              <v-btn variant="text" block rounded="md" color="error" prepend-icon="mdi-logout" @click="handleLogout">
                Logout
              </v-btn>
            </div>
          </v-card-text>
        </v-card>
      </v-menu>
    </v-app-bar>

    <!-- Content Viewport -->
    <v-main class="bg-background">
      <v-container fluid class="pa-6">
        <router-view v-slot="{ Component }">
          <v-fade-transition mode="out-in">
            <component :is="Component" />
          </v-fade-transition>
        </router-view>
      </v-container>
    </v-main>
  </v-app>
</template>

<script setup>
import { ref, computed } from 'vue'
import { useRouter } from 'vue-router'
import { useTheme } from 'vuetify'
import { useAuthStore } from '../stores/auth'

const router = useRouter()
const theme = useTheme()
const authStore = useAuthStore()
const drawer = ref(true)

const userName = computed(() => authStore.user?.name || 'User')
const userEmail = computed(() => authStore.user?.email || 'user@pos.com')
const userRole = computed(() => authStore.user?.role || 'cashier')
const storeName = computed(() => 'Grocery Store Store') // We can pull this dynamically if needed

const userInitials = computed(() => {
  const name = userName.value
  return name.split(' ').map(n => n[0]).join('').substring(0, 2).toUpperCase()
})

const menuItems = [
  { title: 'Dashboard', icon: 'mdi-view-dashboard-outline', to: '/' },
  { title: 'Categories', icon: 'mdi-shape-outline', to: '/categories' },
  { title: 'Products', icon: 'mdi-barcode-scan', to: '/products' },
  { title: 'Suppliers', icon: 'mdi-truck-delivery-outline', to: '/suppliers' },
  { title: 'Inventory', icon: 'mdi-package-variant-closed', to: '/inventory' },
  { title: 'Cashier System', icon: 'mdi-calculator', to: '/cashier' },
  { title: 'Expenses', icon: 'mdi-cash-register', to: '/expenses' },
  { title: 'Purchase Orders', icon: 'mdi-cart-arrow-down', to: '/purchases' },
  { title: 'Reports', icon: 'mdi-chart-line', to: '/reports' },
]

const toggleTheme = () => {
  theme.global.name.value = theme.global.name.value === 'customDarkTheme' ? 'customLightTheme' : 'customDarkTheme'
}

const handleLogout = async () => {
  await authStore.logout()
  router.push({ name: 'login' })
}
</script>

<style scoped>
.border-right {
  border-right: 1px solid rgb(var(--v-theme-border)) !important;
}

.border-bottom {
  border-bottom: 1px solid rgb(var(--v-theme-border)) !important;
}

.text-indigo {
  color: #6366f1;
}
</style>
