import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { useRoute, useRouter } from 'vue-router'
import { useForm } from '@mts241alikhlash/ui/form'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { isConflictError } from '@/shared/api/errorParser'
import { toIsoFromLocalInput, toLocalDateTimeInput } from '@/shared/format'
import { agendaFormSchema } from '../schemas/agendaSchema'
import type { AgendaStatus } from '../types'
import { useAgendaDetailQuery, useAgendaMutations } from './useAgenda'

export function useAgendaForm() {
  const route = useRoute()
  const router = useRouter()

  const editId = computed(() =>
    typeof route.params.id === 'string' && route.params.id.length > 0
      ? route.params.id
      : null,
  )
  const isEdit = computed(() => Boolean(editId.value))
  const detailQuery = useAgendaDetailQuery(editId)
  const { createMutation, updateMutation, publishMutation, unpublishMutation } =
    useAgendaMutations()

  const version = ref(1)
  const status = ref<AgendaStatus>('DRAFT')
  const conflictDetected = ref(false)

  const form = useForm({
    validationSchema: agendaFormSchema,
    initialValues: {
      title: '',
      startTime: '',
      endTime: '',
      location: '',
      description: '',
    },
  })

  watch(
    () => detailQuery.data.value,
    (agenda) => {
      if (!agenda) return
      version.value = agenda.version
      status.value = agenda.status
      conflictDetected.value = false
      form.resetForm({
        values: {
          title: agenda.title,
          startTime: toLocalDateTimeInput(agenda.startTime),
          endTime: toLocalDateTimeInput(agenda.endTime),
          location: agenda.location,
          description: agenda.description,
        },
      })
    },
    { immediate: true },
  )

  const busy = computed(
    () =>
      createMutation.isPending.value ||
      updateMutation.isPending.value ||
      publishMutation.isPending.value ||
      unpublishMutation.isPending.value,
  )

  async function persist(): Promise<string | null> {
    let savedId: string | null = null
    const submit = form.handleSubmit(async (values) => {
      conflictDetected.value = false
      const startIso = toIsoFromLocalInput(values.startTime)
      const endIso = toIsoFromLocalInput(values.endTime)
      try {
        if (editId.value) {
          const updated = await updateMutation.mutateAsync({
            id: editId.value,
            body: {
              version: version.value,
              title: values.title.trim(),
              startTime: startIso,
              endTime: endIso,
              location: values.location.trim(),
              description: values.description,
            },
          })
          version.value = updated.version
          status.value = updated.status
          savedId = updated.id
        } else {
          const created = await createMutation.mutateAsync({
            title: values.title.trim(),
            startTime: startIso,
            endTime: endIso,
            location: values.location.trim(),
            description: values.description,
          })
          version.value = created.version
          status.value = created.status
          savedId = created.id
          await router.replace({
            name: 'admin-agenda-edit',
            params: { id: created.id },
          })
        }
      } catch (error: unknown) {
        if (isConflictError(error)) conflictDetected.value = true
        toast.error(readServiceError(error, 'Gagal menyimpan agenda.'))
      }
    })
    await submit()
    return savedId
  }

  async function handlePublish() {
    const id = await persist()
    if (!id) return
    try {
      const published = await publishMutation.mutateAsync({
        id,
        body: { version: version.value },
      })
      version.value = published.version
      status.value = published.status
    } catch (error: unknown) {
      if (isConflictError(error)) conflictDetected.value = true
      toast.error(readServiceError(error, 'Gagal menerbitkan agenda.'))
    }
  }

  async function handleUnpublish() {
    if (!editId.value) return
    try {
      const updated = await unpublishMutation.mutateAsync({
        id: editId.value,
        body: { version: version.value },
      })
      version.value = updated.version
      status.value = updated.status
    } catch (error: unknown) {
      if (isConflictError(error)) conflictDetected.value = true
    }
  }

  return {
    isEdit,
    status,
    conflictDetected,
    detailQuery,
    values: form.values,
    errors: form.errors,
    setFieldValue: form.setFieldValue,
    busy,
    persist,
    handlePublish,
    handleUnpublish,
  }
}
