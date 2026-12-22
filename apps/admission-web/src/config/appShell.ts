import type { AppShellConfig } from '@mts241alikhlash/platform/layout'
import { effectivePermissions } from '@/app/providers/router/homeRoute'
import { admissionMenuSections } from './menuConfig'

export const appShell: AppShellConfig = {
  name: 'PSB MTs Persis 241',
  menuSections: admissionMenuSections,
  permissionsFor: effectivePermissions,
}
