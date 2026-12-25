import { describe, expect, it } from 'vitest'
import type { StudentBillItem } from '../../shared/types'
import {
  buildFeeTypeBillingProgress,
  buildGradeBillingProgress,
  buildStudentMonthlyMatrix,
} from './billingRecap'

function makeBill(overrides: Partial<StudentBillItem>): StudentBillItem {
  return {
    id: 'bill-1',
    billNumber: 'INV-1',
    payerUserId: 'u-1',
    payerKind: 'STUDENT',
    payerNameSnapshot: 'Ahmad',
    payerCodeSnapshot: '241001',
    admissionApplicationId: null,
    studentId: 's-1',
    academicYearId: 'ay-1',
    semesterId: 'sem-1',
    periodYear: 2026,
    periodMonth: 7,
    issueDate: '2026-07-01T00:00:00.000Z',
    dueDate: '2026-07-10T00:00:00.000Z',
    isOpeningBalance: false,
    feePackageId: null,
    totalAmount: 150000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    paidAmount: 150000,
    remainingAmount: 0,
    scheduleStatus: 'SETTLED',
    status: 'PAID',
    maxInstallmentSemesters: null,
    note: null,
    voidReason: null,
    issueJournalEntryId: 'je-1',
    createdById: 'admin',
    createdAt: '2026-07-01T00:00:00.000Z',
    updatedAt: '2026-07-01T00:00:00.000Z',
    items: [],
    adjustments: [],
    ...overrides,
  }
}

describe('billingRecap utils', () => {
  it('builds 12-month academic-year matrix (Jul..Jun) ignoring voided bills and summarizing non-monthly bills', () => {
    const result = buildStudentMonthlyMatrix([
      makeBill({
        id: 'b-jul',
        periodMonth: 7,
        totalAmount: 150000,
        paidAmount: 150000,
        remainingAmount: 0,
        scheduleStatus: 'SETTLED',
        status: 'PAID',
      }),
      makeBill({
        id: 'b-aug',
        periodMonth: 8,
        totalAmount: 150000,
        paidAmount: 50000,
        remainingAmount: 100000,
        scheduleStatus: 'RUNNING',
        status: 'PARTIAL',
      }),
      makeBill({
        id: 'b-sep',
        periodMonth: 9,
        totalAmount: 150000,
        paidAmount: 0,
        remainingAmount: 150000,
        scheduleStatus: 'RUNNING',
        status: 'OPEN',
      }),
      makeBill({
        id: 'b-void',
        periodMonth: 10,
        totalAmount: 150000,
        paidAmount: 0,
        remainingAmount: 0,
        status: 'VOIDED',
      }),
      makeBill({
        id: 'b-ppdb',
        periodYear: null,
        periodMonth: null,
        totalAmount: 500000,
        paidAmount: 200000,
        remainingAmount: 300000,
        scheduleStatus: 'RUNNING',
        status: 'PARTIAL',
      }),
    ])

    expect(result.hasMonthlyBills).toBe(true)
    expect(result.months).toHaveLength(12)
    expect(result.months[0]).toMatchObject({
      month: 7,
      billed: 150000,
      paid: 150000,
      remaining: 0,
      status: 'PAID',
    })
    expect(result.months[1]).toMatchObject({
      month: 8,
      status: 'PARTIAL',
      remaining: 100000,
    })
    expect(result.months[2]).toMatchObject({
      month: 9,
      status: 'OPEN',
      remaining: 150000,
    })
    expect(result.months[3]).toMatchObject({
      month: 10,
      status: 'NONE',
      billed: 0,
    })
    expect(result.months[11]?.month).toBe(6)
    expect(result.nonMonthlySummary).toEqual({
      count: 1,
      billed: 500000,
      paid: 200000,
      remaining: 300000,
    })
  })

  it('aggregates billing progress by grade and by fee type with percentages and totals', () => {
    const bills = [
      makeBill({
        id: 'b-1',
        payerUserId: 'u-1',
        totalAmount: 200000,
        paidAmount: 200000,
        remainingAmount: 0,
        scheduleStatus: 'SETTLED',
        status: 'PAID',
        items: [
          {
            id: 'i-1',
            billId: 'b-1',
            payerUserId: 'u-1',
            feeTypeId: 'ft-spp',
            fundId: 'f-1',
            categoryId: 'c-1',
            receivableCoaId: 'coa-1',
            revenueCoaId: 'coa-2',
            description: 'SPP Juli',
            periodYear: 2026,
            periodMonth: 7,
            amount: 200000,
            waivedAmount: 0,
            writtenOffAmount: 0,
            paidAmount: 200000,
            remainingAmount: 0,
            isVoided: false,
            createdAt: '',
            updatedAt: '',
          },
        ],
      }),
      makeBill({
        id: 'b-2',
        payerUserId: 'u-2',
        totalAmount: 200000,
        paidAmount: 100000,
        remainingAmount: 100000,
        scheduleStatus: 'RUNNING',
        status: 'PARTIAL',
        items: [
          {
            id: 'i-2',
            billId: 'b-2',
            payerUserId: 'u-2',
            feeTypeId: 'ft-spp',
            fundId: 'f-1',
            categoryId: 'c-1',
            receivableCoaId: 'coa-1',
            revenueCoaId: 'coa-2',
            description: 'SPP Juli',
            periodYear: 2026,
            periodMonth: 7,
            amount: 200000,
            waivedAmount: 0,
            writtenOffAmount: 0,
            paidAmount: 100000,
            remainingAmount: 100000,
            isVoided: false,
            createdAt: '',
            updatedAt: '',
          },
        ],
      }),
      makeBill({
        id: 'b-3',
        payerUserId: 'u-app',
        payerKind: 'APPLICANT',
        totalAmount: 500000,
        paidAmount: 0,
        remainingAmount: 500000,
        scheduleStatus: 'RUNNING',
        status: 'OPEN',
        items: [
          {
            id: 'i-3',
            billId: 'b-3',
            payerUserId: 'u-app',
            feeTypeId: 'ft-ppdb',
            fundId: 'f-2',
            categoryId: 'c-2',
            receivableCoaId: 'coa-1',
            revenueCoaId: 'coa-3',
            description: 'Uang Gedung',
            periodYear: null,
            periodMonth: null,
            amount: 500000,
            waivedAmount: 0,
            writtenOffAmount: 0,
            paidAmount: 0,
            remainingAmount: 500000,
            isVoided: false,
            createdAt: '',
            updatedAt: '',
          },
        ],
      }),
    ]

    const gradeMap = new Map([
      ['u-1', 'Kelas VII'],
      ['u-2', 'Kelas VII'],
    ])
    const gradeRecap = buildGradeBillingProgress(bills, gradeMap)
    expect(gradeRecap.rows).toEqual([
      {
        groupName: 'Kelas VII',
        payerCount: 2,
        billCount: 2,
        billed: 400000,
        paid: 300000,
        remaining: 100000,
        progressPercent: 75,
      },
      {
        groupName: 'Pendaftar PPDB',
        payerCount: 1,
        billCount: 1,
        billed: 500000,
        paid: 0,
        remaining: 500000,
        progressPercent: 0,
      },
    ])
    expect(gradeRecap.totals).toEqual({
      payerCount: 3,
      billCount: 3,
      billed: 900000,
      paid: 300000,
      remaining: 600000,
      progressPercent: 33.3,
    })

    const feeTypeMap = new Map([
      ['ft-spp', { code: 'SPP', name: 'SPP Bulanan' }],
      ['ft-ppdb', { code: 'PPDB', name: 'Uang Gedung' }],
    ])
    const feeRecap = buildFeeTypeBillingProgress(bills, feeTypeMap)
    expect(feeRecap.rows[0]).toMatchObject({
      feeTypeId: 'ft-ppdb',
      label: 'PPDB - Uang Gedung',
      itemCount: 1,
      billed: 500000,
      paid: 0,
      remaining: 500000,
      progressPercent: 0,
    })
    expect(feeRecap.rows[1]).toMatchObject({
      feeTypeId: 'ft-spp',
      label: 'SPP - SPP Bulanan',
      itemCount: 2,
      billed: 400000,
      paid: 300000,
      remaining: 100000,
      progressPercent: 75,
    })
  })
})
