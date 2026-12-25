import { ref } from 'vue'
import { describe, expect, it } from 'vitest'
import {
  buildEmployeeCreatePayload,
  buildEmployeeUpdatePayload,
  getPrimaryPosition,
  positionCategoryLabel,
  resolvePositionChange,
} from './utils'
import {
  employeeCreateSchema,
  employeeEditSchema,
} from './schemas/employeeSchemas'
import { usePositionCategoryFilter } from './composables/usePositionCategoryFilter'
import { employeeRoutes } from './routes'
import type { Employee } from './types'
import type { Position } from '../position/types'

describe('employee schemas, utils, and routes', () => {
  it('aligns employee route permissions with Rust employee-service', () => {
    const byPath = Object.fromEntries(
      employeeRoutes.map((r) => [r.path, r.meta?.requiredPermission]),
    )
    expect(byPath['/staff']).toBe('employees.read')
    expect(byPath['/staff/create']).toBe('employees.create')
    expect(byPath['/staff/accounts']).toBe('employees.read')
  })

  it('sends explicit null when clearing previously populated nip or nuptk (PatchField)', () => {
    const cleared = buildEmployeeUpdatePayload(
      { nip: '', nuptk: '  ', employmentTypeId: 'et-2' },
      { nip: '19800101', nuptk: '99887766' },
    )
    expect(cleared).toEqual({
      nip: null,
      nuptk: null,
      employmentTypeId: 'et-2',
    })

    const untouchedEmpty = buildEmployeeUpdatePayload(
      { nip: '', nuptk: '', employmentTypeId: 'et-2' },
      { nip: null, nuptk: null },
    )
    expect(untouchedEmpty).toEqual({
      nip: undefined,
      nuptk: undefined,
      employmentTypeId: 'et-2',
    })
  })

  it('builds create payload with nip fallback to nik as username', () => {
    const withNip = buildEmployeeCreatePayload({
      name: 'Budi Santoso',
      nik: '3205012345678901',
      gender: 'MALE',
      birthPlace: 'Garut',
      birthDate: '1990-05-01',
      employmentTypeId: 'et-1',
      nip: '199005012020',
      nuptk: '',
      email: '',
      phone: '',
      positionId: '',
    })
    expect(withNip.username).toBe('199005012020')
    expect(withNip.positionId).toBeUndefined()

    const withoutNip = buildEmployeeCreatePayload({
      name: 'Siti Aminah',
      nik: '3205012345678902',
      gender: 'FEMALE',
      birthPlace: 'Garut',
      birthDate: '1992-06-01',
      employmentTypeId: 'et-1',
      nip: '',
      nuptk: '',
      email: 'siti@example.com',
      phone: '08123456789',
      positionId: 'pos-1',
    })
    expect(withoutNip.username).toBe('3205012345678902')
    expect(withoutNip.positionId).toBe('pos-1')
  })

  it('validates create and edit schemas cleanly', () => {
    expect(
      employeeCreateSchema.safeParse({
        name: 'Budi',
        nik: '12345',
        gender: 'MALE',
        birthPlace: 'Garut',
        birthDate: '1990-01-01',
        employmentTypeId: 'et-1',
      }).success,
    ).toBe(false)

    expect(
      employeeEditSchema.safeParse({
        nip: '123',
        nuptk: '',
        employmentTypeId: 'et-1',
        positionId: '',
      }).success,
    ).toBe(true)
  })

  it('resolves primary position change and filters positions by category', () => {
    expect(resolvePositionChange('e1', 'p1', 'p1', 'ep1')).toBeNull()
    expect(resolvePositionChange('e1', 'p2', 'p1', 'ep1')).toEqual({
      employeeId: 'e1',
      positionId: 'p2',
      oldPositionLinkId: 'ep1',
    })

    const positions = ref<Position[]>([
      {
        id: 'p1',
        name: 'Guru IPA',
        code: null,
        isActive: true,
        category: { id: 'c1', code: 'ACADEMIC', name: 'Akademik' },
      },
      {
        id: 'p2',
        name: 'Bendahara',
        code: null,
        isActive: true,
        category: { id: 'c2', code: 'FINANCE', name: 'Keuangan' },
      },
    ])
    const filter = usePositionCategoryFilter(positions)
    expect(filter.categoryOptions.value).toHaveLength(2)
    filter.categoryId.value = 'c2'
    expect(filter.filteredPositions.value.map((p) => p.id)).toEqual(['p2'])
    expect(positionCategoryLabel('ACADEMIC', 'Fallback')).toBe('Akademik')
    expect(
      getPrimaryPosition({
        positions: [
          {
            id: 'ep1',
            positionId: 'p1',
            hireDate: '2026-01-01',
            isPrimary: true,
            position: positions.value[0],
          },
        ],
      } as Employee),
    ).toBe('Guru IPA')
  })
})
