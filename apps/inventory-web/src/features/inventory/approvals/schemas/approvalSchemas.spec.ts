import { describe, expect, it } from 'vitest'
import {
  buildApprovalActionInput,
  buildCreateWorkflowInput,
  WORKFLOW_TARGET_ENTITY,
  validateWorkflowDraft,
} from './approvalSchemas'

describe('approvalSchemas', () => {
  it('validates workflow draft names, role codes, step 1 mandatory, and monotonic optionality', () => {
    expect(
      validateWorkflowDraft({
        name: '   ',
        description: '',
        steps: [{ approverRoleCode: 'SARPRAS', isMandatory: true }],
      }),
    ).toBe('Nama alur wajib diisi.')

    expect(
      validateWorkflowDraft({
        name: 'Alur Pinjam',
        description: '',
        steps: [],
      }),
    ).toBe('Alur membutuhkan minimal satu tahap.')

    expect(
      validateWorkflowDraft({
        name: 'Alur Pinjam',
        description: '',
        steps: [{ approverRoleCode: '  ', isMandatory: true }],
      }),
    ).toBe('Setiap tahap harus menyebutkan kode role penyetuju.')

    expect(
      validateWorkflowDraft({
        name: 'Alur Pinjam',
        description: '',
        steps: [{ approverRoleCode: 'SARPRAS', isMandatory: false }],
      }),
    ).toBe(
      'Tahap pertama tidak bisa opsional, tidak ada penyetuju sebelumnya yang memutuskannya.',
    )

    expect(
      validateWorkflowDraft({
        name: 'Alur Pinjam',
        description: '',
        steps: [
          { approverRoleCode: 'SARPRAS', isMandatory: true },
          { approverRoleCode: 'WAKAMAD', isMandatory: false },
          { approverRoleCode: 'KAMAD', isMandatory: true },
        ],
      }),
    ).toBe('Tahap wajib tidak boleh diletakkan setelah tahap opsional.')

    expect(
      validateWorkflowDraft({
        name: 'Alur Pinjam',
        description: '',
        steps: [
          { approverRoleCode: 'SARPRAS', isMandatory: true },
          { approverRoleCode: 'WAKAMAD', isMandatory: false },
          { approverRoleCode: 'KAMAD', isMandatory: false },
        ],
      }),
    ).toBe('')
  })

  it('builds CreateWorkflowInput with InventoryLoan target, sequential steps, and uppercased role codes', () => {
    expect(
      buildCreateWorkflowInput({
        name: '  Persetujuan Peminjaman  ',
        description: '   ',
        steps: [
          { approverRoleCode: ' sarpras ', isMandatory: true },
          { approverRoleCode: ' kamad ', isMandatory: false },
        ],
      }),
    ).toEqual({
      name: 'Persetujuan Peminjaman',
      targetEntity: WORKFLOW_TARGET_ENTITY,
      description: undefined,
      steps: [
        { stepSequence: 1, approverRoleCode: 'SARPRAS', isMandatory: true },
        { stepSequence: 2, approverRoleCode: 'KAMAD', isMandatory: false },
      ],
    })
  })

  it('builds ApproveActionInput with forwardToNextApprover only for APPROVE when next step is optional', () => {
    expect(
      buildApprovalActionInput({
        action: 'APPROVE',
        note: '  Disetujui  ',
        forwardToNextApprover: true,
        canChooseToForward: true,
      }),
    ).toEqual({
      action: 'APPROVE',
      note: 'Disetujui',
      forwardToNextApprover: true,
    })

    expect(
      buildApprovalActionInput({
        action: 'REJECT',
        note: '   ',
        forwardToNextApprover: true,
        canChooseToForward: true,
      }),
    ).toEqual({
      action: 'REJECT',
      note: undefined,
    })

    expect(
      buildApprovalActionInput({
        action: 'APPROVE',
        note: '',
        forwardToNextApprover: true,
        canChooseToForward: false,
      }),
    ).toEqual({
      action: 'APPROVE',
      note: undefined,
    })
  })
})
