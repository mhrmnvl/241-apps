import {
  FileSpreadsheet,
  NotebookPen,
  Receipt,
  SlidersHorizontal,
  Wallet,
} from '@lucide/vue'
import type { MenuItem } from '@mts241alikhlash/web-shared/types/menu.types'

export const financeMenuItems: MenuItem[] = [
  {
    key: 'cash',
    title: 'Kas & Bank',
    url: '#',
    icon: Wallet,
    items: [
      {
        key: 'transactions',
        title: 'Kas Harian',
        url: '/transactions',
        requiredAnyPermission: [
          'finance-transactions.create',
          'finance-transactions.approve',
        ],
      },
      {
        key: 'transfers',
        title: 'Pindah Kas & Pos',
        url: '/transfers',
        requiredAnyPermission: [
          'finance-transactions.create',
          'finance-transactions.approve',
          'finance-fund-transfers.manage',
        ],
      },
      {
        key: 'approvals',
        title: 'Persetujuan Keluar',
        url: '/approvals',
        requiredPermission: 'finance-transactions.approve',
      },
    ],
  },
  {
    key: 'billing',
    title: 'Tagihan & Tabungan',
    url: '#',
    icon: Receipt,
    items: [
      {
        key: 'bills',
        title: 'Tagihan & Tunggakan',
        url: '/bills',
        requiredAnyPermission: [
          'finance-bills.create',
          'finance-bills.adjust',
          'finance-bills.void',
        ],
      },
      {
        key: 'payments',
        title: 'Pembayaran Loket',
        url: '/payments',
        requiredAnyPermission: [
          'finance-payments.create',
          'finance-payments.void',
        ],
      },
      {
        key: 'deposits',
        title: 'Setor Bendahara',
        url: '/deposits',
        requiredAnyPermission: [
          'finance-payments.create',
          'finance-transactions.approve',
        ],
      },
      {
        key: 'savings',
        title: 'Tabungan Santri',
        url: '/savings',
        requiredAnyPermission: [
          'finance-savings.transact',
          'finance-savings.void',
        ],
      },
    ],
  },
  {
    key: 'reports',
    title: 'Laporan',
    url: '#',
    icon: FileSpreadsheet,
    items: [
      {
        key: 'cashbook',
        title: 'Buku Kas Umum',
        url: '/reports/cashbook',
        requiredPermission: 'finance-reports.read',
      },
      {
        key: 'fund-cashbook',
        title: 'Buku Kas per Pos',
        url: '/reports/fund-cashbook',
        requiredPermission: 'finance-reports.read',
      },
      {
        key: 'accounting-reports',
        title: 'Buku Besar & Neraca',
        url: '/reports/accounting',
        requiredPermission: 'finance-reports.read',
      },
      {
        key: 'arrears-report',
        title: 'Tunggakan & Piutang',
        url: '/reports/arrears',
        requiredPermission: 'finance-reports.read',
      },
      {
        key: 'savings-report',
        title: 'Rekap Tabungan',
        url: '/reports/savings',
        requiredPermission: 'finance-reports.read',
      },
    ],
  },
  {
    key: 'accounting',
    title: 'Akuntansi',
    url: '#',
    icon: NotebookPen,
    items: [
      {
        key: 'journals',
        title: 'Jurnal & Penyesuaian',
        url: '/journals',
        requiredPermission: 'finance-journals.manage',
      },
      {
        key: 'budgets',
        title: 'Anggaran RAPBM',
        url: '/budgets',
        requiredPermission: 'finance-budgets.read',
      },
      {
        key: 'integrations',
        title: 'Tarik PPDB & Gaji',
        url: '/integrations',
        requiredPermission: 'finance-integrations.post',
      },
    ],
  },
  {
    key: 'settings',
    title: 'Pengaturan',
    url: '#',
    icon: SlidersHorizontal,
    items: [
      {
        key: 'funds',
        title: 'Pos & Kategori',
        url: '/settings/funds',
        requiredPermission: 'finance-funds.manage',
      },
      {
        key: 'accounts',
        title: 'Bagan Akun & Kas',
        url: '/settings/accounts',
        requiredPermission: 'finance-accounts.manage',
      },
      {
        key: 'periods',
        title: 'Periode & Saldo Awal',
        url: '/settings/periods',
        requiredAnyPermission: [
          'finance-periods.close',
          'finance-periods.reopen',
          'finance-journals.manage',
        ],
      },
      {
        key: 'fee-configs',
        title: 'Paket & Tarif',
        url: '/fee-configs',
        requiredPermission: 'finance-fee-configs.manage',
      },
    ],
  },
]
