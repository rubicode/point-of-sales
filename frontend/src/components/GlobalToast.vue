<template>
  <v-snackbar
    v-model="notification.show"
    :color="notification.color"
    :timeout="notification.timeout"
    location="top"
    rounded="lg"
    elevation="4"
    transition="slide-y-transition"
  >
    <div class="d-flex align-center font-weight-medium text-subtitle-2 px-2 py-1">
      <v-icon :icon="iconName" class="mr-3" size="large"></v-icon>
      {{ notification.message }}
    </div>
    
    <template v-slot:actions>
      <v-btn icon="mdi-close" variant="text" size="small" @click="notification.hideToast"></v-btn>
    </template>
  </v-snackbar>
</template>

<script setup>
import { computed } from 'vue'
import { useNotificationStore } from '../stores/notification'

const notification = useNotificationStore()

const iconName = computed(() => {
  switch (notification.color) {
    case 'success':
      return 'mdi-check-circle-outline'
    case 'error':
      return 'mdi-alert-circle-outline'
    case 'warning':
      return 'mdi-alert-outline'
    case 'info':
      return 'mdi-information-outline'
    default:
      return 'mdi-bell-outline'
  }
})
</script>
