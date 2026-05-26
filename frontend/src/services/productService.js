import api from './api'

export default {
  list(params) {
    return api.get('/api/products', { params })
  },
  create(data) {
    return api.post('/api/products', data)
  },
  get(id) {
    return api.get(`/api/products/${id}`)
  },
  update(id, data) {
    return api.put(`/api/products/${id}`, data)
  },
  delete(id) {
    return api.delete(`/api/products/${id}`)
  },
}
