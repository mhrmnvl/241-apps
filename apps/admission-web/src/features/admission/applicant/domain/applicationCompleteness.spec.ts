import { describe, expect, it } from 'vitest'
import { applicationCompleteness } from './applicationCompleteness'
import {
  blankAddress,
  blankParent,
  blankPersonal,
  blankSchool,
} from './formMappers'

const LIFE_STATUSES = [{ id: 'ls-alive', name: 'Masih hidup' }]

describe('applicationCompleteness', () => {
  it('flags missing postalCode on step 2 and shared student-parent NIK on step 1', () => {
    const items = applicationCompleteness({
      personal: {
        ...blankPersonal(),
        fullName: 'Budi',
        gender: 'MALE',
        birthPlace: 'Bandung',
        birthDate: '2014-05-01',
        nik: '3204010101140001',
        religionId: 'rel-1',
        financingSourceId: 'fin-1',
      },
      parents: [
        {
          ...blankParent('FATHER', true),
          name: 'Ahmad',
          nik: '3204010101140001',
          birthPlace: 'Bandung',
          birthDate: '1980-01-01',
          phone: '081234567890',
          occupationId: 'occ-1',
          lifeStatusId: 'ls-alive',
        },
      ],
      address: {
        ...blankAddress(),
        street: 'Jl. Pesantren',
        rt: '01',
        rw: '02',
        postalCode: '',
        provinceCode: '32',
        regencyCode: '3204',
        districtCode: '320401',
        villageCode: '3204012001',
        studentResidenceId: 'res-1',
        travelDistanceId: 'dist-1',
        travelTimeId: 'time-1',
        transportationId: 'trans-1',
      },
      school: {
        ...blankSchool(),
        previousSchoolName: 'SDN 1',
        graduationYear: String(new Date().getFullYear()),
      },
      achievements: [],
      scholarships: [],
      lifeStatuses: LIFE_STATUSES,
      scholarshipCategories: [],
      documentTypes: [
        { id: 'dt-kk', name: 'Kartu Keluarga', requirement: 'REQUIRED' },
      ],
      documents: [],
    })

    expect(items[0]?.done).toBe(true)
    expect(items[1]?.done).toBe(false)
    expect(items[1]?.detail).toContain('NIK ayah sama dengan NIK santri')
    expect(items[2]?.done).toBe(false)
    expect(items[5]?.done).toBe(false)
    expect(items[5]?.detail).toContain('Kartu Keluarga')
  })
})
