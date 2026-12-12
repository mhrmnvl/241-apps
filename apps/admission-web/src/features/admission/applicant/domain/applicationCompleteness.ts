import type { AdmissionDocumentRequirement } from '../../shared/types'
import { achievementsSchemaFor } from '../schemas/achievementsAndPaymentSchemas'
import { addressSchema, schoolSchema } from '../schemas/addressAndSchoolSchemas'
import type { NamedOption } from '../schemas/commonSchemas'
import { parentsSchemaFor } from '../schemas/parentsSchema'
import { personalSchema } from '../schemas/personalSchema'
import type {
  AchievementForm,
  AddressForm,
  ParentForm,
  PersonalForm,
  ScholarshipForm,
  SchoolForm,
} from '../types'

export interface CompletenessInput {
  personal: PersonalForm
  parents: ParentForm[]
  address: AddressForm
  school: SchoolForm
  achievements: AchievementForm[]
  scholarships: ScholarshipForm[]
  lifeStatuses: NamedOption[]
  scholarshipCategories: NamedOption[]
  documentTypes: (NamedOption & { requirement: AdmissionDocumentRequirement })[]
  documents: { documentTypeId: string; status: string }[]
}

const RELATION_NAMES: Record<string, string> = {
  FATHER: 'ayah',
  MOTHER: 'ibu',
  GUARDIAN: 'wali',
}

export interface CompletenessItem {
  step: number
  label: string
  done: boolean
  detail?: string
}

export function applicationCompleteness(
  input: CompletenessInput,
): CompletenessItem[] {
  const documentGaps = input.documentTypes
    .filter((type) => type.requirement === 'REQUIRED')
    .flatMap((type) => {
      const document = input.documents.find(
        (item) => item.documentTypeId === type.id,
      )
      if (!document) return [type.name]
      if (document.status === 'REJECTED') {
        return [`${type.name} (ditolak, unggah ulang)`]
      }
      return []
    })

  const sharedNik = input.personal.nik
    ? input.parents.find((parent) => parent.nik === input.personal.nik)
    : undefined

  return [
    {
      step: 0,
      label: 'Data Diri',
      done: personalSchema.safeParse(input.personal).success,
    },
    {
      step: 1,
      label: 'Orang Tua/Wali',
      done:
        !sharedNik &&
        parentsSchemaFor(input.lifeStatuses).safeParse({
          parents: input.parents,
        }).success,
      ...(sharedNik
        ? {
            detail: `NIK ${RELATION_NAMES[sharedNik.relation] ?? 'orang tua'} sama dengan NIK santri`,
          }
        : {}),
    },
    {
      step: 2,
      label: 'Alamat',
      done:
        addressSchema.safeParse(input.address).success &&
        parentsSchemaFor(input.lifeStatuses, 'addresses').safeParse({
          parents: input.parents,
        }).success,
    },
    {
      step: 3,
      label: 'Sekolah Asal',
      done: schoolSchema.safeParse(input.school).success,
    },
    {
      step: 4,
      label: 'Prestasi & Beasiswa',
      done: achievementsSchemaFor(input.scholarshipCategories).safeParse({
        achievements: input.achievements,
        scholarships: input.scholarships,
      }).success,
    },
    {
      step: 5,
      label: 'Berkas',
      done: documentGaps.length === 0,
      ...(documentGaps.length > 0 ? { detail: documentGaps.join(', ') } : {}),
    },
  ]
}
