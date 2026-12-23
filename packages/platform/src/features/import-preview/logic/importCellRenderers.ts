import { h, type VNode } from 'vue'
import { AlertCircle, AlertTriangle, CheckCircle2 } from '@lucide/vue'
import { Switch } from '@mts241alikhlash/ui/switch'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import {
  refusalSentence,
  type Refusal,
} from '@mts241alikhlash/web-shared/utils/error-sentences'
import { cn } from '@mts241alikhlash/web-shared/utils/utils'
import type { ImportPreviewRow } from '../types'

export function readFieldValue<TData extends object>(
  data: TData | null | undefined,
  key: string,
): unknown {
  if (!data) return undefined
  return Reflect.get(data, key)
}

export function toDisplayText(value: unknown): string | null {
  if (typeof value === 'string' && value !== '') return value
  if (typeof value === 'number') return String(value)
  return null
}

function issueText(issues: Refusal[] = []): string {
  return issues.map(refusalSentence).join(' ')
}

export function renderTooltip(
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

export function renderCellWithError<TData extends object>(
  row: ImportPreviewRow<TData>,
  field: string,
  displayText: string | null,
): VNode {
  const detail = issueText(
    row.issues?.filter((issue) => issue.data.field === field),
  )

  if (!detail) {
    return h('span', { class: 'truncate' }, displayText ?? '-')
  }

  const iconColor =
    row.status === 'FAILED' ? 'text-destructive' : 'text-warning'

  if (!displayText) {
    return renderTooltip(
      h('div', { class: 'flex w-full items-center justify-center' }, [
        h(AlertCircle, { class: cn('size-5 shrink-0 cursor-help', iconColor) }),
      ]),
      detail,
    )
  }

  return h('div', { class: 'flex items-center gap-1.5' }, [
    h('span', { class: 'truncate' }, displayText),
    renderTooltip(
      h(AlertCircle, { class: cn('size-4 shrink-0 cursor-help', iconColor) }),
      detail,
    ),
  ])
}

export function renderMaskedPasswordCell(): VNode {
  return renderTooltip(
    h(
      'div',
      { class: 'flex w-full cursor-help items-center justify-center gap-1' },
      [
        h('span', { class: 'text-muted-foreground' }, '******'),
        h(AlertTriangle, { class: 'size-4 shrink-0 text-warning' }),
      ],
    ),
    'Kata Sandi tidak dapat diperbarui',
  )
}

export function renderActionCell<TData extends object>(
  row: ImportPreviewRow<TData>,
  actions: Record<number, 'update' | 'skip'>,
  loading: boolean,
  onActionChange: (row: number, action: 'update' | 'skip') => void,
): VNode {
  const tooltipClass = 'max-w-[280px] break-words text-xs z-50'
  if (row.status === 'FAILED') {
    return renderTooltip(
      h(
        'div',
        { class: 'flex w-full cursor-help items-center justify-center' },
        [h(AlertCircle, { class: 'size-5 shrink-0 text-destructive' })],
      ),
      issueText(row.issues) || 'Tidak akan diimpor',
      tooltipClass,
    )
  }
  if (row.status === 'SUCCESS') {
    return renderTooltip(
      h(
        'div',
        { class: 'flex w-full cursor-help items-center justify-center' },
        [h(CheckCircle2, { class: 'size-5 shrink-0 text-success' })],
      ),
      'Data baru',
      tooltipClass,
    )
  }

  const isUpdate = actions[row.row] === 'update'
  return h('div', { class: 'flex items-center justify-center' }, [
    renderTooltip(
      h('div', { class: 'flex items-center' }, [
        h(Switch, {
          modelValue: isUpdate,
          disabled: loading,
          'onUpdate:modelValue': (val: boolean) => {
            onActionChange(row.row, val ? 'update' : 'skip')
          },
        }),
      ]),
      isUpdate ? 'Perbarui' : 'Lewati',
      tooltipClass,
    ),
  ])
}
