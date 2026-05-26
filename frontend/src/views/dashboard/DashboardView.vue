<template>
  <div>
    <!-- Welcome Header -->
    <div class="mb-6">
      <h1 class="text-h4 font-weight-black text-white">Dashboard</h1>
      <p class="text-subtitle-1 text-grey-darken-1">Welcome back, {{ userName }}! Here is what is happening today.</p>
    </div>

    <!-- Quick Stat Cards -->
    <v-row class="mb-6">
      <v-col cols="12" sm="6" md="3" v-for="card in statCards" :key="card.title">
        <v-card class="pa-4 rounded-xl border-card" elevation="2">
          <div class="d-flex align-center justify-space-between mb-3">
            <span class="text-subtitle-2 font-weight-bold text-grey-darken-1">{{ card.title }}</span>
            <v-avatar :color="card.color + '-lighten-4'" size="40">
              <v-icon :icon="card.icon" :color="card.color" size="default"></v-icon>
            </v-avatar>
          </div>
          <h2 class="text-h5 font-weight-black text-white mb-1">{{ card.value }}</h2>
          <span class="text-caption text-success font-weight-semibold">
            <v-icon icon="mdi-trending-up" size="small" class="mr-1"></v-icon>
            {{ card.trend }}
          </span>
        </v-card>
      </v-col>
    </v-row>

    <!-- Welcome Card Info -->
    <v-card class="pa-6 rounded-xl border-card mb-6" elevation="2">
      <v-row align="center">
        <v-col cols="12" md="8">
          <h2 class="text-h5 font-weight-bold text-white mb-2">Welcome to your SaaS POS Monolith MVP!</h2>
          <p class="text-body-1 text-grey-darken-1 mb-4">
            You've successfully deployed the foundational architecture of your high-performance modular monolith.
            The JWT auth state, multi-tenant boundaries, error tracing, and Category CRUD systems are fully operational.
          </p>
          <v-btn color="primary" rounded="lg" prepend-icon="mdi-shape-outline" :to="{ name: 'categories' }">
            Manage Categories
          </v-btn>
        </v-col>
        <v-col cols="12" md="4" class="text-center d-none d-md-block">
          <v-icon icon="mdi-rocket-launch-outline" size="150" color="primary" class="opacity-80"></v-icon>
        </v-col>
      </v-row>
    </v-card>
  </div>
</template>

<script setup>
import { computed } from 'vue'
import { useAuthStore } from '../../stores/auth'

const authStore = useAuthStore()
const userName = computed(() => authStore.user?.name || 'Administrator')

const statCards = [
  { title: 'Today\'s Sales', value: '$0.00', icon: 'mdi-cash-multiple', color: 'primary', trend: '+0% since yesterday' },
  { title: 'New Customers', value: '0', icon: 'mdi-account-group-outline', color: 'secondary', trend: '+0% this week' },
  { title: 'Active Products', value: '0', icon: 'mdi-barcode', color: 'accent', trend: 'Up to date' },
  { title: 'Low Stock Alerts', value: '0', icon: 'mdi-alert-circle-outline', color: 'error', trend: 'Healthy inventory' }
]
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}

.opacity-80 {
  opacity: 0.8;
}
</style>
