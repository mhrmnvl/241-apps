import { inject } from 'vue'
import type { App, ComputedRef, InjectionKey } from 'vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export interface AppShellConfig {
  name: string
  logo?: string
  menuSections: MenuSection[] | (() => ComputedRef<MenuSection[]>)
  permissionsFor?: (codes: string[]) => string[]
}

const appShellKey: InjectionKey<AppShellConfig> = Symbol('appShell')

export function provideAppShell(app: App, config: AppShellConfig): void {
  app.provide(appShellKey, config)
}

export function useAppShell(): AppShellConfig {
  const config = inject(appShellKey, null)
  if (!config)
    throw new Error(
      'provideAppShell must be called before mounting the app shell',
    )
  return config
}
