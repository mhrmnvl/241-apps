import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  BUDGET_PLAN_STATUS_LABELS,
  BUDGET_PLAN_STATUS_VARIANTS,
} from '../../shared/config'
import { formatAccountingDate, formatRupiah } from '../../shared/format'
import type { BudgetPlanItem, TableColumn } from '../../shared/types'

export function createBudgetColumns(options: {
  academicYearsById: Map<string, string>
  canManage: boolean
  canApprove: boolean
  onView: (plan: BudgetPlanItem) => void
  onEdit: (plan: BudgetPlanItem) => void
  onApprove: (plan: BudgetPlanItem) => void
  onRevise: (plan: BudgetPlanItem) => void
}): TableColumn<BudgetPlanItem>[] {
  return [
    {
      id: 'name',
      accessorKey: 'name',
      header: 'Nama Rencana & Tahun Ajaran',
      meta: { mobile: 'title', strong: true },
      cell: ({ row }) => {
        const plan = row.original
        const yearName =
          options.academicYearsById.get(plan.academicYearId) ??
          plan.academicYearId
        return h('div', { class: 'space-y-0.5' }, [
          h('div', { class: 'font-medium text-foreground' }, plan.name),
          h(
            'div',
            { class: 'text-xs text-muted-foreground' },
            `${yearName} (Versi ${plan.version})`,
          ),
        ])
      },
    },
    {
      id: 'period',
      accessorFn: (row) => `${row.startDate}-${row.endDate}`,
      header: 'Periode Berlaku',
      meta: {
        mobileLabel: 'Periode',
        mobileValue: (row: BudgetPlanItem) =>
          `${formatAccountingDate(row.startDate)} - ${formatAccountingDate(row.endDate)}`,
      },
      cell: ({ row }) => {
        const plan = row.original
        return `${formatAccountingDate(plan.startDate)} - ${formatAccountingDate(plan.endDate)}`
      },
    },
    {
      id: 'totalPlannedInflow',
      accessorKey: 'totalPlannedInflow',
      header: 'Target Pemasukan',
      meta: {
        align: 'right',
        mobileLabel: 'Target Pemasukan',
        mobileValue: (row: BudgetPlanItem) =>
          formatRupiah(row.totalPlannedInflow),
      },
      cell: ({ row }) => formatRupiah(row.original.totalPlannedInflow),
    },
    {
      id: 'totalPlannedOutflow',
      accessorKey: 'totalPlannedOutflow',
      header: 'Pagu Pengeluaran',
      meta: {
        align: 'right',
        mobileLabel: 'Pagu Pengeluaran',
        mobileValue: (row: BudgetPlanItem) =>
          formatRupiah(row.totalPlannedOutflow),
      },
      cell: ({ row }) => formatRupiah(row.original.totalPlannedOutflow),
    },
    {
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      meta: {
        mobileLabel: 'Status',
        mobileValue: (row: BudgetPlanItem) =>
          BUDGET_PLAN_STATUS_LABELS[row.status],
      },
      cell: ({ row }) => {
        const status = row.original.status
        return h(
          Badge,
          { variant: BUDGET_PLAN_STATUS_VARIANTS[status] },
          () => BUDGET_PLAN_STATUS_LABELS[status],
        )
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'right', fixed: true },
      cell: ({ row }) => {
        const plan = row.original
        const items: { label: string; onClick: () => void }[] = []
        if (options.canApprove && plan.status === 'DRAFT') {
          items.push({
            label: 'Setujui RAPBM',
            onClick: () => options.onApprove(plan),
          })
        }
        if (options.canManage && plan.status === 'APPROVED') {
          items.push({
            label: 'Buat Revisi Baru',
            onClick: () => options.onRevise(plan),
          })
        }
        return h(ActionCell, {
          'data-budget-id': plan.id,
          viewLabel: 'Detail',
          hideEdit: !options.canManage || plan.status !== 'DRAFT',
          hideDelete: true,
          items,
          onView: () => options.onView(plan),
          onEdit: () => options.onEdit(plan),
        })
      },
    },
  ]
}
