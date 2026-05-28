import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const routes = [
  {
    path: '/auth',
    component: () => import('../layouts/AuthLayout.vue'),
    children: [
      {
        path: 'login',
        name: 'login',
        component: () => import('../views/auth/LoginView.vue'),
        meta: { guestOnly: true }
      },
      {
        path: 'register',
        name: 'register',
        component: () => import('../views/auth/RegisterView.vue'),
        meta: { guestOnly: true }
      }
    ]
  },
  {
    path: '/',
    component: () => import('../layouts/DashboardLayout.vue'),
    meta: { requiresAuth: true },
    children: [
      {
        path: '',
        name: 'dashboard',
        component: () => import('../views/dashboard/DashboardView.vue')
      },
      {
        path: 'categories',
        name: 'categories',
        component: () => import('../views/categories/CategoryListView.vue')
      },
      {
        path: 'suppliers',
        name: 'suppliers',
        component: () => import('../views/suppliers/SupplierListView.vue')
      },
      {
        path: 'products',
        name: 'products',
        component: () => import('../views/products/ProductListView.vue')
      },
      {
        path: 'inventory',
        name: 'inventory',
        component: () => import('../views/inventory/StockMovementView.vue')
      },
      {
        path: 'cashier',
        name: 'cashier',
        component: () => import('../views/cashier/CashierView.vue')
      },
      {
        path: 'expenses',
        name: 'expenses',
        component: () => import('../views/expenses/ExpenseListView.vue')
      },
      {
        path: 'purchases',
        name: 'purchases',
        component: () => import('../views/purchases/PurchaseListView.vue')
      },
      {
        path: 'reports',
        name: 'reports',
        component: () => import('../views/reports/ReportDashboardView.vue')
      }
    ]
  },
  {
    path: '/:pathMatch(.*)*',
    redirect: '/'
  }
]

const router = createRouter({
  history: createWebHistory(),
  routes
})

router.beforeEach((to, from, next) => {
  const authStore = useAuthStore()
  const isAuthenticated = authStore.isAuthenticated

  if (to.meta.requiresAuth && !isAuthenticated) {
    next({ name: 'login' })
  } else if (to.meta.guestOnly && isAuthenticated) {
    next({ name: 'dashboard' })
  } else {
    next()
  }
})

export default router
