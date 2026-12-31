const WATCH_HOSTS = ['youtube.com', 'youtube-nocookie.com']
const SHORT_HOST = 'youtu.be'
const VIDEO_PATH = /^\/(?:embed|shorts|live)\/([^/]+)\/?$/
const VIDEO_ID = /^[\w-]{11}$/

function findId(url: URL): string | null | undefined {
  const host = url.hostname.replace(/^(?:www|m)\./, '')
  if (host === SHORT_HOST) return url.pathname.slice(1)
  if (!WATCH_HOSTS.includes(host)) return null
  return url.pathname === '/watch'
    ? url.searchParams.get('v')
    : VIDEO_PATH.exec(url.pathname)?.[1]
}

export function youtubeId(address: string): string | null {
  const text = address.trim()
  const link = /^https?:\/\//i.test(text) ? text : `https://${text}`
  if (!URL.canParse(link)) return null
  const id = findId(new URL(link)) ?? ''
  return VIDEO_ID.test(id) ? id : null
}

export function youtubeAddress(id: string): string {
  return `https://www.youtube.com/watch?v=${id}`
}
