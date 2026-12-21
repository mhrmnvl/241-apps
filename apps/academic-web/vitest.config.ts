import { mergeConfig } from 'vitest/config'
import { vue } from '@mts241alikhlash/vitest-config'

export default mergeConfig(vue({ root: import.meta.dirname }), {
  resolve: { conditions: ['browser'] },
  test: { server: { deps: { inline: [/@event-calendar/, /svelte/] } } },
})
