import api from './api'

export default {
  list(params) {
    return api.get('/api/sales', { params })
  },
  checkout(data) {
    return api.post('/api/sales', data)
  },
  get(id) {
    return api.get(`/api/sales/${id}`)
  },
}
