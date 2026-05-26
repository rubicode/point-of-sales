import api from './api'

export default {
  list(params) {
    return api.get('/api/categories', { params })
  },
  create(data) {
    return api.post('/api/categories', data)
  },
  get(id) {
    return api.get(`/api/categories/${id}`)
  },
  update(id, data) {
    return api.put(`/api/categories/${id}`, data)
  },
  delete(id) {
    return api.delete(`/api/categories/${id}`)
  },
}
