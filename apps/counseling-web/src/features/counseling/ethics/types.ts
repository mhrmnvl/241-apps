import type { components, operations } from '@mts241alikhlash/counseling-api'

export type EthicsRule = components['schemas']['EthicsRule']
export type EthicsSeverity = components['schemas']['EthicsSeverity']
export type EthicsSortBy = components['schemas']['EthicsSortBy']
export type CreateEthicsRuleInput =
  components['schemas']['CreateEthicsRuleInput']
export type UpdateEthicsRuleInput =
  components['schemas']['UpdateEthicsRuleInput']
export type ListEthicsRulesQuery =
  operations['handle_list_ethics_rules']['parameters']['query']
