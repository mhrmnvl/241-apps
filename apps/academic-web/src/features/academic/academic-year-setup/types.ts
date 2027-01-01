import type { components } from '@mts241alikhlash/academic-api'

export type Setup = components['schemas']['AcademicYearSetupDto']
export type Progress = components['schemas']['SetupProgressDto']
export type CopyRequest = components['schemas']['CopyAcademicYearSetupRequest']
export type Part = CopyRequest['part']
export type CopyResult = components['schemas']['SetupCopyResultDto']
export interface Step {
  title: string
  sentence: string
  done: boolean
  href: string
  part?: Part | 'CLASSROOMS'
  blocker?: string
}
