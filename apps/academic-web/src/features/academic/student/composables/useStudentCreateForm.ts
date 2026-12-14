import { computed } from 'vue'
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
} from '@/features/academic/shared/multi-step-form'
import { extractAcademicError } from '@/shared/api/errorMessage'
import { studentApi } from '../api/studentApi'
import { studentCreateSchema } from '../schemas/studentSchemas'
import type { StudentWizardParent } from '../types'
import { resolvePostCreatePath } from './studentRedirect'

const STEPS = [
  { value: 1, title: 'Profil' },
  { value: 2, title: 'Akademik' },
  { value: 3, title: 'Alamat' },
  { value: 4, title: 'Orang Tua' },
  { value: 5, title: 'Ringkasan' },
]

const PROFIL_FIELDS = [
  'name',
  'nik',
  'gender',
  'birthPlace',
  'birthDate',
  'email',
  'phone',
] as const

const AKADEMIK_FIELDS = ['nis', 'nisn', 'gradeId', 'classroomId'] as const

type FieldName =
  (typeof PROFIL_FIELDS)[number] | (typeof AKADEMIK_FIELDS)[number]

function isValidParent(p: StudentWizardParent): boolean {
  return (
    p.name.trim() !== '' &&
    /^\d{16}$/.test(p.nik.trim()) &&
    p.birthPlace.trim() !== '' &&
    p.birthDate !== '' &&
    p.occupationId !== ''
  )
}

export function useStudentCreateForm() {
  const router = useRouter()
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadClassrooms = computed(() => can('classrooms.read'))
  const canReadOccupations = computed(() => can('occupations.read'))
  const canReadProfiles = computed(() => can('profiles.read'))

  const { values, validateField, setFieldValue } = useForm({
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

  const wizard = useMultiStepForm<FieldName>({
    steps: STEPS,
    validateField: (field) => validateField(field),
    gates: [
      { fields: [...PROFIL_FIELDS], unlocksStep: 2 },
      { fields: [...AKADEMIK_FIELDS], unlocksStep: 3 },
    ],
    onCancel: () => void router.push('/student'),
  })

  const gradesQuery = useQuery({
    queryKey: ['academic', 'grades', 'active'],
    queryFn: async () =>
      (await gradeApi.list()).filter((grade) => grade.isActive),
    enabled: canReadClassrooms,
  })

  const classroomsQuery = useQuery({
    queryKey: ['academic', 'classrooms', 'active', 'all'],
    queryFn: () => classroomApi.list({ isActive: true }),
    enabled: canReadClassrooms,
  })

  const occupationsQuery = useQuery({
    queryKey: ['academic', 'reference-list', OCCUPATIONS.path],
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
        identifier: values.nis || null,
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
      void queryClient.invalidateQueries({ queryKey: ['academic', 'students'] })
      toast.success('Siswa baru berhasil disimpan.')
      void router.push(
        resolvePostCreatePath(created.userId, canReadProfiles.value),
      )
    } catch (err) {
      toast.error(
        extractAcademicError(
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
