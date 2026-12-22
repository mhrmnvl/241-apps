export function escapeHtml(value: string | number | null | undefined): string {
  return String(value ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

export function dash(value: string | number | null | undefined): string {
  return value === null || value === undefined || value === ''
    ? '-'
    : escapeHtml(value)
}
