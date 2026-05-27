export const formatCurrency = (val) => {
  if (val === undefined || val === null) return 'Rp 0'
  return new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    minimumFractionDigits: 0,
  }).format(val)
}

export const formatDate = (dateString) => {
  if (!dateString) return '-'
  return new Date(dateString).toLocaleDateString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  })
}

export const formatDateTime = (dateString) => {
  if (!dateString) return '-'
  return new Date(dateString).toLocaleString('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

export const formatCurrencyLabel = (val) => {
  if (val === undefined || val === null) return '0'
  if (val >= 1000000) {
    return `Rp ${(val / 1000000).toFixed(1)}M`
  }
  if (val >= 1000) {
    return `Rp ${(val / 1000).toFixed(0)}K`
  }
  return `Rp ${val}`
}

export const formatReceiptCurrency = (val) => {
  if (val === undefined || val === null) return '0'
  return new Intl.NumberFormat('id-ID', {
    minimumFractionDigits: 0,
  }).format(val)
}

export const getCategoryColor = (cat) => {
  if (!cat) return 'grey'
  const normalized = cat.toLowerCase()
  switch (normalized) {
    case 'utility': return 'warning'
    case 'rent': return 'info'
    case 'salary': return 'success'
    case 'other': return 'purple'
    default: return 'grey'
  }
}
