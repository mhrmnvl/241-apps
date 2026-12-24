import type { AppShellConfig } from '@mts241alikhlash/platform/layout'
import { effectivePermissions } from '@/app/providers/router/homeRoute'
import { admissionMenuSections } from './menuConfig'

export const appShell: AppShellConfig = {
  menuSections: admissionMenuSections,
  permissionsFor: effectivePermissions,
}
