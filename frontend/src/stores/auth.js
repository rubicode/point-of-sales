import { defineStore } from 'pinia'
import axios from 'axios'
import { useNotificationStore } from './notification'

const apiBaseUrl = import.meta.env.VITE_API_BASE_URL === '/' ? '' : (import.meta.env.VITE_API_BASE_URL || 'http://127.0.0.1:8080')

export const useAuthStore = defineStore('auth', {
  state: () => ({
    user: JSON.parse(localStorage.getItem('user')) || null,
    token: localStorage.getItem('token') || null,
    refreshToken: localStorage.getItem('refresh_token') || null,
    loading: false,
  }),
  getters: {
    isAuthenticated: (state) => !!state.token,
    isAdmin: (state) => state.user?.role === 'admin',
    storeId: (state) => state.user?.store_id || null,
  },
  actions: {
    setUser(user) {
      this.user = user
      localStorage.setItem('user', JSON.stringify(user))
    },
    setTokens(token, refreshToken) {
      this.token = token
      this.refreshToken = refreshToken
      localStorage.setItem('token', token)
      localStorage.setItem('refresh_token', refreshToken)
    },
    clearAuth() {
      this.user = null
      this.token = null
      this.refreshToken = null
      localStorage.removeItem('user')
      localStorage.removeItem('token')
      localStorage.removeItem('refresh_token')
    },
    async login(email, password) {
      const notification = useNotificationStore()
      this.loading = true
      try {
        const response = await axios.post(`${apiBaseUrl}/api/auth/login`, { email, password })
        if (response.data.success) {
          const { access_token, refresh_token, user } = response.data.data
          this.setTokens(access_token, refresh_token)
          this.setUser(user)
          notification.showSuccess(`Welcome back, ${user.name}!`)
          return true
        }
      } catch (error) {
        const msg = error.response?.data?.error?.message || 'Login failed. Please check your credentials.'
        notification.showError(msg)
        return false
      } finally {
        this.loading = false
      }
    },
    async register(storeName, name, email, password) {
      const notification = useNotificationStore()
      this.loading = true
      try {
        const response = await axios.post(`${apiBaseUrl}/api/auth/register`, {
          store_name: storeName,
          name,
          email,
          password
        })
        if (response.data.success) {
          const { access_token, refresh_token, user } = response.data.data
          this.setTokens(access_token, refresh_token)
          this.setUser(user)
          notification.showSuccess('Account and store registered successfully!')
          return true
        }
      } catch (error) {
        const msg = error.response?.data?.error?.message || 'Registration failed.'
        notification.showError(msg)
        return false
      } finally {
        this.loading = false
      }
    },
    async logout() {
      try {
        const { default: api } = await import('../services/api')
        await api.post('/api/auth/logout')
      } catch (error) {
        console.error('Failed to notify backend of logout:', error)
      } finally {
        this.clearAuth()
        useNotificationStore().showInfo('You have logged out successfully.')
      }
    },
    async refreshAccessToken() {
      if (!this.refreshToken) return false
      try {
        const response = await axios.post(`${apiBaseUrl}/api/auth/refresh`, {
          refresh_token: this.refreshToken
        })
        if (response.data.success) {
          const { access_token, refresh_token, user } = response.data.data
          this.setTokens(access_token, refresh_token)
          this.setUser(user)
          return true
        }
      } catch (error) {
        this.clearAuth()
        return false
      }
      return false
    }
  }
})
