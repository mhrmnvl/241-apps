import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  useAddressSubform,
  useDynamicEntryList,
  useMultiStepForm,
} from '@mts241alikhlash/platform/multi-step-form'
import { useAllEmploymentTypes } from '../../employment-type/composables/useEmploymentTypes'
import { useActivePositions } from '../../position/composables/usePositions'
import { employeeCreateTypedSchema } from '../schemas/employeeSchemas'
import type { EmployeePositionInput } from '../types'
import {
  buildEmployeeCreatePayload,
  type EmployeeCreateFormValues,
} from '../utils'
import { useEmployeeMutations } from './useEmployeeMutations'
import { usePositionCategoryFilter } from './usePositionCategoryFilter'

type CreateFieldName = keyof EmployeeCreateFormValues

const STEPS = [
  { value: 1, title: 'Profil' },
  { value: 2, title: 'Kepegawaian' },
  { value: 3, title: 'Alamat' },
  { value: 4, title: 'Jabatan' },
  { value: 5, title: 'Ringkasan' },
]

const PROFILE_FIELDS: CreateFieldName[] = [
  'name',
  'nik',
  'gender',
  'birthPlace',
  'birthDate',
  'email',
  'phone',
]
const EMPLOYMENT_FIELDS: CreateFieldName[] = [
  'nip',
  'nuptk',
  'employmentTypeId',
]

export function useEmployeeCreateForm() {
  const router = useRouter()
  const employmentTypesQuery = useAllEmploymentTypes()
  const positionsQuery = useActivePositions()
  const { createWithRelationsMutation } = useEmployeeMutations()

  const employmentTypes = computed(() => employmentTypesQuery.data.value ?? [])
  const positions = computed(() => positionsQuery.data.value ?? [])
  const { categoryId, categoryOptions, filteredPositions } =
    usePositionCategoryFilter(positions)

  const { values, validateField, setFieldValue } = useForm({
    validationSchema: employeeCreateTypedSchema,
    keepValuesOnUnmount: true,
    initialValues: {
      name: '',
      nik: '',
      gender: 'MALE' as const,
      birthPlace: '',
      birthDate: '',
      email: '',
      phone: '',
      nip: '',
      nuptk: '',
      employmentTypeId: '',
      positionId: '',
    },
  })

  const { address, hasAddress, validateAddress } = useAddressSubform()
  const {
    items: extraPositions,
    addItem: addPosition,
    removeItem: removePosition,
  } = useDynamicEntryList<EmployeePositionInput>(() => ({
    positionId: '',
    hireDate: todayWib(),
    isPrimary: false,
  }))

  const wizard = useMultiStepForm<CreateFieldName>({
    steps: STEPS,
    validateField: (field) => validateField(field),
    gates: [
      { fields: PROFILE_FIELDS, unlocksStep: 2 },
      { fields: EMPLOYMENT_FIELDS, unlocksStep: 3 },
    ],
    onCancel: () => void router.push('/staff'),
  })

  async function submit() {
    if (!(await wizard.validateAllGates())) return
    if (!validateAddress()) {
      wizard.activeStep.value = 3
      toast.error(
        'Lengkapi seluruh kolom alamat wajib (jalan, RT, RW, wilayah, kode pos).',
      )
      return
    }
    const invalidPosition = extraPositions.value.find(
      (p) => !p.positionId || !p.hireDate,
    )
    if (invalidPosition) {
      wizard.activeStep.value = 4
      toast.error('Lengkapi jabatan: pilih jabatan dan tanggal mulai.')
      return
    }
    wizard.submitting.value = true
    try {
      const result = await createWithRelationsMutation.mutateAsync({
        core: buildEmployeeCreatePayload(values),
        address: hasAddress.value ? { ...address.value } : null,
        positions: extraPositions.value,
      })
      toast.success('Pegawai baru berhasil disimpan.')
      result.warnings.forEach((w) => toast.warning(w))
      if (result.userId) {
        void router.push(`/profile/EMPLOYEE/${result.userId}`)
      } else {
        void router.push('/staff')
      }
    } catch (error: unknown) {
      toast.error(
        readServiceError(
          error,
          'Gagal menyimpan data pegawai. Periksa kembali isian Anda.',
        ),
      )
    } finally {
      wizard.submitting.value = false
    }
  }

  return {
    steps: STEPS,
    activeStep: wizard.activeStep,
    submitting: wizard.submitting,
    mobileVisibleStepValues: wizard.mobileVisibleStepValues,
    goToStep: wizard.goToStep,
    next: wizard.next,
    back: wizard.back,
    values,
    clearPrimaryPosition: () => setFieldValue('positionId', ''),
    categoryId,
    categoryOptions,
    filteredPositions,
    address,
    hasAddress,
    extraPositions,
    addPosition,
    removePosition,
    employmentTypes,
    positions,
    submit,
  }
}
