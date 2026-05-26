import api from './api'

export default {
  list(params) {
    return api.get('/api/expenses', { params })
  },
  create(data) {
    return api.post('/api/expenses', data)
  },
  get(id) {
    return api.get(`/api/expenses/${id}`)
  },
  update(id, data) {
    return api.put(`/api/expenses/${id}`, data)
  },
  delete(id) {
    return api.delete(`/api/expenses/${id}`)
  },
}
