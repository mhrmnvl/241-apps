export function readSavedList(key: string): string[] {
  try {
    return localStorage.getItem(key)?.split(',').filter(Boolean) ?? []
  } catch {
    return []
  }
}

export function saveList(key: string, values: string[]): void {
  try {
    localStorage.setItem(key, values.join(','))
  } catch {
    return
  }
}

export function packText(text: string): string {
  return encodeURIComponent(text)
}

export function unpackText(packed: string): string {
  try {
    return decodeURIComponent(packed)
  } catch {
    return ''
  }
}
