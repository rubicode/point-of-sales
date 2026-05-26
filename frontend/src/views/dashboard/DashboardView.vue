<template>
  <div>
    <!-- Header controls -->
    <div class="d-flex flex-column flex-sm-row justify-space-between align-start align-sm-center mb-6">
      <div>
        <h1 class="text-h4 font-weight-black text-white">Dashboard Overview</h1>
        <p class="text-subtitle-1 text-grey-darken-1">Welcome back, {{ userName }}! Here is what is happening in your store.</p>
      </div>
      <v-btn
        color="primary"
        prepend-icon="mdi-refresh"
        rounded="lg"
        class="font-weight-bold mt-4 mt-sm-0"
        @click="loadReportData"
        :loading="loading"
      >
        Refresh Data
      </v-btn>
    </div>

    <!-- Loading State -->
    <div v-if="loading && !report" class="text-center py-16">
      <v-progress-circular indeterminate color="primary" size="64"></v-progress-circular>
      <p class="text-subtitle-1 text-grey-darken-1 mt-4">Generating store dashboard analytics...</p>
    </div>

    <div v-else-if="report">
      <!-- 1. KPI Cards Grid -->
      <v-row class="mb-6">
        <!-- Today's Sales -->
        <v-col cols="12" sm="6" lg="3">
          <v-card class="rounded-xl border-card pa-4" elevation="2">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-subtitle-2 text-grey-darken-1 font-weight-bold">TODAY'S SALES</span>
              <v-avatar color="indigo-lighten-5" size="36">
                <v-icon icon="mdi-cash" color="indigo"></v-icon>
              </v-avatar>
            </div>
            <h2 class="text-h5 font-weight-black text-white mb-1">
              {{ formatCurrency(report.today_sales) }}
            </h2>
            <div class="text-caption text-grey-darken-1 font-weight-medium">
              {{ report.today_transactions }} checkouts today
            </div>
          </v-card>
        </v-col>

        <!-- Month's Sales -->
        <v-col cols="12" sm="6" lg="3">
          <v-card class="rounded-xl border-card pa-4" elevation="2">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-subtitle-2 text-grey-darken-1 font-weight-bold">MONTH'S REVENUE</span>
              <v-avatar color="blue-lighten-5" size="36">
                <v-icon icon="mdi-currency-usd" color="blue"></v-icon>
              </v-avatar>
            </div>
            <h2 class="text-h5 font-weight-black text-white mb-1">
              {{ formatCurrency(report.month_sales) }}
            </h2>
            <div class="text-caption text-grey-darken-1 font-weight-medium">
              {{ report.month_transactions }} checkouts this month
            </div>
          </v-card>
        </v-col>

        <!-- Month's Expenses -->
        <v-col cols="12" sm="6" lg="3">
          <v-card class="rounded-xl border-card pa-4" elevation="2">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-subtitle-2 text-grey-darken-1 font-weight-bold">MONTH'S OPERATING COSTS</span>
              <v-avatar color="red-lighten-5" size="36">
                <v-icon icon="mdi-cash-register" color="red"></v-icon>
              </v-avatar>
            </div>
            <h2 class="text-h5 font-weight-black text-white mb-1">
              {{ formatCurrency(report.month_expenses) }}
            </h2>
            <div class="text-caption text-grey-darken-1 font-weight-medium">
              Includes utilities, rents, & salaries
            </div>
          </v-card>
        </v-col>

        <!-- Estimated Net Income -->
        <v-col cols="12" sm="6" lg="3">
          <v-card class="rounded-xl border-card pa-4" elevation="2">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-subtitle-2 text-grey-darken-1 font-weight-bold">EST. NET INCOME</span>
              <v-avatar :color="netIncome >= 0 ? 'green-lighten-5' : 'red-lighten-5'" size="36">
                <v-icon :icon="netIncome >= 0 ? 'mdi-trending-up' : 'mdi-trending-down'" :color="netIncome >= 0 ? 'green' : 'red'"></v-icon>
              </v-avatar>
            </div>
            <h2
              class="text-h5 font-weight-black mb-1"
              :class="netIncome >= 0 ? 'text-success' : 'text-error'"
            >
              {{ formatCurrency(netIncome) }}
            </h2>
            <div class="text-caption text-grey-darken-1 font-weight-medium">
              Month's Sales - Operating costs
            </div>
          </v-card>
        </v-col>
      </v-row>

      <!-- 2. Charts and Lists Grid -->
      <v-row class="mb-6">
        <!-- Sales Trend Line Chart (8/12 width) -->
        <v-col cols="12" lg="8">
          <v-card class="rounded-xl border-card h-100" elevation="2">
            <v-card-title class="py-4 px-6 d-flex align-center">
              <v-icon icon="mdi-chart-areaspline" color="primary" class="mr-2"></v-icon>
              <span class="font-weight-black text-white">Daily Sales Trend (Last 30 Days)</span>
            </v-card-title>
            <v-divider></v-divider>
            
            <v-card-text class="pa-6">
              <!-- Custom SVG Chart -->
              <div v-if="report.daily_sales.length > 0" class="chart-container">
                <svg viewBox="0 0 600 220" class="w-100 h-100">
                  <defs>
                    <!-- Background Area Gradient -->
                    <linearGradient id="chartGradient" x1="0" y1="0" x2="0" y2="1">
                      <stop offset="0%" stop-color="#6366f1" stop-opacity="0.3"></stop>
                      <stop offset="100%" stop-color="#6366f1" stop-opacity="0.0"></stop>
                    </linearGradient>
                  </defs>

                  <!-- Y-Axis Grid Lines -->
                  <line x1="40" y1="20" x2="580" y2="20" stroke="rgba(255,255,255,0.05)" stroke-width="1"></line>
                  <line x1="40" y1="70" x2="580" y2="70" stroke="rgba(255,255,255,0.05)" stroke-width="1"></line>
                  <line x1="40" y1="120" x2="580" y2="120" stroke="rgba(255,255,255,0.05)" stroke-width="1"></line>
                  <line x1="40" y1="170" x2="580" y2="170" stroke="rgba(255,255,255,0.05)" stroke-width="1"></line>

                  <!-- SVG Path Area (Glow Area) -->
                  <path :d="svgAreaPath" fill="url(#chartGradient)"></path>

                  <!-- SVG Path Line (Stroke) -->
                  <path :d="svgLinePath" fill="none" stroke="#6366f1" stroke-width="3" stroke-linecap="round"></path>

                  <!-- Points interactive dots -->
                  <circle
                    v-for="(point, idx) in chartPoints"
                    :key="idx"
                    :cx="point.x"
                    :cy="point.y"
                    r="4"
                    fill="#a5b4fc"
                    stroke="#4338ca"
                    stroke-width="1.5"
                  >
                    <v-tooltip activator="parent" location="top">
                      {{ formatDateLabel(point.raw.date) }}<br/>
                      <strong>{{ formatCurrency(point.raw.total) }}</strong> ({{ point.raw.count }} checkouts)
                    </v-tooltip>
                  </circle>

                  <!-- Labels at margins -->
                  <!-- Start & End Date Labels -->
                  <text x="40" y="195" fill="grey" font-size="10" text-anchor="start">
                    {{ formatDateLabel(report.daily_sales[0].date) }}
                  </text>
                  <text x="580" y="195" fill="grey" font-size="10" text-anchor="end">
                    {{ formatDateLabel(report.daily_sales[report.daily_sales.length - 1].date) }}
                  </text>
                  
                  <!-- Max value label -->
                  <text x="35" y="25" fill="grey" font-size="9" text-anchor="end">
                    {{ formatCurrencyLabel(maxChartValue) }}
                  </text>
                  <!-- Mid value label -->
                  <text x="35" y="105" fill="grey" font-size="9" text-anchor="end">
                    {{ formatCurrencyLabel(maxChartValue / 2) }}
                  </text>
                  <!-- Min value label -->
                  <text x="35" y="175" fill="grey" font-size="9" text-anchor="end">Rp 0</text>
                </svg>
              </div>
              <div v-else class="text-center py-16 text-grey-darken-1">
                No transaction records in the last 30 days to plot trends.
              </div>
            </v-card-text>
          </v-card>
        </v-col>

        <!-- Expenses breakdown (4/12 width) -->
        <v-col cols="12" lg="4">
          <v-card class="rounded-xl border-card h-100" elevation="2">
            <v-card-title class="py-4 px-6 d-flex align-center">
              <v-icon icon="mdi-chart-pie" color="red" class="mr-2"></v-icon>
              <span class="font-weight-black text-white">Expenses Breakdown</span>
            </v-card-title>
            <v-divider></v-divider>

            <v-card-text class="pa-6">
              <div v-if="report.category_expenses.length > 0">
                <div v-for="expense in report.category_expenses" :key="expense.category" class="mb-4">
                  <div class="d-flex justify-space-between align-center mb-1 text-subtitle-2 text-white">
                    <span class="text-uppercase font-weight-bold">{{ expense.category }}</span>
                    <span>{{ formatCurrency(expense.total) }}</span>
                  </div>
                  <v-progress-linear
                    :value="getExpensePercentage(expense.total)"
                    :model-value="getExpensePercentage(expense.total)"
                    :color="getCategoryColor(expense.category)"
                    height="8"
                    rounded
                  ></v-progress-linear>
                  <div class="text-caption text-grey-darken-1 text-right mt-1">
                    {{ getExpensePercentage(expense.total).toFixed(1) }}% of operating cost
                  </div>
                </div>
              </div>
              <div v-else class="text-center py-16 text-grey-darken-1">
                No expense entries this month.
              </div>
            </v-card-text>
          </v-card>
        </v-col>
      </v-row>

      <!-- 3. Top Products and Recent Invoices -->
      <v-row>
        <!-- Top Products Panel -->
        <v-col cols="12" md="5">
          <v-card class="rounded-xl border-card h-100" elevation="2">
            <v-card-title class="py-4 px-6">
              <v-icon icon="mdi-fire" color="warning" class="mr-2"></v-icon>
              <span class="font-weight-black text-white">Top Selling Products</span>
            </v-card-title>
            <v-divider></v-divider>

            <v-card-text class="pa-6">
              <v-list class="bg-transparent pa-0" v-if="report.top_products.length > 0">
                <div v-for="(prod, idx) in report.top_products" :key="prod.sku" class="mb-4">
                  <div class="d-flex align-center justify-space-between mb-1">
                    <div class="d-flex align-center">
                      <v-avatar color="primary" class="mr-3 font-weight-bold text-caption text-white" size="24" label>
                        #{{ idx + 1 }}
                      </v-avatar>
                      <div class="d-flex flex-column align-start">
                        <span class="font-weight-bold text-white text-subtitle-2">{{ prod.name }}</span>
                        <span class="text-caption text-grey-darken-1">SKU: {{ prod.sku }}</span>
                      </div>
                    </div>
                    <div class="d-flex flex-column align-end">
                      <span class="font-weight-black text-white text-subtitle-2">{{ prod.qty }} sold</span>
                      <span class="text-caption text-grey-darken-1">{{ formatCurrency(prod.revenue) }}</span>
                    </div>
                  </div>
                  <!-- Progress relative to top-selling item -->
                  <v-progress-linear
                    :model-value="getProductSalesPercentage(prod.qty)"
                    color="warning"
                    height="6"
                    rounded
                  ></v-progress-linear>
                </div>
              </v-list>
              <div v-else class="text-center py-16 text-grey-darken-1">
                No items have been checked out yet this month.
              </div>
            </v-card-text>
          </v-card>
        </v-col>

        <!-- Recent Transactions Log -->
        <v-col cols="12" md="7">
          <v-card class="rounded-xl border-card h-100" elevation="2">
            <v-card-title class="py-4 px-6 d-flex align-center">
              <v-icon icon="mdi-history" color="primary" class="mr-2"></v-icon>
              <span class="font-weight-black text-white">Recent Transactions</span>
              <v-spacer></v-spacer>
              <v-btn variant="text" size="small" color="primary" class="font-weight-bold" to="/cashier">
                New Sale
              </v-btn>
            </v-card-title>
            <v-divider></v-divider>

            <v-card-text class="pa-0">
              <v-table class="bg-transparent">
                <thead>
                  <tr class="text-grey-darken-1 font-weight-bold text-subtitle-2">
                    <th class="text-left px-6">Invoice</th>
                    <th class="text-left">Date</th>
                    <th class="text-left">Grand Total</th>
                    <th class="text-right px-6">Action</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="sale in recentSales" :key="sale.id" class="border-card-item">
                    <td class="px-6 font-weight-bold text-white">{{ sale.invoice_number }}</td>
                    <td class="text-grey-lighten-1">{{ formatDateTime(sale.created_at) }}</td>
                    <td class="text-white font-weight-black">{{ formatCurrency(sale.grand_total) }}</td>
                    <td class="text-right px-6">
                      <v-btn
                        variant="tonal"
                        size="x-small"
                        color="primary"
                        class="font-weight-bold"
                        @click="viewInvoice(sale.id)"
                      >
                        Details
                      </v-btn>
                    </td>
                  </tr>
                  <tr v-if="recentSales.length === 0">
                    <td colspan="4" class="text-center py-10 text-grey-darken-1">
                      No sales recorded in the log yet.
                    </td>
                  </tr>
                </tbody>
              </v-table>
            </v-card-text>
          </v-card>
        </v-col>
      </v-row>
    </div>

    <!-- Thermal Print Receipt Dialog -->
    <v-dialog v-model="receiptDialog" max-width="400px" persistent scrollable>
      <v-card class="pa-4 rounded-xl border-card" elevation="10">
        <v-card-title class="font-weight-black text-h5 text-white mb-2 d-flex align-center">
          <v-icon icon="mdi-printer-check" color="success" class="mr-2"></v-icon>
          Receipt Details
        </v-card-title>

        <v-card-text class="pa-2">
          <!-- Receipt Area -->
          <div ref="receiptContainerRef" class="thermal-receipt bg-white text-black pa-6 font-family-mono">
            <!-- Store Head -->
            <div class="text-center mb-4">
              <h2 class="text-subtitle-1 font-weight-bold text-uppercase">Antigravity Grocery</h2>
              <p class="receipt-text-small text-grey">SaaS Point of Sales MVP</p>
              <p class="receipt-text-small text-grey">Depok, West Java</p>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Header Info -->
            <div class="receipt-text-small mb-4">
              <div class="d-flex justify-space-between">
                <span>Invoice:</span>
                <span class="font-weight-bold">{{ currentReceipt?.invoice_number }}</span>
              </div>
              <div class="d-flex justify-space-between">
                <span>Cashier:</span>
                <span>{{ currentReceipt?.cashier_name }}</span>
              </div>
              <div class="d-flex justify-space-between">
                <span>Date:</span>
                <span>{{ formatDate(currentReceipt?.created_at) }}</span>
              </div>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Items -->
            <div class="receipt-text-medium my-4">
              <div v-for="item in currentReceipt?.items" :key="item.id" class="mb-2">
                <div class="d-flex justify-space-between font-weight-bold">
                  <span>{{ item.product_name }}</span>
                  <span>{{ formatReceiptCurrency(item.subtotal) }}</span>
                </div>
                <div class="receipt-text-small text-grey text-left">
                  {{ item.quantity }} x {{ formatReceiptCurrency(item.unit_price) }}
                </div>
              </div>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Totals -->
            <div class="receipt-text-medium my-4">
              <div class="d-flex justify-space-between">
                <span>Subtotal:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.subtotal) }}</span>
              </div>
              <div class="d-flex justify-space-between" v-if="currentReceipt?.discount_amount > 0">
                <span>Discount:</span>
                <span>-{{ formatReceiptCurrency(currentReceipt?.discount_amount) }}</span>
              </div>
              <div class="d-flex justify-space-between font-weight-bold text-subtitle-1">
                <span>GRAND TOTAL:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.grand_total) }}</span>
              </div>
              <div class="divider-dashed my-2"></div>
              <div class="d-flex justify-space-between">
                <span>Cash paid:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.payment_amount) }}</span>
              </div>
              <div class="d-flex justify-space-between font-weight-bold">
                <span>Change:</span>
                <span>{{ formatReceiptCurrency(currentReceipt?.change_amount) }}</span>
              </div>
            </div>

            <div class="divider-dashed my-2"></div>

            <!-- Footer Message -->
            <div class="text-center mt-6">
              <p class="font-weight-bold">THANK YOU FOR YOUR VISIT</p>
              <p class="receipt-text-small text-grey mt-1">Receipt generated via Antigravity POS</p>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="px-2 py-4">
          <v-spacer></v-spacer>
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="closeReceiptDialog">
            Close
          </v-btn>
          <v-btn rounded="lg" color="success" class="px-6 font-weight-bold" prepend-icon="mdi-printer" @click="printReceipt">
            Print
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import { useAuthStore } from '../../stores/auth'
import reportService from '../../services/reportService'
import saleService from '../../services/saleService'

const notification = useNotificationStore()
const authStore = useAuthStore()

// State management
const report = ref(null)
const recentSales = ref([])
const loading = ref(false)

// Receipt re-printing
const receiptDialog = ref(false)
const currentReceipt = ref(null)
const receiptContainerRef = ref(null)

const userName = computed(() => authStore.user?.name || 'Administrator')

// Math helpers
const netIncome = computed(() => {
  if (!report.value) return 0
  return parseFloat(report.value.month_sales) - parseFloat(report.value.month_expenses)
})

const maxChartValue = computed(() => {
  if (!report.value || report.value.daily_sales.length === 0) return 100000
  const max = Math.max(...report.value.daily_sales.map(s => parseFloat(s.total)))
  return max > 0 ? max * 1.15 : 100000 // Add 15% headroom
})

const totalMonthExpenses = computed(() => {
  if (!report.value) return 0
  return report.value.category_expenses.reduce((sum, e) => sum + parseFloat(e.total), 0)
})

const topProductMaxQty = computed(() => {
  if (!report.value || report.value.top_products.length === 0) return 1
  return Math.max(...report.value.top_products.map(p => p.qty))
})

// SVG Line Chart Generation coordinates
const chartPoints = computed(() => {
  if (!report.value || report.value.daily_sales.length === 0) return []
  const data = report.value.daily_sales
  const maxVal = maxChartValue.value
  
  const width = 540 // SVG inner width
  const height = 150 // SVG inner height
  const xOffset = 40 // Y-axis label space
  const yOffset = 20 // Top margins
  
  return data.map((item, idx) => {
    // Distribute X evenly
    const x = xOffset + (idx / (data.length - 1 || 1)) * width
    // Inverse Y (SVG coordinate starts from top-left)
    const val = parseFloat(item.total)
    const y = yOffset + height - (val / maxVal) * height
    return { x, y, raw: item }
  })
})

const svgLinePath = computed(() => {
  const points = chartPoints.value
  if (points.length === 0) return ''
  return points.map((p, idx) => `${idx === 0 ? 'M' : 'L'} ${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' ')
})

const svgAreaPath = computed(() => {
  const points = chartPoints.value
  if (points.length === 0) return ''
  
  const startX = points[0].x.toFixed(1)
  const endX = points[points.length - 1].x.toFixed(1)
  const baseY = (170).toFixed(1) // bottom of the chart
  
  const linePart = points.map(p => `L ${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' ')
  return `M ${startX},${baseY} ${linePart} L ${endX},${baseY} Z`
})

// Percentages
const getExpensePercentage = (total) => {
  const sum = totalMonthExpenses.value
  if (sum === 0) return 0
  return (parseFloat(total) / sum) * 100
}

const getProductSalesPercentage = (qty) => {
  const max = topProductMaxQty.value
  if (max === 0) return 0
  return (qty / max) * 100
}

// Fetch dashboard data
const loadReportData = async () => {
  loading.value = true
  try {
    const [reportRes, salesRes] = await Promise.all([
      reportService.getDashboardReport(),
      saleService.list({ page: 1, limit: 5 })
    ])
    
    if (reportRes.data.success) {
      report.value = reportRes.data.data
    }
    if (salesRes.data.success) {
      recentSales.value = salesRes.data.data.items
    }
  } catch (error) {
    notification.showError('Failed to generate dashboard summaries.')
  } finally {
    loading.value = false
  }
}

// Re-printing details
const viewInvoice = async (id) => {
  try {
    const res = await saleService.get(id)
    if (res.data.success) {
      currentReceipt.value = res.data.data
      receiptDialog.value = true
    }
  } catch (error) {
    notification.showError('Failed to load transaction invoice detail.')
  }
}

const closeReceiptDialog = () => {
  receiptDialog.value = false
  currentReceipt.value = null
}

const printReceipt = () => {
  const content = receiptContainerRef.value.innerHTML
  const printWindow = window.open('', '_blank', 'width=350,height=600')
  printWindow.document.write(`
    <html>
      <head>
        <title>Receipt</title>
        <style>
          body {
            font-family: monospace;
            padding: 20px;
            width: 80mm;
            color: black;
            background: white;
            font-size: 14px;
          }
          .text-center { text-align: center; }
          .mb-4 { margin-bottom: 16px; }
          .my-2 { margin-top: 8px; margin-bottom: 8px; }
          .d-flex { display: flex; }
          .justify-space-between { justify-content: space-between; }
          .font-weight-bold { font-weight: bold; }
          .divider-dashed { border-top: 1px dashed black; }
          .receipt-text-small { font-size: 11px; }
          .receipt-text-medium { font-size: 13px; }
          .text-uppercase { text-transform: uppercase; }
        </style>
      </head>
      <body onload="window.print(); window.close();">
        ${content}
      </body>
    </html>
  `)
  printWindow.document.close()
}

// Helper color-coding
const getCategoryColor = (cat) => {
  switch (cat) {
    case 'utility': return 'warning'
    case 'rent': return 'info'
    case 'salary': return 'success'
    case 'other': return 'purple'
    default: return 'grey'
  }
}

// Formatters
const formatCurrency = (val) => {
  if (val === undefined || val === null) return 'Rp 0'
  return new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: 0,
  }).format(val)
}

const formatCurrencyLabel = (val) => {
  if (val === undefined || val === null) return '0'
  if (val >= 1000000) {
    return `Rp ${(val / 1000000).toFixed(1)}M`
  }
  if (val >= 1000) {
    return `Rp ${(val / 1000).toFixed(0)}K`
  }
  return `Rp ${val}`
}

const formatReceiptCurrency = (val) => {
  if (val === undefined || val === null) return '0'
  return new Intl.NumberFormat('id-ID', {
    minimumFractionDigits: 0,
  }).format(val)
}

const formatDateLabel = (dateString) => {
  if (!dateString) return ''
  const date = new Date(dateString)
  return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' })
}

const formatDate = (dateString) => {
  if (!dateString) return '-'
  return new Date(dateString).toLocaleDateString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  })
}

const formatDateTime = (dateString) => {
  if (!dateString) return '-'
  return new Date(dateString).toLocaleString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

onMounted(() => {
  loadReportData()
})
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}

.chart-container {
  height: 240px;
  position: relative;
}

.font-family-mono {
  font-family: monospace;
}

.receipt-text-small {
  font-size: 11px;
}

.receipt-text-medium {
  font-size: 13px;
}

.divider-dashed {
  border-top: 1px dashed #ccc;
}

.border-card-item {
  border-bottom: 1px solid rgb(var(--v-theme-border));
}

.v-table :deep(tr:hover) {
  background: rgba(255, 255, 255, 0.02) !important;
}
</style>
