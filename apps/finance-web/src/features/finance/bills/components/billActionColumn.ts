import { h } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { StudentBillItem, TableColumn } from '../../shared/types'

export function createBillActionColumn(options: {
  onView: (row: StudentBillItem) => void
  canPay?: boolean
  onPay?: (row: StudentBillItem) => void
}): TableColumn<StudentBillItem> {
  return {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) => {
      const payable =
        Boolean(options.canPay && options.onPay) &&
        (row.original.status === 'OPEN' || row.original.status === 'PARTIAL') &&
        row.original.remainingAmount > 0
      return h('div', { class: 'inline-flex items-center gap-1' }, [
        payable
          ? h(
              Button,
              {
                type: 'button',
                variant: 'outline',
                size: 'sm',
                'data-testid': `bill-pay-button-${row.original.id}`,
                onClick: (event: Event) => {
                  event.stopPropagation()
                  options.onPay?.(row.original)
                },
              },
              () => 'Bayar',
            )
          : null,
        h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'sm',
            'data-testid': `bill-detail-button-${row.original.id}`,
            onClick: (event: Event) => {
              event.stopPropagation()
              options.onView(row.original)
            },
          },
          () => 'Detail',
        ),
      ])
    },
  }
}
