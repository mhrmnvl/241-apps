import { policyApi } from '../api/policyApi'
import type { BorrowerType, UpdatePolicyInput } from '../types'

export const policyService = {
  list: () => policyApi.list(),
  update: (borrowerType: BorrowerType, payload: UpdatePolicyInput) =>
    policyApi.update(borrowerType, payload),
}
