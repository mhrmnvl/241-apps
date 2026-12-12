import type {
  BillLineItem,
  FeeTypeItem,
  StudentBillItem,
} from '../../shared/types'

export const ACTIVITY_GROUP_ORDER = [
  'PPDB',
  'SPP',
  'LDKS',
  'PAT',
  'ASAS',
  'UJIAN_AKHIR',
  'LAINNYA',
] as const

export type ActivityGroupKey = (typeof ACTIVITY_GROUP_ORDER)[number]

export const ACTIVITY_GROUP_LABELS: Record<ActivityGroupKey, string> = {
  PPDB: 'PPDB',
  SPP: 'SPP',
  LDKS: 'LDKS',
  PAT: 'PAT',
  ASAS: 'ASAS',
  UJIAN_AKHIR: 'Ujian Akhir',
  LAINNYA: 'Lainnya',
}

export interface GroupedPayableEntry {
  bill: StudentBillItem
  item: BillLineItem
}

export interface PayableActivityGroup {
  key: ActivityGroupKey
  label: string
  entries: GroupedPayableEntry[]
  totalRemaining: number
}

export function classifyActivityGroup(
  item: BillLineItem,
  feeTypesById: ReadonlyMap<string, FeeTypeItem>,
): ActivityGroupKey {
  const feeType = feeTypesById.get(item.feeTypeId)
  const code = feeType?.code.toUpperCase() ?? ''
  const desc = item.description.toUpperCase()

  if (code.startsWith('PPDB_') || code === 'PPDB' || desc.includes('PPDB')) {
    return 'PPDB'
  }
  if (code.startsWith('SPP') || /\bSPP\b/.test(desc)) {
    return 'SPP'
  }
  if (code === 'LDKS' || /\bLDKS\b/.test(desc)) {
    return 'LDKS'
  }
  if (code === 'PAT' || /\bPAT\b/.test(desc)) {
    return 'PAT'
  }
  if (code === 'ASAS' || /\bASAS\b/.test(desc)) {
    return 'ASAS'
  }
  if (code === 'UJIAN_AKHIR' || desc.includes('UJIAN AKHIR')) {
    return 'UJIAN_AKHIR'
  }
  return 'LAINNYA'
}

export function groupPayableBillsByActivity(
  bills: readonly StudentBillItem[],
  feeTypesById: ReadonlyMap<string, FeeTypeItem>,
): PayableActivityGroup[] {
  const buckets = new Map<ActivityGroupKey, GroupedPayableEntry[]>()
  for (const bill of bills) {
    for (const item of bill.items) {
      if (item.isVoided || item.remainingAmount <= 0) continue
      const groupKey = classifyActivityGroup(item, feeTypesById)
      const list = buckets.get(groupKey)
      if (list) list.push({ bill, item })
      else buckets.set(groupKey, [{ bill, item }])
    }
  }
  const result: PayableActivityGroup[] = []
  for (const key of ACTIVITY_GROUP_ORDER) {
    const entries = buckets.get(key)
    if (!entries || entries.length === 0) continue
    result.push({
      key,
      label: ACTIVITY_GROUP_LABELS[key],
      entries,
      totalRemaining: entries.reduce(
        (sum, entry) => sum + entry.item.remainingAmount,
        0,
      ),
    })
  }
  return result
}
