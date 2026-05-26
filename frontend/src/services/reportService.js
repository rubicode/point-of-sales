import api from './api'

export default {
  getDashboardReport() {
    return api.get('/api/reports/dashboard')
  },
  getTransactionReport(params) {
    return api.get('/api/reports/transactions', { params })
  },
}
