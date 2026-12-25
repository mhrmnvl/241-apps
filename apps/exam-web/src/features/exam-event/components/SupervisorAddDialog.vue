<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { ref, watch } from 'vue'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { toast } from 'vue-sonner'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { examEventService } from '../services/examEventService'
import type { UserOption } from '../types'

const props = defineProps<{
  open: boolean
  rooms: { id: string; name: string }[]
  people: UserOption[]
  startsAt: string
  endsAt: string
  schedule: string
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; saved: [] }>()

const ADD_REASON = 'Penambahan jadwal pengawas'

const formSchema = toTypedSchema(
  z.object({
    roomId: z.string().min(1, 'Pilih ruangan'),
    userId: z.string().min(1, 'Pilih pengawas'),
  }),
)

const initial = () => ({
  roomId: props.rooms[0]?.id ?? '',
  userId: '',
})

const { handleSubmit, isSubmitting, resetForm } = useForm({
  validationSchema: formSchema,
  initialValues: initial(),
})

const saveError = ref<string | null>(null)

const onSubmit = handleSubmit(async (values) => {
  saveError.value = null
  const result = await examEventService.assignSupervisor(values.roomId, {
    scheduledUserId: values.userId,
    startsAt: new Date(props.startsAt).toISOString(),
    endsAt: new Date(props.endsAt).toISOString(),
    reason: ADD_REASON,
  })
  if (!result.success) {
    saveError.value = result.error
    return
  }
  toast.success('Jadwal pengawas ditambahkan.')
  emit('saved')
  emit('update:open', false)
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: initial() })
    saveError.value = null
  },
)
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Jadwal Pengawas"
    description="Slot pengawas menentukan siapa yang boleh membuka ruangan."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSubmitting"
    :error-message="saveError"
    @update:open="emit('update:open', $event)"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <dl class="rounded-md border bg-muted/30 px-4 py-2">
      <div class="flex flex-col gap-0.5">
        <dt class="text-control text-muted-foreground">Jadwal</dt>
        <dd class="font-medium">{{ schedule }}</dd>
      </div>
    </dl>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="roomId"
      label="Ruangan"
      required
    >
      <div class="content-start">
        <Select
          :model-value="value || undefined"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="room in rooms"
              :key="room.id"
              :value="room.id"
            >
              {{ room.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="userId"
      label="Pengawas"
      required
    >
      <div class="content-start">
        <Select
          :model-value="value || undefined"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="person in people"
              :key="person.id"
              :value="person.id"
            >
              {{ person.username }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>
  </FormDialog>
</template>
