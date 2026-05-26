<template>
  <v-card class="auth-card pa-8" rounded="xl" elevation="12">
    <div class="text-center mb-6">
      <h2 class="font-weight-black text-h5 text-white">Welcome Back</h2>
      <p class="text-subtitle-2 text-grey-darken-1 mt-1">Sign in to manage your retail business</p>
    </div>

    <v-form ref="form" v-model="isValid" @submit.prevent="handleSubmit">
      <v-text-field
        v-model="email"
        label="Email Address"
        placeholder="Enter your email"
        type="email"
        variant="outlined"
        prepend-inner-icon="mdi-email-outline"
        rounded="lg"
        required
        :rules="emailRules"
        class="mb-3"
      ></v-text-field>

      <v-text-field
        v-model="password"
        label="Password"
        placeholder="Enter your password"
        :type="showPassword ? 'text' : 'password'"
        variant="outlined"
        prepend-inner-icon="mdi-lock-outline"
        :append-inner-icon="showPassword ? 'mdi-eye-off-outline' : 'mdi-eye-outline'"
        @click:append-inner="showPassword = !showPassword"
        rounded="lg"
        required
        :rules="passwordRules"
        class="mb-4"
      ></v-text-field>

      <v-btn
        type="submit"
        block
        color="primary"
        size="large"
        rounded="lg"
        class="font-weight-bold py-3 mt-2"
        :loading="authStore.loading"
        :disabled="!isValid"
      >
        Sign In
      </v-btn>
    </v-form>

    <div class="text-center mt-6">
      <span class="text-caption text-grey-darken-1">Don't have an account? </span>
      <router-link :to="{ name: 'register' }" class="text-caption font-weight-bold text-indigo decoration-none">
        Register Store
      </router-link>
    </div>
  </v-card>
</template>

<script setup>
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../../stores/auth'

const router = useRouter()
const authStore = useAuthStore()

const form = ref(null)
const isValid = ref(false)
const email = ref('')
const password = ref('')
const showPassword = ref(false)

const emailRules = [
  (v) => !!v || 'Email is required',
  (v) => /.+@.+\..+/.test(v) || 'E-mail must be valid',
]

const passwordRules = [
  (v) => !!v || 'Password is required',
  (v) => v.length >= 6 || 'Password must be at least 6 characters',
]

const handleSubmit = async () => {
  if (!isValid.value) return
  
  const success = await authStore.login(email.value, password.value)
  if (success) {
    router.push({ name: 'dashboard' })
  }
}
</script>

<style scoped>
.auth-card {
  background: rgba(30, 41, 59, 0.7) !important;
  backdrop-filter: blur(12px) !important;
  border: 1px solid rgba(255, 255, 255, 0.05) !important;
}

.decoration-none {
  text-decoration: none;
}

.text-indigo {
  color: #6366f1;
}
</style>
