import { defineStore } from 'pinia'

export const useNotificationStore = defineStore('notification', {
  state: () => ({
    show: false,
    message: '',
    color: 'success',
    timeout: 3000,
  }),
  actions: {
    showToast(message, color = 'success', timeout = 3000) {
      this.message = message
      this.color = color
      this.timeout = timeout
      this.show = true
    },
    showSuccess(message) {
      this.showToast(message, 'success')
    },
    showError(message) {
      this.showToast(message, 'error', 4000)
    },
    showWarning(message) {
      this.showToast(message, 'warning')
    },
    showInfo(message) {
      this.showToast(message, 'info')
    },
    hideToast() {
      this.show = false
    },
  },
})
