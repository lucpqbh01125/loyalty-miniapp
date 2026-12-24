const FORMULA_PREFIX_RE = /^[=+\-@\t\r]/

export function escapeCsvCell(raw) {
  if (raw === null || raw === undefined) return ''
  let str = String(raw)
  if (FORMULA_PREFIX_RE.test(str)) {
    str = `'${str}`
  }
  if (/[",\r\n]/.test(str)) {
    return `"${str.replace(/"/g, '""')}"`
  }
  return str
}

export function buildCsvContent(columns, rows) {
  const headerLine = columns.map((col) => escapeCsvCell(col.label)).join(',')
  const bodyLines = (rows || []).map((row) =>
    columns
      .map((col) => {
        const val = typeof col.value === 'function' ? col.value(row) : row?.[col.key]
        return escapeCsvCell(val)
      })
      .join(',')
  )
  return `\uFEFF${[headerLine, ...bodyLines].join('\r\n')}`
}

export function exportRowsToCsv(filename, columns, rows) {
  const csv = buildCsvContent(columns, rows)
  if (typeof window === 'undefined' || typeof document === 'undefined') {
    return csv
  }
  const safeName = filename.endsWith('.csv') ? filename : `${filename}.csv`
  const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' })
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = safeName
  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
  URL.revokeObjectURL(url)
  return csv
}
