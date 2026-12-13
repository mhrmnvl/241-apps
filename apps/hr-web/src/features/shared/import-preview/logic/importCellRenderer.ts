import { h, type VNode } from 'vue'
import { AlertCircle } from '@lucide/vue'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { cn } from '@mts241alikhlash/web-shared/utils/utils'
import type { ImportColumnDescriptor, ImportPreviewRow } from '../types'
import { formatErrorMessage } from './formatErrorMessage'
import { getFieldErrorDetail } from './getFieldErrorDetail'

export type ImportCellValue = string | number | null | undefined

export function renderImportTooltip(
  triggerNode: VNode,
  text: string,
  contentClass = 'whitespace-nowrap text-xs z-50',
): VNode {
  return h(
    Tooltip,
    {},
    {
      default: () => [
        h(TooltipTrigger, { asChild: true }, () => triggerNode),
        h(TooltipContent, { side: 'top', class: contentClass }, () => text),
      ],
    },
  )
}

export function toDisplayText(value: ImportCellValue): string {
  if (typeof value === 'string' || typeof value === 'number') {
    return String(value)
  }
  return '-'
}

export function renderImportCellWithError<TData>(
  row: ImportPreviewRow<TData>,
  descriptors: ImportColumnDescriptor[],
  aliases: string[],
  displayValue: ImportCellValue,
): VNode {
  const cleanFullError = formatErrorMessage(row.error, descriptors)
  const detail = getFieldErrorDetail(aliases, cleanFullError)

  if (!detail) {
    return h('span', { class: 'truncate' }, toDisplayText(displayValue))
  }

  const iconColor =
    row.status === 'FAILED' ? 'text-destructive' : 'text-warning'

  if (!displayValue) {
    return renderImportTooltip(
      h('div', { class: 'flex w-full items-center justify-center' }, [
        h(AlertCircle, {
          class: cn('h-5 w-5 shrink-0 cursor-help', iconColor),
        }),
      ]),
      detail,
    )
  }

  return h('div', { class: 'flex items-center gap-1.5' }, [
    h('span', { class: 'truncate' }, toDisplayText(displayValue)),
    renderImportTooltip(
      h(AlertCircle, { class: cn('h-4 w-4 shrink-0 cursor-help', iconColor) }),
      detail,
    ),
  ])
}
