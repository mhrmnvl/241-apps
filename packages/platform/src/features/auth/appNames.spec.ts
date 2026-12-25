import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'
import { APP_NAMES } from '@mts241alikhlash/web-shared/constants/app-names'

interface CatalogApp {
  key: string
  label: string
}

const ROOT = resolve(import.meta.dirname, '../../../../..')

function read(path: string): string {
  return readFileSync(resolve(ROOT, path), 'utf8')
}

const catalog = JSON.parse(
  read('services/identity-service/catalog/module_apps.json'),
) as { ssoApps: CatalogApp[]; permissionApps: CatalogApp[] }

describe('APP_NAMES', () => {
  it('holds the names of the identity catalog', () => {
    expect(APP_NAMES).toEqual(
      Object.fromEntries(catalog.ssoApps.map((app) => [app.key, app.label])),
    )
  })

  it('names a permission group like the app', () => {
    const names: Record<string, string | undefined> = APP_NAMES
    for (const group of catalog.permissionApps)
      expect(names[group.key] ?? group.label).toBe(group.label)
  })

  it.each(Object.entries(APP_NAMES).filter(([key]) => key !== 'portal'))(
    'shows the name of %s before the app has loaded',
    (key, name) => {
      const page = read(`apps/${key}-web/index.html`).replaceAll('&amp;', '&')
      const title = `${name} · MTs Persis 241 Al-Ikhlash`
      expect(page).toContain(`<title>${title}</title>`)
      expect(page).toContain(`content="${title}"`)
    },
  )
})
