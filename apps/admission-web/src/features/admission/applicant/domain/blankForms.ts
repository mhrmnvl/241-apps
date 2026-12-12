import type {
  AchievementForm,
  AddressForm,
  ParentForm,
  ParentRelation,
  PaymentForm,
  PersonalForm,
  ScholarshipForm,
  SchoolForm,
} from '../types'

export function blankPersonal(): PersonalForm {
  return {
    fullName: '',
    nickname: '',
    gender: '',
    birthPlace: '',
    birthDate: '',
    nik: '',
    nisn: '',
    phone: '',
    hobby: '',
    aspiration: '',
    financingSourceId: '',
    disabilityTypeId: '',
    specialNeedId: '',
    religionId: '',
    childOrder: '',
    siblingCount: '',
  }
}

export function blankParent(
  relation: ParentRelation,
  isPrimary = false,
): ParentForm {
  return {
    relation,
    name: '',
    nik: '',
    birthPlace: '',
    birthDate: '',
    phone: '',
    occupationId: '',
    educationId: '',
    incomeRangeId: '',
    lifeStatusId: '',
    domicileId: '',
    residenceId: '',
    sameAddressAsStudent: true,
    street: '',
    rt: '',
    rw: '',
    postalCode: '',
    provinceCode: '',
    regencyCode: '',
    districtCode: '',
    villageCode: '',
    isPrimary,
  }
}

export function blankAddress(): AddressForm {
  return {
    street: '',
    rt: '',
    rw: '',
    postalCode: '',
    provinceCode: '',
    regencyCode: '',
    districtCode: '',
    villageCode: '',
    studentResidenceId: '',
    travelDistanceId: '',
    travelTimeId: '',
    transportationId: '',
  }
}

export function blankSchool(): SchoolForm {
  return {
    previousSchoolName: '',
    previousSchoolNpsn: '',
    previousSchoolAddress: '',
    graduationYear: '',
  }
}

export function blankAchievement(): AchievementForm {
  return {
    year: '',
    competitionName: '',
    competitionFieldId: '',
    organizer: '',
    competitionLevelId: '',
    rank: '',
    fileId: '',
    fileName: '',
  }
}

export function blankScholarship(): ScholarshipForm {
  return {
    year: '',
    categoryId: '',
    scholarshipName: '',
    providerName: '',
    providerTypeId: '',
    duration: '',
    kipNumber: '',
    amount: '',
    fileId: '',
    fileName: '',
  }
}

export function blankPayment(): PaymentForm {
  return {
    bankAccountId: '',
    bankName: '',
    senderAccountName: '',
    transferDate: '',
  }
}

export function normalizeParentForm(
  p: Partial<ParentForm> & Pick<ParentForm, 'relation' | 'name' | 'isPrimary'>,
): ParentForm {
  return {
    ...blankParent(p.relation, p.isPrimary),
    ...p,
    nik: p.nik ?? '',
    birthPlace: p.birthPlace ?? '',
    birthDate: p.birthDate ?? '',
    phone: p.phone ?? '',
    occupationId: p.occupationId ?? '',
    educationId: p.educationId ?? '',
    incomeRangeId: p.incomeRangeId ?? '',
    lifeStatusId: p.lifeStatusId ?? '',
    domicileId: p.domicileId ?? '',
    residenceId: p.residenceId ?? '',
    sameAddressAsStudent: p.sameAddressAsStudent ?? true,
    street: p.street ?? '',
    rt: p.rt ?? '',
    rw: p.rw ?? '',
    postalCode: p.postalCode ?? '',
    provinceCode: p.provinceCode ?? '',
    regencyCode: p.regencyCode ?? '',
    districtCode: p.districtCode ?? '',
    villageCode: p.villageCode ?? '',
  }
}
