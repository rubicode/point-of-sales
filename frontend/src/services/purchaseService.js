import api from './api'

export default {
  list(params) {
    return api.get('/api/purchases', { params })
  },
  create(data) {
    return api.post('/api/purchases', data)
  },
  get(id) {
    return api.get(`/api/purchases/${id}`)
  },
  updateStatus(id, status) {
    return api.put(`/api/purchases/${id}/status`, { status })
  },
}
