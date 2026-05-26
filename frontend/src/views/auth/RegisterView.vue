<template>
  <v-card class="auth-card pa-8" rounded="xl" elevation="12">
    <div class="text-center mb-6">
      <h2 class="font-weight-black text-h5 text-white">Create an Account</h2>
      <p class="text-subtitle-2 text-grey-darken-1 mt-1">Register your store to launch your SaaS POS</p>
    </div>

    <v-form ref="form" v-model="isValid" @submit.prevent="handleSubmit">
      <v-text-field
        v-model="storeName"
        label="Store Name"
        placeholder="e.g. Fresh Mart Grocery"
        type="text"
        variant="outlined"
        prepend-inner-icon="mdi-storefront-outline"
        rounded="lg"
        required
        :rules="storeNameRules"
        class="mb-3"
      ></v-text-field>

      <v-text-field
        v-model="name"
        label="Your Full Name"
        placeholder="Enter your name"
        type="text"
        variant="outlined"
        prepend-inner-icon="mdi-account-outline"
        rounded="lg"
        required
        :rules="nameRules"
        class="mb-3"
      ></v-text-field>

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
        placeholder="Enter a secure password"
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
        Create Store & Account
      </v-btn>
    </v-form>

    <div class="text-center mt-6">
      <span class="text-caption text-grey-darken-1">Already have an account? </span>
      <router-link :to="{ name: 'login' }" class="text-caption font-weight-bold text-indigo decoration-none">
        Sign In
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
const storeName = ref('')
const name = ref('')
const email = ref('')
const password = ref('')
const showPassword = ref(false)

const storeNameRules = [
  (v) => !!v || 'Store name is required',
  (v) => v.length >= 2 || 'Store name must be at least 2 characters',
]

const nameRules = [
  (v) => !!v || 'Name is required',
  (v) => v.length >= 2 || 'Name must be at least 2 characters',
]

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
  
  const success = await authStore.register(storeName.value, name.value, email.value, password.value)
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
