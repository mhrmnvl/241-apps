<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  RECOVERY_DESCRIPTIONS,
  RECOVERY_TITLES,
  buildRecoverySchema,
  dispatchRecoveryAction,
} from '../schemas/sessionRecoverySchema'
import type { RecoveryAction } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    roomId: string
    studentId: string | null
    studentName: string | null
    sessionId: string | null
    action: RecoveryAction
    maxExtendMinutes?: number | null
    windowOpen?: boolean
  }>(),
  { maxExtendMinutes: null, windowOpen: true },
)

const emit = defineEmits<{ 'update:open': [value: boolean]; done: [] }>()

const busy = ref(false)
const error = ref<string | null>(null)

const title = computed(() => RECOVERY_TITLES[props.action])
const description = computed(() => RECOVERY_DESCRIPTIONS[props.action])
const destructive = computed(() => props.action === 'reset')
const extendLimit = computed(() => Math.min(props.maxExtendMinutes ?? 120, 120))
const windowClosed = computed(
  () =>
    (props.action === 'extend-time' && extendLimit.value === 0) ||
    (props.action === 'reopen' && !props.windowOpen),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: buildRecoverySchema(() => ({
    action: props.action,
    extendLimit: extendLimit.value,
  })),
  initialValues: { reason: '', minutes: 10 },
})

const subject = computed(() => props.studentName ?? 'Siswa')
const needsSession = computed(() => props.action !== 'allow-late')
const canAct = computed(
  () =>
    (!needsSession.value ||
      (props.sessionId !== null && props.sessionId !== '')) &&
    (!props.action.startsWith('allow-') || props.studentId !== null) &&
    !windowClosed.value,
)

const submit = handleSubmit(async (values) => {
  if (!canAct.value || busy.value) return
  busy.value = true
  error.value = null
  const done = await dispatchRecoveryAction({
    action: props.action,
    roomId: props.roomId,
    sessionId: props.sessionId ?? '',
    studentId: props.studentId ?? '',
    reason: values.reason.trim(),
    minutes: values.minutes ?? 0,
  })
  busy.value = false
  if (done) {
    emit('done')
    emit('update:open', false)
  } else {
    error.value = 'Tindakan ditolak server.'
  }
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: { reason: '', minutes: 10 } })
    error.value = null
  },
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>{{ title }}</DialogTitle>
        <DialogDescription>{{ subject }} · {{ description }}</DialogDescription>
      </DialogHeader>
      <DialogBody>
        <form
          id="recovery-form"
          class="space-y-4"
          @submit.prevent="submit"
        >
          <div
            v-if="error"
            class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control text-destructive"
            role="alert"
          >
            {{ error }}
          </div>
          <p
            v-if="windowClosed"
            class="text-control text-destructive"
          >
            Jendela ujian sudah habis. Ubah jam selesai Kegiatan terlebih dahulu
            agar waktu bisa ditambah.
          </p>
          <FloatingField
            v-if="action === 'extend-time'"
            v-slot="{ componentField }"
            name="minutes"
            label="Tambahan menit"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                type="number"
                min="1"
                :max="extendLimit"
                :disabled="extendLimit === 0"
              />
            </FormControl>
          </FloatingField>
          <FloatingField
            v-slot="{ componentField }"
            name="reason"
            label="Alasan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                maxlength="300"
                rows="3"
              />
            </FormControl>
          </FloatingField>
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="busy"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="recovery-form"
          :variant="destructive ? 'destructive' : 'default'"
          :disabled="busy || !canAct"
        >
          {{ busy ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
