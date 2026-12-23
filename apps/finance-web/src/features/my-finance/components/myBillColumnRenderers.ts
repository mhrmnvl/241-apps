import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import {
  BILL_STATUS_LABELS,
  BILL_STATUS_VARIANTS,
} from '@/features/finance/shared/config'
import type { StudentBillItem } from '@/features/finance/shared/types'
import {
  classifyInstallmentSchedule,
  type InstallmentScheduleStatus,
} from '../services/myFinanceService'

export const SCHEDULE_LABELS: Record<InstallmentScheduleStatus, string> = {
  OVERDUE: 'Menunggak',
  RUNNING: 'Cicilan Berjalan',
  SETTLED: 'Selesai',
}

export const SCHEDULE_VARIANTS: Record<
  InstallmentScheduleStatus,
  'destructive' | 'info' | 'secondary'
> = {
  OVERDUE: 'destructive',
  RUNNING: 'info',
  SETTLED: 'secondary',
}

export function renderScheduleBadge(row: StudentBillItem) {
  const schedule = classifyInstallmentSchedule(row)
  return h(
    Badge,
    { variant: SCHEDULE_VARIANTS[schedule] },
    () => SCHEDULE_LABELS[schedule],
  )
}

export function renderBillStatusBadge(row: StudentBillItem) {
  const badge = h(
    Badge,
    { variant: BILL_STATUS_VARIANTS[row.status] },
    () => BILL_STATUS_LABELS[row.status],
  )
  if (!row.voidReason) return badge
  return h(TooltipProvider, null, () =>
    h(Tooltip, null, {
      default: () => [
        h(TooltipTrigger, { asChild: true }, () => badge),
        h(TooltipContent, null, () => row.voidReason),
      ],
    }),
  )
}

export function formatBillItemsSummary(row: StudentBillItem): string {
  const activeItems = row.items.filter((item) => !item.isVoided)
  if (activeItems.length === 0) return '-'
  return activeItems
    .map(
      (item) =>
        `${item.description} (Dibayar ${formatRupiah(item.paidAmount)}, Sisa ${formatRupiah(item.remainingAmount)})`,
    )
    .join('; ')
}

export function renderBillItemsCell(row: StudentBillItem) {
  const activeItems = row.items.filter((item) => !item.isVoided)
  if (activeItems.length === 0) return '-'
  return h(
    'ul',
    { class: 'space-y-1 text-control' },
    activeItems.map((item) =>
      h('li', { key: item.id, class: 'flex flex-col' }, [
        h('span', { class: 'font-medium text-foreground' }, item.description),
        h(
          'span',
          { class: 'text-muted-foreground tabular-nums' },
          `Dibayar ${formatRupiah(item.paidAmount)} · Sisa ${formatRupiah(item.remainingAmount)}`,
        ),
      ]),
    ),
  )
}

export function renderRupiahCell(amount: number, strong = false) {
  return h(
    'span',
    {
      class: strong
        ? 'font-semibold tabular-nums whitespace-nowrap'
        : 'tabular-nums whitespace-nowrap',
    },
    formatRupiah(amount),
  )
}
