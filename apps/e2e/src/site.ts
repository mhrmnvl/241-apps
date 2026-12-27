import hosts from '../../../infra/hosts.json' with { type: 'json' }

export type App = keyof typeof hosts.apps

export function address(app: App, path = '/'): string {
  const host = hosts.apps[app].dev
  if (!host.startsWith('dev-')) throw new Error(`${host} is not a test site`)
  return `https://${host}${path}`
}

export function appAt(url: string): App | undefined {
  const { hostname } = new URL(url)
  return (Object.keys(hosts.apps) as App[]).find(
    (app) => hosts.apps[app].dev === hostname,
  )
}
