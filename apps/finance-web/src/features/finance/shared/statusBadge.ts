import { formatAction } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge, type BadgeVariants } from '@mts241alikhlash/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'

export function voidNote(row: {
  voidReason?: string | null
  voidedByName?: string | null
  voidedAt?: string | null
}): string {
  return [
    row.voidReason,
    formatAction('Dibatalkan', row.voidedByName, row.voidedAt),
  ]
    .filter(Boolean)
    .join(' · ')
}

export function statusBadge(
  label: string,
  variant: BadgeVariants['variant'],
  note?: string | null,
) {
  const badge = h(Badge, { variant }, () => label)
  if (!note) return badge
  return h(TooltipProvider, null, () =>
    h(Tooltip, null, {
      default: () => [
        h(TooltipTrigger, { asChild: true }, () => badge),
        h(TooltipContent, null, () => note),
      ],
    }),
  )
}
