import DOMPurify from 'dompurify'

const ALLOWED_TAGS = [
  'p',
  'br',
  'strong',
  'b',
  'em',
  'i',
  'u',
  's',
  'sub',
  'sup',
  'ol',
  'ul',
  'li',
  'table',
  'thead',
  'tbody',
  'tr',
  'th',
  'td',
  'h1',
  'h2',
  'h3',
  'h4',
  'h5',
  'h6',
  'blockquote',
  'span',
  'div',
  'hr',
]

const ALLOWED_ATTR = ['colspan', 'rowspan', 'class', 'dir', 'lang', 'align']

const FORBID_TAGS = [
  'script',
  'style',
  'iframe',
  'object',
  'embed',
  'form',
  'input',
  'svg',
  'math',
]

const FORBID_ATTR = [
  'style',
  'onerror',
  'onload',
  'onclick',
  'onmouseover',
  'onfocus',
]

const HTML_ESCAPE_MAP: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
}

export interface EmployeeTableRow {
  name: string
  position: string
  role?: string
}

export function sanitizeLetterHtml(html: string | null | undefined): string {
  if (!html) return ''
  if (!DOMPurify.isSupported) return escapeLetterText(html)
  return DOMPurify.sanitize(html, {
    ALLOWED_TAGS,
    ALLOWED_ATTR,
    FORBID_TAGS,
    FORBID_ATTR,
    ALLOW_DATA_ATTR: false,
    ALLOW_ARIA_ATTR: false,
  })
}

export function escapeLetterText(value: string): string {
  return value.replace(/[&<>"']/g, (char) => HTML_ESCAPE_MAP[char] ?? char)
}

export function buildEmployeeTableHtml(
  rows: readonly EmployeeTableRow[],
): string {
  if (rows.length === 0) {
    return ''
  }
  const body = rows
    .map(
      (row, index) =>
        `<tr><td>${index + 1}</td><td>${escapeLetterText(row.name)}</td><td>${escapeLetterText(row.position)}</td><td>${row.role?.trim() ? escapeLetterText(row.role.trim()) : '-'}</td></tr>`,
    )
    .join('')
  return `<table><thead><tr><th>No</th><th>Nama</th><th>Jabatan</th><th>Tugas</th></tr></thead><tbody>${body}</tbody></table>`
}

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

export function substituteHtmlPlaceholders(
  template: string,
  textValues: Record<string, string>,
  htmlValues: Record<string, string> = {},
): string {
  let result = template
  for (const [key, html] of Object.entries(htmlValues)) {
    const escapedKey = escapeRegExp(key)
    const paragraphPattern = new RegExp(
      `<p(?:\\s+[^>]*)?>\\s*\\{\\{\\s*${escapedKey}\\s*\\}\\}\\s*</p>`,
      'g',
    )
    const inlinePattern = new RegExp(`\\{\\{\\s*${escapedKey}\\s*\\}\\}`, 'g')
    result = result
      .replace(paragraphPattern, () => html)
      .replace(inlinePattern, () => html)
  }

  return result.replace(
    /\{\{\s*([a-zA-Z0-9_]+)\s*\}\}/g,
    (match, key: string) => {
      if (!Object.hasOwn(textValues, key)) {
        return match
      }
      return escapeLetterText(textValues[key] ?? '')
    },
  )
}

export function substituteTextPlaceholders(
  template: string,
  textValues: Record<string, string>,
): string {
  return template.replace(
    /\{\{\s*([a-zA-Z0-9_]+)\s*\}\}/g,
    (match, key: string) => {
      if (!Object.hasOwn(textValues, key)) {
        return match
      }
      return textValues[key] ?? ''
    },
  )
}
