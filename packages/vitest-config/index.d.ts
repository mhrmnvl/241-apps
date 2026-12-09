import type { ViteUserConfig } from 'vitest/config'

export function vue(options?: {
  root?: string
  alias?: boolean
}): ViteUserConfig
