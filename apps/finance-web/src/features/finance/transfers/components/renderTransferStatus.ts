import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { TRANSFER_STATUS_LABELS } from '../../shared/config'

export function renderTransferStatus<
  T extends { status: 'POSTED' | 'VOIDED'; voidReason?: string | null },
>(row: T) {
  const badge = h(
    Badge,
    { variant: row.status === 'POSTED' ? 'success' : 'outline' },
    () => TRANSFER_STATUS_LABELS[row.status],
  )
  if (!row.voidReason) return badge
  return h(TooltipProvider, null, () =>
    h(Tooltip, null, {
      default: () => [
        h(TooltipTrigger, { asChild: true }, () => badge),
        h(TooltipContent, null, () => row.voidReason!),
      ],
    }),
  )
}
