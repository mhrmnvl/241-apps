import { computed, ref } from 'vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import {
  blankAchievement,
  blankAddress,
  blankParent,
  blankPayment,
  blankPersonal,
  blankScholarship,
  blankSchool,
  hydrateFormFromDetail,
} from '../domain/formMappers'
import { serializeStepPatch } from '../domain/formPatchSerializer'
import type {
  AchievementForm,
  AddressForm,
  FormApplicationRecord,
  ParentForm,
  ParentRelation,
  PaymentForm,
  PersonalForm,
  ScholarshipForm,
  SchoolForm,
  UpdateMyApplicationRequest,
} from '../types'

export function useApplicationFormState() {
  const formOptions = useFormOptions()
  const personal = ref<PersonalForm>(blankPersonal())
  const parents = ref<ParentForm[]>([])
  const address = ref<AddressForm>(blankAddress())
  const school = ref<SchoolForm>(blankSchool())
  const achievements = ref<AchievementForm[]>([])
  const scholarships = ref<ScholarshipForm[]>([])
  const payment = ref<PaymentForm>(blankPayment())

  const guardianRelation = computed<ParentRelation>(
    () => parents.value.find((p) => p.isPrimary)?.relation ?? 'FATHER',
  )

  function hydrate(app: FormApplicationRecord): void {
    const next = hydrateFormFromDetail(app)
    personal.value = next.personal
    parents.value = next.parents
    address.value = next.address
    school.value = next.school
    achievements.value = next.achievements
    scholarships.value = next.scholarships
    payment.value = next.payment
  }

  function setGuardian(relation: ParentRelation): void {
    const kept = parents.value.filter(
      (p) => p.relation !== 'GUARDIAN' || relation === 'GUARDIAN',
    )
    if (
      relation === 'GUARDIAN' &&
      !kept.some((p) => p.relation === 'GUARDIAN')
    ) {
      kept.push(blankParent('GUARDIAN'))
    }
    parents.value = kept.map((p) => ({
      ...p,
      isPrimary: p.relation === relation,
    }))
  }

  function addAchievement(): void {
    achievements.value.push(blankAchievement())
  }

  function removeAchievement(index: number): void {
    achievements.value.splice(index, 1)
  }

  function addScholarship(): void {
    scholarships.value.push(blankScholarship())
  }

  function removeScholarship(index: number): void {
    scholarships.value.splice(index, 1)
  }

  function buildStepPayload(step: number): UpdateMyApplicationRequest | null {
    return serializeStepPatch(
      step,
      {
        personal: personal.value,
        parents: parents.value,
        address: address.value,
        school: school.value,
        achievements: achievements.value,
        scholarships: scholarships.value,
      },
      {
        lifeStatuses: formOptions.data.value?.parentLifeStatuses ?? [],
        scholarshipCategories:
          formOptions.data.value?.scholarshipCategories ?? [],
      },
    )
  }

  return {
    personal,
    parents,
    address,
    school,
    achievements,
    scholarships,
    payment,
    hydrate,
    guardianRelation,
    setGuardian,
    addAchievement,
    removeAchievement,
    addScholarship,
    removeScholarship,
    buildStepPayload,
  }
}
