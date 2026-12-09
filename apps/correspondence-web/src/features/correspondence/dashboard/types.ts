import type { components } from '@mts241alikhlash/correspondence-api'

export type DashboardSummary = components['schemas']['DashboardSummary']
export type LookupContext = components['schemas']['LookupContext']
export type SchoolProfileRef = components['schemas']['SchoolProfileRef']

export interface DashboardQuickAction {
  key: string
  label: string
  description: string
  to: string
}
