export function buildSocialUrl(
  baseUrl: string,
  username: string,
): string | null {
  const cleanUser = username.trim().replace(/^@+/, '')
  if (!cleanUser) return null
  const cleanBase = baseUrl.trim()
  if (!cleanBase) return null
  const candidate = /[/@]$/.test(cleanBase)
    ? `${cleanBase}${encodeURIComponent(cleanUser)}`
    : `${cleanBase}/${encodeURIComponent(cleanUser)}`
  try {
    const parsed = new URL(candidate)
    return parsed.protocol === 'http:' || parsed.protocol === 'https:'
      ? parsed.toString()
      : null
  } catch {
    return null
  }
}
