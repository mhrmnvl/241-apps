import { ethicsApi } from '../api/ethicsApi'
import type {
  CreateEthicsRuleInput,
  ListEthicsRulesQuery,
  UpdateEthicsRuleInput,
} from '../types'

export const ethicsService = {
  list: (query?: ListEthicsRulesQuery) => ethicsApi.list(query),
  getById: (id: string) => ethicsApi.getById(id),
  create: (body: CreateEthicsRuleInput) => ethicsApi.create(body),
  update: (id: string, body: UpdateEthicsRuleInput) =>
    ethicsApi.update(id, body),
  remove: (id: string) => ethicsApi.remove(id),
}
