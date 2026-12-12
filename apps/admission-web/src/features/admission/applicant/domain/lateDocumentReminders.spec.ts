import { describe, expect, it } from 'vitest'
import { lateDocumentReminders } from './lateDocumentReminders'

describe('lateDocumentReminders', () => {
  it('returns only LATER documents that are missing or rejected', () => {
    const reminders = lateDocumentReminders(
      [
        {
          id: 'dt-1',
          code: 'KK',
          name: 'Kartu Keluarga',
          isRequired: true,
          requirement: 'REQUIRED',
          lateDueMonths: null,
          isActive: true,
          sortOrder: 1,
          dueDate: null,
        },
        {
          id: 'dt-2',
          code: 'IJAZAH',
          name: 'Ijazah SD',
          isRequired: false,
          requirement: 'LATER',
          lateDueMonths: 3,
          isActive: true,
          sortOrder: 2,
          dueDate: '2026-10-01',
        },
        {
          id: 'dt-3',
          code: 'SKHUN',
          name: 'SKL',
          isRequired: false,
          requirement: 'LATER',
          lateDueMonths: 2,
          isActive: true,
          sortOrder: 3,
          dueDate: '2026-09-01',
        },
      ],
      [
        { documentTypeId: 'dt-2', status: 'REJECTED', note: 'Buram' },
        { documentTypeId: 'dt-3', status: 'PENDING', note: null },
      ],
    )

    expect(reminders).toEqual([
      { name: 'Ijazah SD', dueDate: '2026-10-01', note: 'Buram' },
    ])
  })
})
