import type { AppShellConfig } from '@mts241alikhlash/platform/layout'
import { useAssessmentMenuSections } from './useAssessmentMenuSections'

export const appShell: AppShellConfig = {
  menuSections: useAssessmentMenuSections,
}
