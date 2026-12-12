import DOMPurify from 'dompurify'

const ALLOWED_TAGS = [
  'h2',
  'h3',
  'h4',
  'p',
  'br',
  'hr',
  'strong',
  'b',
  'em',
  'i',
  'u',
  's',
  'ul',
  'ol',
  'li',
  'blockquote',
  'a',
  'img',
  'figure',
  'figcaption',
  'table',
  'thead',
  'tbody',
  'tr',
  'th',
  'td',
]

const ALLOWED_ATTR = [
  'href',
  'title',
  'target',
  'rel',
  'src',
  'alt',
  'width',
  'height',
  'colspan',
  'rowspan',
]

const FORBID_TAGS = [
  'script',
  'style',
  'iframe',
  'object',
  'embed',
  'form',
  'input',
  'textarea',
  'option',
  'noscript',
  'svg',
  'math',
]

const TAG_ALLOWED_ATTRS: Record<string, ReadonlySet<string>> = {
  a: new Set(['href', 'title', 'target', 'rel']),
  img: new Set(['src', 'alt', 'title', 'width', 'height']),
  th: new Set(['colspan', 'rowspan']),
  td: new Set(['colspan', 'rowspan']),
}

const HTML_ESCAPE_MAP: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
}

function escapeHtml(value: string): string {
  return value.replace(/[&<>"']/g, (char) => HTML_ESCAPE_MAP[char] ?? char)
}

function hasForbiddenUrlChars(value: string): boolean {
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index)
    if (code < 0x20 || value[index] === '\\') return true
  }
  return false
}

function isSafePortalUrl(raw: string): boolean {
  const trimmed = raw.trim()
  if (!trimmed || hasForbiddenUrlChars(trimmed)) return false
  if (trimmed.startsWith('/')) {
    return !trimmed.startsWith('//')
  }
  const schemeMatch = /^([a-zA-Z][a-zA-Z0-9+.-]*):/.exec(trimmed)
  if (!schemeMatch) return false
  const scheme = schemeMatch[1]?.toLowerCase() ?? ''
  return scheme === 'http' || scheme === 'https' || scheme === 'mailto'
}

function enforcePortalAttributes(node: Element): void {
  const tag = node.tagName.toLowerCase()
  const allowed = TAG_ALLOWED_ATTRS[tag]
  for (const attr of Array.from(node.attributes)) {
    const attrName = attr.name.toLowerCase()
    if (!allowed?.has(attrName)) {
      node.removeAttribute(attr.name)
      continue
    }
    if (attrName === 'href' || attrName === 'src') {
      if (!isSafePortalUrl(attr.value)) {
        node.removeAttribute(attr.name)
      } else if (attr.value !== attr.value.trim()) {
        node.setAttribute(attr.name, attr.value.trim())
      }
    }
  }
  if (tag === 'a') {
    node.setAttribute('rel', 'noopener noreferrer')
  }
}

export function sanitizePortalHtml(html: string): string {
  if (!html) return ''
  if (!DOMPurify.isSupported) return escapeHtml(html)

  DOMPurify.addHook('afterSanitizeAttributes', enforcePortalAttributes)
  try {
    return DOMPurify.sanitize(html, {
      ALLOWED_TAGS,
      ALLOWED_ATTR,
      FORBID_TAGS,
      ALLOW_DATA_ATTR: false,
      ALLOW_ARIA_ATTR: false,
    })
  } finally {
    DOMPurify.removeHook('afterSanitizeAttributes')
  }
}
