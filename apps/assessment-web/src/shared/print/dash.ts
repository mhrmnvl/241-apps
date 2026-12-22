import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'

export function dash(value: string | number | null | undefined): string {
  return value === null || value === undefined || value === ''
    ? '-'
    : escapeHtml(value)
}
