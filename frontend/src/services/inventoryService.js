import api from './api'

export default {
  list(params) {
    return api.get('/api/inventory/movements', { params })
  },
  adjust(data) {
    return api.post('/api/inventory/adjust', data)
  },
}
