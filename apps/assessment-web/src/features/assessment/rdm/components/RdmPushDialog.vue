<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { AlertTriangle, KeyRound, Loader2, Send } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { useRdmPush } from '../composables/useRdmPush'
import type { RdmAccountFormValues } from '../schemas/rdmAccountSchema'
import RdmAccountForm from './RdmAccountForm.vue'
import RdmPushResultPanel from './RdmPushResultPanel.vue'

const props = defineProps<{
  teachingAssignmentId: string
  title: string
}>()
const open = defineModel<boolean>('open', { required: true })
const switchingAccount = ref(false)

const state = useRdmPush(
  () => props.teachingAssignmentId,
  () => open.value,
)

const editingAccount = computed(
  () => state.needsAccount.value || switchingAccount.value,
)

watch(open, (isOpen) => {
  if (!isOpen) switchingAccount.value = false
})

async function handleSaveAccount(values: RdmAccountFormValues) {
  await state.saveAccount(values)
  if (!state.error.value) switchingAccount.value = false
}

function handleCancel() {
  if (switchingAccount.value) {
    switchingAccount.value = false
    return
  }
  open.value = false
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(value) => !state.busy.value && (open = value)"
  >
    <DialogContent
      size="md"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Kirim ke RDM · {{ title }}</DialogTitle>
        <DialogDescription>
          Kirim nilai yang sudah dikirim ke wali kelas ke RDM.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-3">
        <RdmAccountForm
          v-if="editingAccount"
          :initial-username="state.account.value?.username"
          :verified="Boolean(state.account.value?.verifiedAt)"
          @submit="handleSaveAccount"
        />

        <template v-else-if="state.account.value">
          <div
            v-if="state.account.value.verifiedAt"
            class="flex items-center justify-between gap-2"
          >
            <p class="text-muted-foreground">
              Akun RDM {{ state.account.value.username }} · terverifikasi
              {{ formatDate(state.account.value.verifiedAt) }}
            </p>
            <Button
              v-if="!state.result.value"
              type="button"
              variant="ghost"
              size="sm"
              class="shrink-0"
              :disabled="state.busy.value"
              @click="switchingAccount = true"
            >
              <KeyRound />
              Ganti Akun
            </Button>
          </div>
          <p v-if="!state.result.value && !state.resendMessage.value">
            Kirim nilai yang sudah dikirim ke wali kelas ke RDM?
          </p>

          <Alert
            v-if="state.resendMessage.value"
            class="border-warning/30 bg-warning/10 text-warning"
          >
            <AlertTriangle />
            <AlertDescription class="text-warning">
              {{ state.resendMessage.value }}
            </AlertDescription>
          </Alert>

          <RdmPushResultPanel
            v-if="state.result.value"
            :result="state.result.value"
          />
        </template>

        <Alert
          v-if="state.error.value"
          variant="destructive"
        >
          <AlertTriangle />
          <AlertDescription>{{ state.error.value }}</AlertDescription>
        </Alert>
      </DialogBody>

      <DialogFooter
        v-if="state.result.value || !state.account.value"
        standard
      >
        <Button
          variant="outline"
          @click="open = false"
        >
          Tutup
        </Button>
      </DialogFooter>
      <DialogFooter
        v-else
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          :disabled="state.busy.value"
          @click="handleCancel"
        >
          Batal
        </Button>
        <Button
          v-if="editingAccount"
          type="submit"
          form="rdm-account-form"
          :disabled="state.busy.value"
        >
          <Loader2
            v-if="state.busy.value"
            class="animate-spin"
          />
          Simpan &amp; Cek
        </Button>
        <Button
          v-else-if="state.resendMessage.value"
          :disabled="state.busy.value"
          @click="state.push(true)"
        >
          <Loader2
            v-if="state.busy.value"
            class="animate-spin"
          />
          <Send v-else />
          Kirim Ulang
        </Button>
        <Button
          v-else
          :disabled="state.busy.value"
          @click="state.push(false)"
        >
          <Loader2
            v-if="state.busy.value"
            class="animate-spin"
          />
          <Send v-else />
          Kirim
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
