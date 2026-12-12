import { normalizePhone } from '@/shared/format'
import {
  addressOwnerOf,
  isGone,
  isKipScholarship,
} from '../schemas/commonSchemas'
import type { NamedOption } from '../schemas/commonSchemas'
import type {
  AchievementForm,
  AddressForm,
  ParentForm,
  PersonalForm,
  ScholarshipForm,
  SchoolForm,
  UpdateApplicationParentRequest,
  UpdateMyApplicationRequest,
  UserGender,
} from '../types'

export interface StepPatchState {
  personal: PersonalForm
  parents: ParentForm[]
  address: AddressForm
  school: SchoolForm
  achievements: AchievementForm[]
  scholarships: ScholarshipForm[]
}

export interface StepPatchOptions {
  lifeStatuses: NamedOption[]
  scholarshipCategories: NamedOption[]
}

function nullableStr(value: string): string | null {
  const trimmed = value.trim()
  return trimmed ? trimmed : null
}

function nullableInt(value: string): number | null {
  const trimmed = value.trim()
  return trimmed ? Number(trimmed) : null
}

function parseGender(value: string): UserGender | null {
  if (value === 'MALE' || value === 'FEMALE') return value
  return null
}

export function serializeParents(
  parents: ParentForm[],
  lifeStatuses: NamedOption[],
): UpdateApplicationParentRequest[] {
  const owner = addressOwnerOf(parents, lifeStatuses)
  return parents
    .filter(
      (p) => p.name.trim() || (p.relation !== 'GUARDIAN' && p.lifeStatusId),
    )
    .map((p) => {
      const living = !isGone(lifeStatuses, p.lifeStatusId)
      const sameAddressAsStudent =
        p.relation === owner || p.sameAddressAsStudent
      const phone = living && p.phone.trim() ? normalizePhone(p.phone) : null
      return {
        relation: p.relation,
        name: p.name.trim(),
        nik: nullableStr(p.nik),
        birthPlace: nullableStr(p.birthPlace),
        birthDate: nullableStr(p.birthDate),
        phone,
        occupationId: nullableStr(p.occupationId),
        educationId: nullableStr(p.educationId),
        incomeRangeId: living ? nullableStr(p.incomeRangeId) : null,
        lifeStatusId: nullableStr(p.lifeStatusId),
        domicileId: living ? nullableStr(p.domicileId) : null,
        residenceId: living ? nullableStr(p.residenceId) : null,
        sameAddressAsStudent,
        street: sameAddressAsStudent ? null : nullableStr(p.street),
        rt: sameAddressAsStudent ? null : nullableStr(p.rt),
        rw: sameAddressAsStudent ? null : nullableStr(p.rw),
        postalCode: sameAddressAsStudent ? null : nullableStr(p.postalCode),
        provinceCode: sameAddressAsStudent ? null : nullableStr(p.provinceCode),
        regencyCode: sameAddressAsStudent ? null : nullableStr(p.regencyCode),
        districtCode: sameAddressAsStudent ? null : nullableStr(p.districtCode),
        villageCode: sameAddressAsStudent ? null : nullableStr(p.villageCode),
        isPrimary: p.isPrimary,
      }
    })
}

export function serializeStepPatch(
  step: number,
  state: StepPatchState,
  options: StepPatchOptions,
): UpdateMyApplicationRequest | null {
  if (step === 0) {
    const p = state.personal
    const trimmedName = p.fullName.trim()
    return {
      ...(trimmedName ? { fullName: trimmedName } : {}),
      nickname: nullableStr(p.nickname),
      gender: parseGender(p.gender),
      birthPlace: nullableStr(p.birthPlace),
      birthDate: nullableStr(p.birthDate),
      nik: nullableStr(p.nik),
      nisn: nullableStr(p.nisn),
      phone: p.phone.trim() ? normalizePhone(p.phone) : null,
      hobby: nullableStr(p.hobby),
      aspiration: nullableStr(p.aspiration),
      financingSourceId: nullableStr(p.financingSourceId),
      disabilityTypeId: nullableStr(p.disabilityTypeId),
      specialNeedId: nullableStr(p.specialNeedId),
      religionId: nullableStr(p.religionId),
      childOrder: nullableInt(p.childOrder),
      siblingCount: nullableInt(p.siblingCount),
    }
  }
  if (step === 1) {
    return { parents: serializeParents(state.parents, options.lifeStatuses) }
  }
  if (step === 2) {
    const a = state.address
    const named = serializeParents(state.parents, options.lifeStatuses)
    return {
      ...(named.length > 0 ? { parents: named } : {}),
      street: nullableStr(a.street),
      rt: nullableStr(a.rt),
      rw: nullableStr(a.rw),
      postalCode: nullableStr(a.postalCode),
      provinceCode: nullableStr(a.provinceCode),
      regencyCode: nullableStr(a.regencyCode),
      districtCode: nullableStr(a.districtCode),
      villageCode: nullableStr(a.villageCode),
      studentResidenceId: nullableStr(a.studentResidenceId),
      travelDistanceId: nullableStr(a.travelDistanceId),
      travelTimeId: nullableStr(a.travelTimeId),
      transportationId: nullableStr(a.transportationId),
    }
  }
  if (step === 3) {
    const s = state.school
    return {
      previousSchoolName: nullableStr(s.previousSchoolName),
      previousSchoolNpsn: nullableStr(s.previousSchoolNpsn),
      previousSchoolAddress: nullableStr(s.previousSchoolAddress),
      graduationYear: nullableInt(s.graduationYear),
    }
  }
  if (step === 4) {
    return {
      achievements: state.achievements
        .filter((a) => a.competitionName.trim())
        .map((a) => ({
          year: Number(a.year),
          competitionName: a.competitionName.trim(),
          competitionFieldId: a.competitionFieldId,
          organizer: nullableStr(a.organizer),
          competitionLevelId: a.competitionLevelId,
          rank: a.rank.trim(),
          fileId: nullableStr(a.fileId),
        })),
      scholarships: state.scholarships
        .filter((s) => s.scholarshipName.trim())
        .map((s) => ({
          year: Number(s.year),
          categoryId: s.categoryId,
          scholarshipName: s.scholarshipName.trim(),
          providerName: s.providerName.trim(),
          providerTypeId: s.providerTypeId,
          duration: nullableStr(s.duration),
          kipNumber: isKipScholarship(
            options.scholarshipCategories,
            s.categoryId,
          )
            ? nullableStr(s.kipNumber)
            : null,
          amount: nullableInt(s.amount),
          fileId: nullableStr(s.fileId),
        })),
    }
  }
  return null
}
