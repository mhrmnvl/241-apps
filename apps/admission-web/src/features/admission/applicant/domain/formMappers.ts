import type {
  AchievementForm,
  AddressForm,
  ApplicationParentDto,
  FormApplicationRecord,
  ParentForm,
  ParentRelation,
  PaymentForm,
  PersonalForm,
  ScholarshipForm,
  SchoolForm,
} from '../types'
import {
  blankAchievement,
  blankAddress,
  blankParent,
  blankPayment,
  blankPersonal,
  blankScholarship,
  blankSchool,
} from './blankForms'

export {
  blankAchievement,
  blankAddress,
  blankParent,
  blankPayment,
  blankPersonal,
  blankScholarship,
  blankSchool,
}

const RELATION_ORDER: ParentRelation[] = ['FATHER', 'MOTHER', 'GUARDIAN']

function parentFromSaved(p: ApplicationParentDto): ParentForm {
  return {
    relation: p.relation,
    name: p.name,
    nik: p.nik ?? '',
    birthPlace: p.birthPlace ?? '',
    birthDate: p.birthDate ? p.birthDate.slice(0, 10) : '',
    phone: p.phone ?? '',
    occupationId: p.occupationId ?? '',
    educationId: p.educationId ?? '',
    incomeRangeId: p.incomeRangeId ?? '',
    lifeStatusId: p.lifeStatusId ?? '',
    domicileId: p.domicileId ?? '',
    residenceId: p.residenceId ?? '',
    sameAddressAsStudent: p.sameAddressAsStudent,
    street: p.street ?? '',
    rt: p.rt ?? '',
    rw: p.rw ?? '',
    postalCode: p.postalCode ?? '',
    provinceCode: p.provinceCode ?? '',
    regencyCode: p.regencyCode ?? '',
    districtCode: p.districtCode ?? '',
    villageCode: p.villageCode ?? '',
    isPrimary: p.isPrimary,
  }
}

export interface HydratedFormState {
  personal: PersonalForm
  parents: ParentForm[]
  address: AddressForm
  school: SchoolForm
  achievements: AchievementForm[]
  scholarships: ScholarshipForm[]
  payment: PaymentForm
}

export function hydrateFormFromDetail(
  app: FormApplicationRecord,
): HydratedFormState {
  const savedParents = app.parents.map(parentFromSaved)
  const fresh = savedParents.length === 0
  const parents = [
    savedParents.find((p) => p.relation === 'FATHER') ??
      blankParent('FATHER', fresh),
    savedParents.find((p) => p.relation === 'MOTHER') ?? blankParent('MOTHER'),
    ...savedParents.filter((p) => p.relation === 'GUARDIAN'),
  ].sort(
    (a, b) =>
      RELATION_ORDER.indexOf(a.relation) - RELATION_ORDER.indexOf(b.relation),
  )

  if (!parents.some((p) => p.isPrimary)) {
    const primaryRelation: ParentRelation = parents.some(
      (p) => p.relation === 'GUARDIAN',
    )
      ? 'GUARDIAN'
      : 'FATHER'
    for (const parent of parents) {
      parent.isPrimary = parent.relation === primaryRelation
    }
  }

  return {
    personal: {
      fullName: app.fullName,
      nickname: app.nickname ?? '',
      gender: app.gender ?? '',
      birthPlace: app.birthPlace ?? '',
      birthDate: app.birthDate ? app.birthDate.slice(0, 10) : '',
      nik: app.nik ?? '',
      nisn: app.nisn ?? '',
      phone: app.phone ?? '',
      hobby: app.hobby ?? '',
      aspiration: app.aspiration ?? '',
      financingSourceId: app.financingSourceId ?? '',
      disabilityTypeId: app.disabilityTypeId ?? '',
      specialNeedId: app.specialNeedId ?? '',
      religionId: app.religionId ?? '',
      childOrder: app.childOrder == null ? '' : String(app.childOrder),
      siblingCount: app.siblingCount == null ? '' : String(app.siblingCount),
    },
    parents,
    address: {
      street: app.street ?? '',
      rt: app.rt ?? '',
      rw: app.rw ?? '',
      postalCode: app.postalCode ?? '',
      provinceCode: app.provinceCode ?? '',
      regencyCode: app.regencyCode ?? '',
      districtCode: app.districtCode ?? '',
      villageCode: app.villageCode ?? '',
      studentResidenceId: app.studentResidenceId ?? '',
      travelDistanceId: app.travelDistanceId ?? '',
      travelTimeId: app.travelTimeId ?? '',
      transportationId: app.transportationId ?? '',
    },
    school: {
      previousSchoolName: app.previousSchoolName ?? '',
      previousSchoolNpsn: app.previousSchoolNpsn ?? '',
      previousSchoolAddress: app.previousSchoolAddress ?? '',
      graduationYear: app.graduationYear ? String(app.graduationYear) : '',
    },
    achievements: app.achievements.map((a) => ({
      year: String(a.year),
      competitionName: a.competitionName,
      competitionFieldId: a.competitionFieldId ?? '',
      organizer: a.organizer ?? '',
      competitionLevelId: a.competitionLevelId ?? '',
      rank: a.rank ?? '',
      fileId: a.fileId ?? '',
      fileName: a.file?.originalName ?? '',
    })),
    scholarships: app.scholarships.map((s) => ({
      year: String(s.year),
      categoryId: s.categoryId ?? '',
      scholarshipName: s.scholarshipName,
      providerName: s.providerName ?? '',
      providerTypeId: s.providerTypeId ?? '',
      duration: s.duration ?? '',
      kipNumber: s.kipNumber ?? '',
      amount: s.amount == null ? '' : String(s.amount),
      fileId: s.fileId ?? '',
      fileName: s.file?.originalName ?? '',
    })),
    payment: app.payment
      ? {
          bankAccountId: app.payment.bankAccountId ?? '',
          bankName: app.payment.bankName ?? '',
          senderAccountName: app.payment.senderAccountName ?? '',
          transferDate: app.payment.transferDate
            ? app.payment.transferDate.slice(0, 10)
            : '',
        }
      : blankPayment(),
  }
}
