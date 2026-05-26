<template>
  <v-app>
    <v-main class="auth-container d-flex align-center justify-center">
      <!-- Glow effects for premium visual feel -->
      <div class="glow-circle-1"></div>
      <div class="glow-circle-2"></div>
      
      <v-container class="fill-height justify-center align-center z-index-1">
        <v-row justify="center" class="w-100">
          <v-col cols="12" sm="8" md="6" lg="4">
            <div class="logo-text text-center mb-6">
              <v-icon icon="mdi-hand-coin" size="large" color="primary" class="mr-2"></v-icon>
              <span class="font-weight-black text-h4 text-gradient">ANTIGRAVITY</span>
              <span class="font-weight-bold text-h4 text-white">POS</span>
            </div>
            
            <v-slide-y-transition mode="out-in">
              <router-view />
            </v-slide-y-transition>
          </v-col>
        </v-row>
      </v-container>
    </v-main>
  </v-app>
</template>

<style scoped>
.auth-container {
  background-color: #0b0f19;
  position: relative;
  overflow: hidden;
  height: 100vh;
}

.glow-circle-1 {
  position: absolute;
  top: -10%;
  left: -10%;
  width: 45vw;
  height: 45vw;
  background: radial-gradient(circle, rgba(99, 102, 241, 0.15) 0%, rgba(0, 0, 0, 0) 70%);
  filter: blur(80px);
  pointer-events: none;
}

.glow-circle-2 {
  position: absolute;
  bottom: -10%;
  right: -10%;
  width: 45vw;
  height: 45vw;
  background: radial-gradient(circle, rgba(14, 165, 233, 0.12) 0%, rgba(0, 0, 0, 0) 70%);
  filter: blur(80px);
  pointer-events: none;
}

.z-index-1 {
  position: relative;
  z-index: 1;
}

.text-gradient {
  background: linear-gradient(135deg, #6366f1 0%, #a855f7 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
}
</style>
