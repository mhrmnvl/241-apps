import type { AppShellConfig } from '@mts241alikhlash/platform/layout'
import { useAssessmentMenuSections } from './useAssessmentMenuSections'

export const appShell: AppShellConfig = {
  name: '241 Assessment',
  menuSections: useAssessmentMenuSections,
}
