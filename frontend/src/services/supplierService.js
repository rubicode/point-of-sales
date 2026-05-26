import api from './api'

export default {
  list(params) {
    return api.get('/api/suppliers', { params })
  },
  create(data) {
    return api.post('/api/suppliers', data)
  },
  get(id) {
    return api.get(`/api/suppliers/${id}`)
  },
  update(id, data) {
    return api.put(`/api/suppliers/${id}`, data)
  },
  delete(id) {
    return api.delete(`/api/suppliers/${id}`)
  },
}
