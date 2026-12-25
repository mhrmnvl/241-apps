import { describe, expect, it } from 'vitest'
import {
  blankAddress,
  blankParent,
  blankPersonal,
  blankSchool,
} from './formMappers'
import { serializeStepPatch } from './formPatchSerializer'

const LIFE_STATUSES = [
  { id: 'ls-alive', name: 'Masih hidup' },
  { id: 'ls-dead', name: 'Meninggal' },
]

const SCHOLARSHIP_CATEGORIES = [{ id: 'cat-kip', name: 'KIP/PIP' }]

function makeState() {
  return {
    personal: {
      ...blankPersonal(),
      fullName: 'Budi Santoso',
      nickname: '',
      gender: 'MALE',
      birthPlace: 'Bandung',
      birthDate: '2014-05-01',
      nik: '3204010101140001',
      nisn: '',
      phone: '',
      hobby: '',
      aspiration: '',
      religionId: 'rel-1',
      financingSourceId: 'fin-1',
      disabilityTypeId: '',
      specialNeedId: '',
      childOrder: '',
      siblingCount: '',
    },
    parents: [
      {
        ...blankParent('FATHER', true),
        name: 'Ahmad',
        nik: '',
        phone: '',
        lifeStatusId: 'ls-alive',
        sameAddressAsStudent: true,
      },
      {
        ...blankParent('MOTHER', false),
        name: 'Siti',
        nik: '3204010101820002',
        phone: '0812-3456-7890',
        lifeStatusId: 'ls-alive',
        sameAddressAsStudent: false,
        street: 'Jl. Melati',
        rt: '01',
        rw: '02',
        postalCode: '40376',
        provinceCode: '32',
        regencyCode: '3204',
        districtCode: '320401',
        villageCode: '3204012001',
      },
    ],
    address: {
      ...blankAddress(),
      street: 'Jl. Pesantren',
      rt: '01',
      rw: '02',
      postalCode: '',
      provinceCode: '32',
      regencyCode: '',
      districtCode: '',
      villageCode: '',
      studentResidenceId: 'res-1',
      travelDistanceId: '',
      travelTimeId: '',
      transportationId: '',
    },
    school: {
      ...blankSchool(),
      previousSchoolName: 'SDN 1 Soreang',
      previousSchoolNpsn: '',
      previousSchoolAddress: '',
      graduationYear: '',
    },
    achievements: [],
    scholarships: [],
  }
}

describe('formPatchSerializer (PatchField explicit null clearing)', () => {
  it('emits explicit null for cleared nullable scalar fields on step 0 and never null for fullName', () => {
    const state = makeState()
    const patch = serializeStepPatch(0, state, {
      lifeStatuses: LIFE_STATUSES,
      scholarshipCategories: SCHOLARSHIP_CATEGORIES,
    })

    expect(patch).not.toBeNull()
    expect(patch?.fullName).toBe('Budi Santoso')
    expect(patch?.nickname).toBeNull()
    expect(patch?.nisn).toBeNull()
    expect(patch?.phone).toBeNull()
    expect(patch?.hobby).toBeNull()
    expect(patch?.aspiration).toBeNull()
    expect(patch?.disabilityTypeId).toBeNull()
    expect(patch?.specialNeedId).toBeNull()
    expect(patch?.childOrder).toBeNull()
    expect(patch?.siblingCount).toBeNull()

    const emptyNameState = {
      ...state,
      personal: { ...state.personal, fullName: '   ' },
    }
    const emptyNamePatch = serializeStepPatch(0, emptyNameState, {
      lifeStatuses: LIFE_STATUSES,
      scholarshipCategories: SCHOLARSHIP_CATEGORIES,
    })
    expect(emptyNamePatch?.fullName).toBeUndefined()
  })

  it('never emits empty strings on optional parent fields and clears address fields to null when sameAddressAsStudent is true', () => {
    const state = makeState()
    const patch = serializeStepPatch(1, state, {
      lifeStatuses: LIFE_STATUSES,
      scholarshipCategories: SCHOLARSHIP_CATEGORIES,
    })

    const father = patch?.parents?.[0]
    expect(father?.nik).toBeNull()
    expect(father?.phone).toBeNull()
    expect(father?.street).toBeNull()
    expect(father?.postalCode).toBeNull()
    expect(father?.provinceCode).toBeNull()

    const mother = patch?.parents?.[1]
    expect(mother?.phone).toBe('0812-3456-7890')
    expect(mother?.postalCode).toBe('40376')
    expect(mother?.villageCode).toBe('3204012001')
  })

  it('emits explicit null for cleared region, postalCode, and school optional fields on steps 2 and 3', () => {
    const state = makeState()
    const step2 = serializeStepPatch(2, state, {
      lifeStatuses: LIFE_STATUSES,
      scholarshipCategories: SCHOLARSHIP_CATEGORIES,
    })
    expect(step2?.postalCode).toBeNull()
    expect(step2?.regencyCode).toBeNull()
    expect(step2?.districtCode).toBeNull()
    expect(step2?.villageCode).toBeNull()
    expect(step2?.travelDistanceId).toBeNull()

    const step3 = serializeStepPatch(3, state, {
      lifeStatuses: LIFE_STATUSES,
      scholarshipCategories: SCHOLARSHIP_CATEGORIES,
    })
    expect(step3?.previousSchoolName).toBe('SDN 1 Soreang')
    expect(step3?.previousSchoolNpsn).toBeNull()
    expect(step3?.previousSchoolAddress).toBeNull()
    expect(step3?.graduationYear).toBeNull()
  })
})
