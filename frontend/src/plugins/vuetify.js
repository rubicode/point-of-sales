import 'vuetify/styles'
import { createVuetify } from 'vuetify'
import * as components from 'vuetify/components'
import * as directives from 'vuetify/directives'
import '@mdi/font/css/materialdesignicons.css'

const customDarkTheme = {
  dark: true,
  colors: {
    background: '#0f172a',      // Slate 900
    surface: '#1e293b',         // Slate 800
    'surface-variant': '#334155',// Slate 700
    primary: '#6366f1',         // Indigo 500
    'primary-darken-1': '#4f46e5',
    secondary: '#0ea5e9',       // Sky 500
    accent: '#8b5cf6',          // Violet 500
    error: '#f43f5e',           // Rose 500
    info: '#3b82f6',            // Blue 500
    success: '#10b981',         // Emerald 500
    warning: '#f59e0b',         // Amber 500
    border: '#334155',
  },
}

const customLightTheme = {
  dark: false,
  colors: {
    background: '#f8fafc',      // Slate 50
    surface: '#ffffff',
    'surface-variant': '#f1f5f9',// Slate 100
    primary: '#4f46e5',         // Indigo 600
    'primary-darken-1': '#3730a3',
    secondary: '#0284c7',       // Sky 600
    accent: '#7c3aed',          // Violet 600
    error: '#e11d48',           // Rose 600
    info: '#2563eb',            // Blue 600
    success: '#059669',         // Emerald 600
    warning: '#d97706',         // Amber 600
    border: '#e2e8f0',
  },
}

export default createVuetify({
  components,
  directives,
  theme: {
    defaultTheme: 'customDarkTheme',
    themes: {
      customDarkTheme,
      customLightTheme,
    },
  },
})
