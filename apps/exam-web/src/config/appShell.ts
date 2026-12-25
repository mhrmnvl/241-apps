import type { AppShellConfig } from '@mts241alikhlash/platform/layout'
import { usePackageSidebarMenu } from '@/features/exam-package/composables/usePackageSidebarMenu'
import { menuSections } from './menuConfig'

export const appShell: AppShellConfig = {
  menuSections: () => usePackageSidebarMenu(menuSections).resolvedMenuSections,
}
