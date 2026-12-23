import { CASHIER_DEPOSIT_SOURCE_LABELS } from '../../shared/config'
import type { UnremittedCashReceiptItem } from '../../shared/types'

export function receiptDescription(
  receipt: Pick<UnremittedCashReceiptItem, 'sourceType' | 'description'>,
): string {
  return (
    receipt.description ?? CASHIER_DEPOSIT_SOURCE_LABELS[receipt.sourceType]
  )
}
