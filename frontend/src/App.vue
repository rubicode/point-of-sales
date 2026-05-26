<template>
  <v-app>
    <router-view />
    <GlobalToast />
  </v-app>
</template>

<script setup>
import GlobalToast from './components/GlobalToast.vue'
</script>
