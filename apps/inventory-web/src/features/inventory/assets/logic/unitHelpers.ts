import {
  isLoanManagedStatusKey,
  isLockedUnitStatusKey,
} from '../../reference-data/types'
import type { InventoryStatus } from '../../reference-data/types'
import type { InventoryAsset, InventoryAssetUnit } from '../types'

export function filterAssignableStatuses(
  statuses: readonly InventoryStatus[],
): InventoryStatus[] {
  return statuses.filter((status) => !isLoanManagedStatusKey(status.systemKey))
}

export function isUnitLocked(
  unit: InventoryAssetUnit,
  statuses: readonly InventoryStatus[],
): boolean {
  const status = statuses.find((item) => item.id === unit.statusId)
  if (status) return isLockedUnitStatusKey(status.systemKey)
  return unit.status?.code === 'LOANED' || unit.status?.code === 'LOAN_PENDING'
}

export function resolveNewUnitDefaults(
  asset: InventoryAsset | null | undefined,
  statuses: readonly InventoryStatus[],
): { conditionId: string; statusId: string; locationId: string } | null {
  const first = asset?.units[0]
  if (!first) return null

  const firstStatus = statuses.find((item) => item.id === first.statusId)
  const assignable = filterAssignableStatuses(statuses)
  const firstAssignable =
    firstStatus && !isLoanManagedStatusKey(firstStatus.systemKey)
      ? firstStatus.id
      : undefined
  const fallbackAvailable = assignable.find(
    (item) => item.systemKey === 'AVAILABLE',
  )?.id
  const statusId = firstAssignable ?? fallbackAvailable ?? assignable[0]?.id

  if (!statusId) return null
  return {
    conditionId: first.conditionId,
    locationId: first.locationId,
    statusId,
  }
}

export function countAvailableUnits(
  units: readonly InventoryAssetUnit[],
  statuses: readonly InventoryStatus[],
): number {
  if (statuses.length > 0) {
    const byId = new Map(statuses.map((item) => [item.id, item]))
    return units.filter((unit) => byId.get(unit.statusId)?.allowTransactions)
      .length
  }
  return units.filter((unit) => unit.status?.code === 'AVAILABLE').length
}
