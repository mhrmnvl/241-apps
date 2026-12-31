import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { toast } from 'vue-sonner'
import { classroomApi } from '@/features/academic/classroom'
import { gradeApi } from '@/features/academic/grade'
import {
  OCCUPATIONS,
  referenceListApi,
} from '@/features/academic/reference-list'
import {
  useAddressSubform,
  useDynamicEntryList,
  useMultiStepForm,
} from '@mts241alikhlash/platform/multi-step-form'
import { studentApi } from '../api/studentApi'
import { studentCreateSchema } from '../schemas/studentSchemas'
import type { StudentWizardParent } from '../types'
import { resolvePostCreatePath } from './studentRedirect'

import {
  STEPS,
  PROFILE_FIELDS,
  ACADEMIC_FIELDS,
  isValidParent,
  type FieldName,
} from './studentWizardSteps'
import { queryKeys } from '@/shared/queryKeys'

export function useStudentCreateForm() {
  const router = useRouter()
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadClassrooms = computed(() => can('classrooms.read'))
  const canReadOccupations = computed(() => can('occupations.read'))
  const canReadProfiles = computed(() => can('users.read'))

  const { values, meta, validateField, setFieldValue } = useForm({
    validationSchema: toTypedSchema(studentCreateSchema),
    initialValues: {
      name: '',
      nik: '',
      gender: 'MALE' as 'MALE' | 'FEMALE',
      birthPlace: '',
      birthDate: '',
      email: '',
      phone: '',
      nis: '',
      nisn: '',
      gradeId: '',
      classroomId: '',
    },
  })

  const { address, hasAddress, validateAddress } = useAddressSubform()

  const {
    items: parents,
    addItem: addParent,
    removeItem: removeParent,
  } = useDynamicEntryList<StudentWizardParent>((index) => ({
    relation: 'FATHER',
    name: '',
    nik: '',
    birthPlace: '',
    birthDate: '',
    email: '',
    phone: '',
    occupationId: '',
    income: '',
    isPrimary: index === 0,
  }))

  const saved = ref(false)
  const hasChanges = computed(
    () =>
      !saved.value &&
      (meta.value.dirty ||
        hasAddress.value ||
        parents.value.length > 0 ||
        address.value.country !== 'Indonesia'),
  )

  const wizard = useMultiStepForm<FieldName>({
    steps: STEPS,
    validateField: (field) => validateField(field),
    gates: [
      { fields: [...PROFILE_FIELDS], unlocksStep: 2 },
      { fields: [...ACADEMIC_FIELDS], unlocksStep: 3 },
    ],
    onCancel: () => void router.push('/student'),
  })

  const gradesQuery = useQuery({
    queryKey: queryKeys.gradesActive,
    queryFn: async () =>
      (await gradeApi.list()).filter((grade) => grade.isActive),
    enabled: canReadClassrooms,
  })

  const classroomsQuery = useQuery({
    queryKey: queryKeys.classroomsActiveAll,
    queryFn: () => classroomApi.list({ isActive: true }),
    enabled: canReadClassrooms,
  })

  const occupationsQuery = useQuery({
    queryKey: queryKeys.referenceList(OCCUPATIONS.path),
    queryFn: () => referenceListApi.list(OCCUPATIONS),
    enabled: computed(
      () => canReadOccupations.value && wizard.activeStep.value >= 4,
    ),
  })

  const filteredClassrooms = computed(() => {
    const all = classroomsQuery.data.value ?? []
    if (!values.gradeId) return all
    return all.filter((c) => c.gradeId === values.gradeId)
  })

  function updateField(field: FieldName, value: string) {
    setFieldValue(field, value)
  }

  async function submit() {
    if (!(await wizard.validateAllGates())) return
    if (!validateAddress()) {
      wizard.activeStep.value = 3
      toast.error(
        'Lengkapi seluruh kolom alamat wajib (jalan, RT, RW, wilayah, kode pos).',
      )
      return
    }
    if (parents.value.some((p) => !isValidParent(p))) {
      wizard.activeStep.value = 4
      toast.error(
        'Lengkapi data orang tua: nama, NIK 16 digit, TTL, pekerjaan, hubungan.',
      )
      return
    }

    wizard.submitting.value = true
    try {
      const created = await studentApi.createWithRelations({
        name: values.name,
        nik: values.nik,
        gender: values.gender,
        birthPlace: values.birthPlace,
        birthDate: values.birthDate,
        email: values.email || null,
        phone: values.phone || null,
        nis: values.nis || null,
        nisn: values.nisn || null,
        gradeId: values.gradeId || null,
        classroomId: values.classroomId || null,
        username: values.nis || null,
        address: hasAddress.value
          ? {
              street: address.value.street.trim(),
              rt: address.value.rt.trim(),
              rw: address.value.rw.trim(),
              village: address.value.village.trim(),
              district: address.value.district.trim(),
              city: address.value.city.trim(),
              province: address.value.province.trim(),
              postalCode: address.value.postalCode.trim(),
              country: address.value.country.trim() || 'Indonesia',
            }
          : null,
        parents: parents.value.map((parent) => ({
          relation: parent.relation,
          name: parent.name.trim(),
          nik: parent.nik.trim(),
          birthPlace: parent.birthPlace.trim(),
          birthDate: parent.birthDate,
          occupationId: parent.occupationId,
          income: parent.income || null,
          email: parent.email.trim() || null,
          phone: parent.phone.trim() || null,
          isPrimary: parent.isPrimary,
        })),
      })
      saved.value = true
      void queryClient.invalidateQueries({ queryKey: queryKeys.students })
      toast.success('Siswa baru berhasil disimpan.')
      void router.push(
        resolvePostCreatePath(created.userId, canReadProfiles.value),
      )
    } catch (err) {
      toast.error(
        readServiceError(
          err,
          'Gagal menyimpan data siswa. Periksa kembali isian Anda.',
        ),
      )
    } finally {
      wizard.submitting.value = false
    }
  }

  return {
    steps: STEPS,
    ...wizard,
    values,
    hasChanges,
    updateField,
    address,
    hasAddress,
    parents,
    addParent,
    removeParent,
    grades: computed(() => gradesQuery.data.value ?? []),
    filteredClassrooms,
    occupations: computed(() => occupationsQuery.data.value ?? []),
    canReadOccupations,
    submit,
  }
}
