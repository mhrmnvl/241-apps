import { AppRoot } from '@mts241alikhlash/ui'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { VueQueryPlugin } from '@tanstack/vue-query'
import { createPinia } from 'pinia'
import { createApp } from 'vue'
import type { App, Component } from 'vue'
import type { Router } from 'vue-router'
import { authService, configureAuth } from '../auth'
import { queryClient } from '../reference-data'

interface MountOptions {
  router: Router
  auth: Parameters<typeof configureAuth>[0]
  setup?: (app: App) => void
}

export async function mountApp({
  router,
  auth,
  setup,
}: MountOptions): Promise<void> {
  addErrorSentences(identityErrors)
  configureAuth(auth)

  const app = createApp(AppRoot as Component)
  app.config.errorHandler = (error) => console.error(error)
  app.use(createPinia()).use(VueQueryPlugin, { queryClient })
  setup?.(app)

  const restored = authService
    .restoreSession()
    .catch((error) => console.error(error))
  const firstPage = router.resolve(router.options.history.location)
  if (!firstPage.meta.isPublic) await restored
  app.use(router).mount('#app')
}
