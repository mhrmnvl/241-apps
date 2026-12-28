import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { describe, expect, it } from 'vitest'
import {
  achievementsSchemaFor,
  paymentSchema,
} from './achievementsAndPaymentSchemas'
import { addressSchema, schoolSchema } from './addressAndSchoolSchemas'
import { parentsSchemaFor } from './parentsSchema'
import { personalSchema } from './personalSchema'

const LIFE_STATUSES = [
  { id: 'ls-alive', name: 'Masih hidup' },
  { id: 'ls-dead', name: 'Meninggal' },
  { id: 'ls-unknown', name: 'Tidak diketahui' },
]

const SCHOLARSHIP_CATEGORIES = [
  { id: 'cat-kip', name: 'KIP/PIP' },
  { id: 'cat-other', name: 'Lainnya' },
]

function validAddress() {
  return {
    street: 'Jl. Pesantren No. 1',
    rt: '01',
    rw: '02',
    postalCode: '40376',
    provinceCode: '32',
    regencyCode: '3204',
    districtCode: '320401',
    villageCode: '3204012001',
    studentResidenceId: 'res-1',
    travelDistanceId: 'dist-1',
    travelTimeId: 'time-1',
    transportationId: 'trans-1',
  }
}

function validParent(overrides: Record<string, string | boolean> = {}) {
  return {
    relation: 'FATHER',
    name: 'Ahmad',
    nik: '3204010101800001',
    birthPlace: 'Bandung',
    birthDate: '1980-01-01',
    phone: '081234567890',
    occupationId: 'occ-1',
    educationId: 'edu-1',
    incomeRangeId: 'inc-1',
    lifeStatusId: 'ls-alive',
    domicileId: 'dom-1',
    residenceId: 'pres-1',
    sameAddressAsStudent: true,
    street: '',
    rt: '',
    rw: '',
    postalCode: '',
    provinceCode: '',
    regencyCode: '',
    districtCode: '',
    villageCode: '',
    isPrimary: true,
    ...overrides,
  }
}

describe('applicationFormSchemas (Option 1A 8-field address & business rules)', () => {
  it('enforces all 8 address fields including required 5-digit postalCode on student addressSchema', () => {
    expect(addressSchema.safeParse(validAddress()).success).toBe(true)

    const missingPostal = addressSchema.safeParse({
      ...validAddress(),
      postalCode: '',
    })
    expect(missingPostal.success).toBe(false)

    const shortPostal = addressSchema.safeParse({
      ...validAddress(),
      postalCode: '4037',
    })
    expect(shortPostal.success).toBe(false)

    const missingProvince = addressSchema.safeParse({
      ...validAddress(),
      provinceCode: '',
    })
    expect(missingProvince.success).toBe(false)
  })

  it('enforces all 8 address fields including 5-digit postalCode on living non-owner parent with sameAddressAsStudent=false', () => {
    const schema = parentsSchemaFor(LIFE_STATUSES, 'addresses')
    const father = validParent({ relation: 'FATHER', isPrimary: true })
    const motherDifferentIncomplete = validParent({
      relation: 'MOTHER',
      name: 'Siti',
      nik: '3204010101820002',
      isPrimary: false,
      sameAddressAsStudent: false,
      street: 'Jl. Melati No. 5',
      rt: '03',
      rw: '04',
      postalCode: '',
      provinceCode: '32',
      regencyCode: '3204',
      districtCode: '320401',
      villageCode: '3204012001',
    })

    const missingPostal = schema.safeParse({
      parents: [father, motherDifferentIncomplete],
    })
    expect(missingPostal.success).toBe(false)

    const complete = schema.safeParse({
      parents: [father, { ...motherDifferentIncomplete, postalCode: '40376' }],
    })
    expect(complete.success).toBe(true)

    const sameAddress = schema.safeParse({
      parents: [
        father,
        { ...motherDifferentIncomplete, sameAddressAsStudent: true },
      ],
    })
    expect(sameAddress.success).toBe(true)

    const deceasedMother = schema.safeParse({
      parents: [
        father,
        { ...motherDifferentIncomplete, lifeStatusId: 'ls-dead' },
      ],
    })
    expect(deceasedMother.success).toBe(true)
  })

  it('rejects duplicate parent NIK and deceased primary guardian', () => {
    const schema = parentsSchemaFor(LIFE_STATUSES, 'people')
    const dup = schema.safeParse({
      parents: [
        validParent({ relation: 'FATHER', nik: '3204010101800001' }),
        validParent({
          relation: 'MOTHER',
          name: 'Siti',
          nik: '3204010101800001',
          isPrimary: false,
        }),
      ],
    })
    expect(dup.success).toBe(false)

    const deadPrimary = schema.safeParse({
      parents: [
        validParent({
          relation: 'FATHER',
          lifeStatusId: 'ls-dead',
          isPrimary: true,
        }),
      ],
    })
    expect(deadPrimary.success).toBe(false)
  })

  it('validates personalSchema, schoolSchema, KIP/PIP kipNumber, and paymentSchema WIB transferDate', () => {
    expect(
      personalSchema.safeParse({
        fullName: 'Budi Santoso',
        nickname: '',
        gender: 'MALE',
        birthPlace: 'Bandung',
        birthDate: '2014-05-01',
        nik: '3204010101140001',
        nisn: '0141234567',
        religionId: 'rel-1',
        childOrder: '1',
        siblingCount: '2',
        phone: '081234567890',
        hobby: '',
        aspiration: '',
        financingSourceId: 'fin-1',
        disabilityTypeId: '',
        specialNeedId: '',
      }).success,
    ).toBe(true)

    const year = String(new Date().getFullYear())
    expect(
      schoolSchema.safeParse({
        previousSchoolName: 'SDN 1 Soreang',
        previousSchoolNpsn: '20201234',
        previousSchoolAddress: '',
        graduationYear: year,
      }).success,
    ).toBe(true)

    const achSchema = achievementsSchemaFor(SCHOLARSHIP_CATEGORIES)
    const missingKip = achSchema.safeParse({
      achievements: [],
      scholarships: [
        {
          year,
          categoryId: 'cat-kip',
          scholarshipName: 'PIP',
          providerName: 'Kemendikbud',
          providerTypeId: 'pt-1',
          duration: '',
          kipNumber: '',
          amount: '',
          fileId: '',
          fileName: '',
        },
      ],
    })
    expect(missingKip.success).toBe(false)

    const validPayment = paymentSchema.safeParse({
      bankAccountId: 'ba-1',
      bankName: 'BSI',
      senderAccountName: 'Ahmad',
      transferDate: todayWib(),
    })
    expect(validPayment.success).toBe(true)

    const futurePayment = paymentSchema.safeParse({
      bankAccountId: 'ba-1',
      bankName: 'BSI',
      senderAccountName: 'Ahmad',
      transferDate: '2099-12-31',
    })
    expect(futurePayment.success).toBe(false)
  })

  it('takes a pupil who graduates next year', () => {
    const inYear = (year: number) =>
      schoolSchema.shape.graduationYear.safeParse(String(year)).success
    const year = Number(todayWib().slice(0, 4))
    expect(inYear(year + 1)).toBe(true)
    expect(inYear(year + 2)).toBe(false)
    expect(inYear(year - 6)).toBe(false)
  })
})
