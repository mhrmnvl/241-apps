import { computed, ref, watch, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  useEmployeeLookup,
  useStudentLookup,
} from '@/features/lookup/composables/useLookups'
import { issueCredentialTypedSchema } from '../schemas/credentialSchema'
import type {
  CredentialWithCode,
  IssueCredentialInput,
  PresenceSubjectType,
} from '../types'

export function useIssueCredentialForm(options: {
  open: Ref<boolean>
  lastIssued: Ref<CredentialWithCode | null>
  onSubmit: (payload: IssueCredentialInput) => void
  onClearIssued: () => void
}) {
  const copied = ref(false)
  const { handleSubmit, resetForm, setFieldValue, values } = useForm({
    validationSchema: issueCredentialTypedSchema,
    initialValues: {
      subjectType: 'STUDENT' as PresenceSubjectType,
      userId: '',
    },
  })

  const subjectType = computed(() => values.subjectType ?? 'STUDENT')
  const studentsQuery = useStudentLookup(
    () => options.open.value && subjectType.value === 'STUDENT',
  )
  const employeesQuery = useEmployeeLookup(
    () => options.open.value && subjectType.value === 'EMPLOYEE',
  )

  const loadingPersons = computed(() =>
    subjectType.value === 'STUDENT'
      ? studentsQuery.isPending.value
      : employeesQuery.isPending.value,
  )

  const comboboxPlaceholder = computed(() => {
    if (loadingPersons.value) return 'Memuat data...'
    return subjectType.value === 'STUDENT' ? 'Pilih siswa' : 'Pilih pegawai'
  })

  const comboboxSearchPlaceholder = computed(() =>
    subjectType.value === 'STUDENT'
      ? 'Cari nama siswa...'
      : 'Cari nama pegawai...',
  )

  const comboboxOptions = computed<ComboboxOption[]>(() => {
    const list =
      subjectType.value === 'STUDENT'
        ? (studentsQuery.data.value ?? [])
        : (employeesQuery.data.value ?? [])
    return list.map((person) => ({ value: person.userId, label: person.name }))
  })

  watch(subjectType, () => {
    setFieldValue('userId', '')
  })

  watch(options.open, (isOpen) => {
    if (!isOpen) {
      resetForm()
      copied.value = false
      options.onClearIssued()
    }
  })

  const submit = handleSubmit((form) => {
    options.onSubmit({ userId: form.userId, subjectType: form.subjectType })
  })

  async function copyCode() {
    if (!options.lastIssued.value) return
    await navigator.clipboard.writeText(options.lastIssued.value.code)
    copied.value = true
    toast.success('Kode disalin.')
  }

  return {
    copied,
    loadingPersons,
    comboboxPlaceholder,
    comboboxSearchPlaceholder,
    comboboxOptions,
    submit,
    copyCode,
  }
}
