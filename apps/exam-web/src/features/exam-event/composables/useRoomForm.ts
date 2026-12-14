import { onMounted, ref } from 'vue'
import { toast } from 'vue-sonner'
import { useForm } from '@mts241alikhlash/ui/form'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { roomFormSchema } from '../schemas/roomFormSchema'
import { examEventService } from '../services/examEventService'
import type { ExamRoom, UserOption } from '../types'

export function useRoomForm(
  eventId: () => string,
  room: () => ExamRoom | null | undefined,
  onDone: () => void,
) {
  const { hasPermission } = useAuthSession()
  const initialRoom = room()
  const saveError = ref<string | null>(null)
  const technicians = ref<UserOption[]>([])

  const { handleSubmit, isSubmitting, resetForm } = useForm({
    validationSchema: roomFormSchema,
    initialValues: {
      name: initialRoom?.name ?? '',
      code: initialRoom?.code ?? '',
      building: initialRoom?.building ?? '',
      capacity: initialRoom?.capacity ?? 30,
      technicianUserId: initialRoom?.technicianUserId ?? '',
    },
  })

  const onSubmit = handleSubmit(async (values) => {
    saveError.value = null
    const existing = room() ?? null
    const result = await examEventService.saveRoom(
      existing
        ? { mode: 'edit', roomId: existing.id }
        : { mode: 'create', eventId: eventId() },
      {
        code: values.code.trim(),
        name: values.name.trim(),
        building: values.building.trim() || null,
        capacity: values.capacity,
        technicianUserId:
          values.technicianUserId || (existing === null ? undefined : null),
      },
    )
    if (!result.success) {
      saveError.value = result.error
      return
    }
    toast.success(
      existing === null
        ? 'Ruangan ditambahkan.'
        : 'Perubahan ruangan disimpan.',
    )
    onDone()
  })

  onMounted(async () => {
    technicians.value = hasPermission('users.read')
      ? await examEventService.loadStaff('EXAM_TECHNICIAN', true)
      : []
  })

  return { onSubmit, isSubmitting, resetForm, saveError, technicians }
}
