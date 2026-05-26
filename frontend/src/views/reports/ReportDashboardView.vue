<template>
  <div>
    <!-- Header controls -->
    <div class="d-flex flex-column flex-sm-row justify-space-between align-start align-sm-center mb-6">
      <div>
        <h1 class="text-h4 font-weight-black text-white">Sales & Transaction Reports</h1>
        <p class="text-subtitle-1 text-grey-darken-1">Generate invoice history logs, print reports, and export to Excel/PDF</p>
      </div>
    </div>

    <!-- Date Range Filter Card -->
    <v-card class="rounded-xl border-card mb-6" elevation="2">
      <v-card-text class="py-4 px-6">
        <v-row align="center">
          <!-- Start Date -->
          <v-col cols="12" sm="4" md="3" class="py-1">
            <v-text-field
              v-model="startDate"
              type="date"
              label="Start Date"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
            ></v-text-field>
          </v-col>

          <!-- End Date -->
          <v-col cols="12" sm="4" md="3" class="py-1">
            <v-text-field
              v-model="endDate"
              type="date"
              label="End Date"
              variant="outlined"
              density="compact"
              rounded="lg"
              hide-details
            ></v-text-field>
          </v-col>

          <!-- Actions -->
          <v-col cols="12" sm="4" md="6" class="d-flex justify-sm-start justify-md-end py-1 mt-2 mt-sm-0">
            <v-btn
              color="primary"
              prepend-icon="mdi-filter"
              rounded="lg"
              class="font-weight-bold mr-2"
              @click="generateReport"
              :loading="loading"
            >
              Generate Report
            </v-btn>
            <v-btn variant="tonal" rounded="lg" color="grey-darken-1" class="font-weight-bold" @click="resetFilters">
              Reset
            </v-btn>
          </v-col>
        </v-row>
      </v-card-text>
    </v-card>

    <!-- Loading State -->
    <div v-if="loading" class="text-center py-16">
      <v-progress-circular indeterminate color="primary" size="64"></v-progress-circular>
      <p class="text-subtitle-1 text-grey-darken-1 mt-4">Compiling transaction records...</p>
    </div>

    <!-- Empty State -->
    <div v-else-if="!reportData" class="text-center py-16">
      <v-icon icon="mdi-file-chart-outline" size="80" color="grey-darken-3" class="mb-4"></v-icon>
      <h2 class="text-h5 font-weight-bold text-white mb-2">Generate a Report</h2>
      <p class="text-subtitle-1 text-grey-darken-1">Select a date range above to load transactional checkout summaries.</p>
    </div>

    <div v-else>
      <!-- KPI Summary Cards for selected range -->
      <v-row class="mb-6">
        <!-- Total Sales -->
        <v-col cols="12" sm="4">
          <v-card class="rounded-xl border-card pa-4" elevation="2">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-subtitle-2 text-grey-darken-1 font-weight-bold">TOTAL SALES REVENUE</span>
              <v-avatar color="indigo-lighten-5" size="36">
                <v-icon icon="mdi-cash-multiple" color="indigo"></v-icon>
              </v-avatar>
            </div>
            <h2 class="text-h4 font-weight-black text-white mb-1">
              {{ formatCurrency(reportData.total_sales) }}
            </h2>
            <div class="text-caption text-grey-darken-1 font-weight-medium">
              Gross checked-out revenue
            </div>
          </v-card>
        </v-col>

        <!-- Transaction Count -->
        <v-col cols="12" sm="4">
          <v-card class="rounded-xl border-card pa-4" elevation="2">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-subtitle-2 text-grey-darken-1 font-weight-bold">TRANSACTION COUNT</span>
              <v-avatar color="blue-lighten-5" size="36">
                <v-icon icon="mdi-ticket-percent-outline" color="blue"></v-icon>
              </v-avatar>
            </div>
            <h2 class="text-h4 font-weight-black text-white mb-1">
              {{ reportData.total_transactions }}
            </h2>
            <div class="text-caption text-grey-darken-1 font-weight-medium">
              Total completed checkouts
            </div>
          </v-card>
        </v-col>

        <!-- Total Discounts -->
        <v-col cols="12" sm="4">
          <v-card class="rounded-xl border-card pa-4" elevation="2">
            <div class="d-flex align-center justify-space-between mb-2">
              <span class="text-subtitle-2 text-grey-darken-1 font-weight-bold">TOTAL DISCOUNTS</span>
              <v-avatar color="red-lighten-5" size="36">
                <v-icon icon="mdi-tag-minus-outline" color="red"></v-icon>
              </v-avatar>
            </div>
            <h2 class="text-h4 font-weight-black text-white mb-1">
              {{ formatCurrency(reportData.total_discount) }}
            </h2>
            <div class="text-caption text-grey-darken-1 font-weight-medium">
              Total price deductions given
            </div>
          </v-card>
        </v-col>
      </v-row>

      <!-- Transactions List Card -->
      <v-card class="rounded-xl border-card mb-6" elevation="2">
        <v-card-title class="py-4 px-6 d-flex flex-column flex-sm-row align-start align-sm-center">
          <div>
            <v-icon icon="mdi-receipt-text-outline" color="primary" class="mr-2"></v-icon>
            <span class="font-weight-black text-white">Transactions Data Log</span>
          </div>
          <v-spacer></v-spacer>
          <div class="d-flex gap-2 mt-4 mt-sm-0 w-100 w-sm-auto justify-end">
            <!-- Print / Save PDF -->
            <v-btn
              color="indigo"
              prepend-icon="mdi-printer"
              rounded="lg"
              class="font-weight-bold"
              size="small"
              @click="printReport"
            >
              Print / Save PDF
            </v-btn>
            <!-- Export Excel -->
            <v-btn
              color="success"
              prepend-icon="mdi-file-excel-outline"
              rounded="lg"
              class="font-weight-bold"
              size="small"
              @click="exportToExcel"
            >
              Export Excel
            </v-btn>
          </div>
        </v-card-title>
        <v-divider></v-divider>

        <v-card-text class="pa-0">
          <v-table class="bg-transparent">
            <thead>
              <tr class="text-grey-darken-1 font-weight-bold text-subtitle-2">
                <th class="text-left px-6">Invoice</th>
                <th class="text-left">Date & Time</th>
                <th class="text-left">Cashier</th>
                <th class="text-left">Subtotal</th>
                <th class="text-left">Discount</th>
                <th class="text-left">Grand Total</th>
                <th class="text-right px-6">Action</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="sale in reportData.transactions" :key="sale.id" class="border-card-item">
                <td class="px-6 font-weight-bold text-white">{{ sale.invoice_number }}</td>
                <td class="text-grey-lighten-1">{{ formatDateTime(sale.created_at) }}</td>
                <td class="text-white">{{ sale.cashier_name }}</td>
                <td class="text-grey-lighten-1">{{ formatCurrency(sale.subtotal) }}</td>
                <td class="text-error font-weight-medium">{{ sale.discount_amount > 0 ? '-' + formatCurrency(sale.discount_amount) : 'Rp 0' }}</td>
                <td class="text-white font-weight-black">{{ formatCurrency(sale.grand_total) }}</td>
                <td class="text-right px-6">
                  <v-btn
                    variant="tonal"
                    size="x-small"
                    color="primary"
                    class="font-weight-bold"
                    @click="viewDetails(sale)"
                  >
                    View Details
                  </v-btn>
                </td>
              </tr>
              <tr v-if="reportData.transactions.length === 0">
                <td colspan="7" class="text-center py-10 text-grey-darken-1">
                  No sales recorded in the selected range.
                </td>
              </tr>
            </tbody>
          </v-table>
        </v-card-text>
      </v-card>
    </div>

    <!-- Transaction Detail Dialog -->
    <v-dialog v-model="detailsDialog" max-width="500px" persistent rounded="xl">
      <v-card class="pa-4 rounded-xl border-card" elevation="10" v-if="selectedSale">
        <v-card-title class="font-weight-black text-h5 text-white mb-2 d-flex align-center">
          <v-icon icon="mdi-information-outline" color="primary" class="mr-2"></v-icon>
          Invoice details
        </v-card-title>
        
        <v-card-text class="pa-2">
          <!-- Details list -->
          <div class="mb-4">
            <div class="d-flex justify-space-between text-body-2 mb-1">
              <span class="text-grey-darken-1 font-weight-semibold">Invoice:</span>
              <span class="text-white font-weight-bold">{{ selectedSale.invoice_number }}</span>
            </div>
            <div class="d-flex justify-space-between text-body-2 mb-1">
              <span class="text-grey-darken-1 font-weight-semibold">Date Time:</span>
              <span class="text-white">{{ formatDateTime(selectedSale.created_at) }}</span>
            </div>
            <div class="d-flex justify-space-between text-body-2">
              <span class="text-grey-darken-1 font-weight-semibold">Cashier Name:</span>
              <span class="text-white">{{ selectedSale.cashier_name }}</span>
            </div>
          </div>
          
          <v-divider class="mb-4"></v-divider>
          
          <div class="font-weight-black text-subtitle-2 text-white mb-2">Purchased Items</div>
          <v-table class="bg-transparent mb-4 text-caption border-card rounded-lg overflow-hidden">
            <thead>
              <tr class="bg-grey-darken-4 text-grey-lighten-2 font-weight-bold">
                <th class="text-left py-2">Item</th>
                <th class="text-center py-2">Qty</th>
                <th class="text-right py-2">Price</th>
                <th class="text-right py-2">Subtotal</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="item in selectedSale.items" :key="item.product_sku">
                <td class="text-white font-weight-semibold">
                  {{ item.product_name }}<br/>
                  <small class="text-grey-darken-1">SKU: {{ item.product_sku }}</small>
                </td>
                <td class="text-center text-white">{{ item.quantity }}</td>
                <td class="text-right text-grey-lighten-1">{{ formatCurrency(item.unit_price) }}</td>
                <td class="text-right text-white font-weight-bold">{{ formatCurrency(item.subtotal) }}</td>
              </tr>
            </tbody>
          </v-table>

          <v-divider class="mb-4"></v-divider>

          <!-- Calculations -->
          <div class="text-body-2">
            <div class="d-flex justify-space-between mb-1">
              <span class="text-grey-darken-1 font-weight-semibold">Subtotal:</span>
              <span class="text-white font-weight-bold">{{ formatCurrency(selectedSale.subtotal) }}</span>
            </div>
            <div class="d-flex justify-space-between mb-1" v-if="selectedSale.discount_amount > 0">
              <span class="text-grey-darken-1 font-weight-semibold">Discount:</span>
              <span class="text-error font-weight-bold">-{{ formatCurrency(selectedSale.discount_amount) }}</span>
            </div>
            <div class="d-flex justify-space-between mb-2 text-subtitle-1">
              <span class="text-white font-weight-black">Grand Total:</span>
              <span class="text-success font-weight-black">{{ formatCurrency(selectedSale.grand_total) }}</span>
            </div>
            <div class="d-flex justify-space-between mb-1">
              <span class="text-grey-darken-1 font-weight-semibold">Paid Amount:</span>
              <span class="text-white">{{ formatCurrency(selectedSale.payment_amount) }}</span>
            </div>
            <div class="d-flex justify-space-between">
              <span class="text-grey-darken-1 font-weight-semibold">Change:</span>
              <span class="text-white">{{ formatCurrency(selectedSale.change_amount) }}</span>
            </div>
          </div>
        </v-card-text>

        <v-card-actions class="px-2 py-4">
          <v-spacer></v-spacer>
          <v-btn rounded="lg" variant="text" color="grey-darken-1" class="px-4" @click="closeDetails">
            Close
          </v-btn>
          <v-btn rounded="lg" color="success" class="px-6 font-weight-bold" prepend-icon="mdi-printer" @click="printReceipt">
            Print Invoice
          </v-btn>
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useNotificationStore } from '../../stores/notification'
import reportService from '../../services/reportService'

const notification = useNotificationStore()

// State
const startDate = ref('')
const endDate = ref('')
const loading = ref(false)
const reportData = ref(null)

// Details Dialog
const detailsDialog = ref(false)
const selectedSale = ref(null)

const get30DaysAgo = () => {
  const d = new Date()
  d.setDate(d.getDate() - 30)
  return d.toISOString().split('T')[0]
}

const getToday = () => {
  return new Date().toISOString().split('T')[0]
}

// Reset Date filters
const resetFilters = () => {
  startDate.value = get30DaysAgo()
  endDate.value = getToday()
  reportData.value = null
}

// Fetch report from server
const generateReport = async () => {
  if (!startDate.value || !endDate.value) {
    notification.showError('Please select both start date and end date.')
    return
  }
  
  loading.value = true
  try {
    const res = await reportService.getTransactionReport({
      start_date: startDate.value,
      end_date: endDate.value
    })
    
    if (res.data.success) {
      reportData.value = res.data.data
      notification.showSuccess('Report compiled successfully!')
    }
  } catch (error) {
    const msg = error.response?.data?.error?.message || 'Failed to fetch transaction report logs.'
    notification.showError(msg)
  } finally {
    loading.value = false
  }
}

const viewDetails = (sale) => {
  selectedSale.value = sale
  detailsDialog.value = true
}

const closeDetails = () => {
  detailsDialog.value = false
  selectedSale.value = null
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

// Print thermal receipt for single transaction
const printReceipt = () => {
  if (!selectedSale.value) return
  const sale = selectedSale.value
  
  let itemsHtml = sale.items.map(item => `
    <div style="margin-bottom: 8px;">
      <div style="display: flex; justify-content: space-between; font-weight: bold;">
        <span>${item.product_name}</span>
        <span>${new Intl.NumberFormat('id-ID').format(item.subtotal)}</span>
      </div>
      <div style="font-size: 11px; color: #666;">
        ${item.quantity} x ${new Intl.NumberFormat('id-ID').format(item.unit_price)}
      </div>
    </div>
  `).join('')

  const printWindow = window.open('', '_blank', 'width=350,height=600')
  printWindow.document.write(`
    <html>
      <head>
        <title>Receipt ${sale.invoice_number}</title>
        <style>
          body { font-family: monospace; padding: 20px; width: 80mm; font-size: 14px; background: white; color: black; }
          .text-center { text-align: center; }
          .font-bold { font-weight: bold; }
          .my-2 { margin-top: 8px; margin-bottom: 8px; }
          .divider-dashed { border-top: 1px dashed black; }
          .receipt-small { font-size: 11px; color: #555; }
          .d-flex { display: flex; }
          .justify-between { justify-content: space-between; }
        </style>
      </head>
      <body onload="window.print(); window.close();">
        <div class="text-center" style="margin-bottom: 16px;">
          <h2 style="margin: 0; font-size: 16px; text-transform: uppercase;">Antigravity Grocery</h2>
          <p class="receipt-small" style="margin: 2px 0;">SaaS Point of Sales MVP</p>
          <p class="receipt-small" style="margin: 2px 0;">Depok, West Java</p>
        </div>
        
        <div class="divider-dashed my-2"></div>
        
        <div class="receipt-small" style="margin-bottom: 16px;">
          <div class="d-flex justify-between"><span>Invoice:</span><span class="font-bold">${sale.invoice_number}</span></div>
          <div class="d-flex justify-between"><span>Cashier:</span><span>${sale.cashier_name}</span></div>
          <div class="d-flex justify-between"><span>Date:</span><span>${new Date(sale.created_at).toLocaleDateString()}</span></div>
        </div>
        
        <div class="divider-dashed my-2"></div>
        
        <div style="margin: 16px 0;">
          ${itemsHtml}
        </div>
        
        <div class="divider-dashed my-2"></div>
        
        <div style="margin: 16px 0;">
          <div class="d-flex justify-between"><span>Subtotal:</span><span>${new Intl.NumberFormat('id-ID').format(sale.subtotal)}</span></div>
          ${sale.discount_amount > 0 ? `<div class="d-flex justify-between"><span>Discount:</span><span>-${new Intl.NumberFormat('id-ID').format(sale.discount_amount)}</span></div>` : ''}
          <div class="d-flex justify-between font-bold" style="font-size: 15px;"><span>GRAND TOTAL:</span><span>${new Intl.NumberFormat('id-ID').format(sale.grand_total)}</span></div>
          <div class="divider-dashed my-2"></div>
          <div class="d-flex justify-between"><span>Cash paid:</span><span>${new Intl.NumberFormat('id-ID').format(sale.payment_amount)}</span></div>
          <div class="d-flex justify-between font-bold"><span>Change:</span><span>${new Intl.NumberFormat('id-ID').format(sale.change_amount)}</span></div>
        </div>
        
        <div class="divider-dashed my-2"></div>
        
        <div class="text-center" style="margin-top: 24px;">
          <p class="font-bold" style="margin: 0;">THANK YOU FOR YOUR VISIT</p>
          <p class="receipt-small" style="margin: 4px 0 0 0;">Receipt generated via Antigravity POS</p>
        </div>
      </body>
    </html>
  `)
  printWindow.document.close()
}

// Print full range report
const printReport = () => {
  if (!reportData.value) return
  const printWindow = window.open('', '_blank', 'width=800,height=600')
  
  let rowsHtml = ''
  reportData.value.transactions.forEach(t => {
    let itemsList = t.items.map(i => `${i.product_name} (${i.quantity}x)`).join(', ')
    rowsHtml += `
      <tr>
        <td>${t.invoice_number}</td>
        <td>${new Date(t.created_at).toLocaleString()}</td>
        <td>${t.cashier_name}</td>
        <td>${formatCurrency(t.subtotal)}</td>
        <td>${formatCurrency(t.discount_amount)}</td>
        <td style="font-weight: bold;">${formatCurrency(t.grand_total)}</td>
        <td><small>${itemsList}</small></td>
      </tr>
    `
  })

  printWindow.document.write(`
    <html>
      <head>
        <title>Transaction Report (${startDate.value} to ${endDate.value})</title>
        <style>
          body { font-family: sans-serif; padding: 30px; color: #333; }
          .header { text-align: center; margin-bottom: 30px; }
          .header h1 { margin: 0; font-size: 24px; }
          .header p { margin: 5px 0 0 0; color: #666; }
          .kpis { display: flex; justify-content: space-between; margin-bottom: 30px; gap: 20px; }
          .kpi-card { flex: 1; padding: 15px; border: 1px solid #ddd; border-radius: 8px; text-align: center; }
          .kpi-title { font-size: 12px; color: #666; font-weight: bold; margin-bottom: 5px; text-transform: uppercase; }
          .kpi-value { font-size: 20px; font-weight: bold; }
          table { width: 100%; border-collapse: collapse; margin-top: 20px; font-size: 13px; }
          th, td { border: 1px solid #ddd; padding: 10px; text-align: left; }
          th { background-color: #f5f5f5; font-weight: bold; }
          tr:nth-child(even) { background-color: #fafafa; }
          .footer { margin-top: 40px; text-align: center; font-size: 11px; color: #999; border-top: 1px solid #eee; padding-top: 20px; }
        </style>
      </head>
      <body onload="window.print(); window.close();">
        <div class="header">
          <h1>ANTIGRAVITY POS</h1>
          <p>Transaction Sales Report</p>
          <p>Period: ${formatDate(startDate.value)} to ${formatDate(endDate.value)}</p>
        </div>
        <div class="kpis">
          <div class="kpi-card">
            <div class="kpi-title">Total Sales Revenue</div>
            <div class="kpi-value">${formatCurrency(reportData.value.total_sales)}</div>
          </div>
          <div class="kpi-card">
            <div class="kpi-title">Transactions Count</div>
            <div class="kpi-value">${reportData.value.total_transactions}</div>
          </div>
          <div class="kpi-card">
            <div class="kpi-title">Total Discounts</div>
            <div class="kpi-value">${formatCurrency(reportData.value.total_discount)}</div>
          </div>
        </div>
        <table>
          <thead>
            <tr>
              <th>Invoice</th>
              <th>Date & Time</th>
              <th>Cashier</th>
              <th>Subtotal</th>
              <th>Discount</th>
              <th>Grand Total</th>
              <th>Items</th>
            </tr>
          </thead>
          <tbody>
            ${rowsHtml}
          </tbody>
        </table>
        <div class="footer">
          Report generated automatically on ${new Date().toLocaleString()} via Antigravity POS
        </div>
      </body>
    </html>
  `)
  printWindow.document.close()
}

// Export report as Excel CSV
const exportToExcel = () => {
  if (!reportData.value || reportData.value.transactions.length === 0) return

  // CSV BOM so Excel understands UTF-8 characters
  let csvContent = "\uFEFF"
  // Headers
  csvContent += "Invoice Number,Date & Time,Cashier,Subtotal,Discount,Grand Total,Items (Qty x Price)\n"

  reportData.value.transactions.forEach(t => {
    const itemsSummary = t.items.map(i => `${i.product_name} (${i.quantity}xRp${i.unit_price})`).join('; ')
    const dateFormatted = new Date(t.created_at).toLocaleString()
    const row = [
      t.invoice_number,
      `"${dateFormatted}"`,
      `"${t.cashier_name}"`,
      t.subtotal,
      t.discount_amount,
      t.grand_total,
      `"${itemsSummary}"`
    ].join(",")
    csvContent += row + "\n"
  })

  // Download blob
  const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' })
  const url = URL.createObjectURL(blob)
  const link = document.createElement("a")
  link.setAttribute("href", url)
  link.setAttribute("download", `transaction_report_${startDate.value}_to_${endDate.value}.csv`)
  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
}

onMounted(() => {
  startDate.value = get30DaysAgo()
  endDate.value = getToday()
})
</script>

<style scoped>
.border-card {
  border: 1px solid rgb(var(--v-theme-border)) !important;
  background-color: rgb(var(--v-theme-surface)) !important;
}

.gap-2 {
  gap: 8px;
}

.border-card-item {
  border-bottom: 1px solid rgb(var(--v-theme-border));
}

.v-table :deep(tr:hover) {
  background: rgba(255, 255, 255, 0.02) !important;
}
</style>
