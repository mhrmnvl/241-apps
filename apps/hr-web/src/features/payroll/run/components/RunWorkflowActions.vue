<script setup lang="ts">
import { computed, ref } from 'vue'
import { CheckCircle2, Lock, RefreshCw, Send } from '@lucide/vue'
import { useAuthStore, useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import type { PayrollRun } from '../types'

const props = defineProps<{
  run: PayrollRun
  isWorking: boolean
}>()

const emit = defineEmits<{
  recalculate: []
  submit: []
  approve: []
}>()

const { can } = useRoleGuard()
const authStore = useAuthStore()
const approveDialogOpen = ref(false)

const isMaker = computed(
  () =>
    Boolean(authStore.user?.id) &&
    authStore.user?.id === props.run.createdBy.id,
)

function confirmApprove() {
  approveDialogOpen.value = false
  emit('approve')
}
</script>

<template>
  <div
    v-if="run.status === 'APPROVED'"
    class="flex items-start gap-3 rounded-lg border border-dashed p-4"
  >
    <Lock class="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground" />
    <div class="text-sm">
      <p class="font-medium">Final – disetujui</p>
      <p class="text-muted-foreground">
        Disetujui oleh {{ run.approvedBy?.displayName ?? '-' }}. Koreksi bulan
        ini dilakukan lewat run penyesuaian, bukan dengan mengubah run ini.
      </p>
    </div>
  </div>

  <div
    v-else
    class="flex flex-col items-end gap-1.5"
  >
    <div class="flex flex-wrap gap-2">
      <Button
        v-if="run.status === 'DRAFT' && can('payroll-runs.update')"
        variant="outline"
        :disabled="isWorking"
        @click="emit('recalculate')"
      >
        <RefreshCw class="h-4 w-4" />
        Hitung ulang
      </Button>

      <Button
        v-if="run.status === 'DRAFT' && can('payroll-runs.update')"
        :disabled="isWorking"
        @click="emit('submit')"
      >
        <Send class="h-4 w-4" />
        Ajukan
      </Button>

      <Button
        v-if="run.status === 'SUBMITTED' && can('payroll-runs.approve')"
        :disabled="isWorking || isMaker"
        @click="approveDialogOpen = true"
      >
        <CheckCircle2 class="h-4 w-4" />
        Setujui
      </Button>
    </div>

    <p
      v-if="
        run.status === 'SUBMITTED' && can('payroll-runs.approve') && isMaker
      "
      class="text-xs text-muted-foreground"
    >
      Pembuat run tidak dapat menyetujui perhitungannya sendiri.
    </p>
  </div>

  <AlertDialog v-model:open="approveDialogOpen">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Setujui Penggajian?</AlertDialogTitle>
        <AlertDialogDescription>
          Setelah disetujui, seluruh slip gaji pada run ini akan terkunci dan
          diterbitkan ke pegawai. Koreksi berikutnya harus melalui run
          penyesuaian.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Batal</AlertDialogCancel>
        <AlertDialogAction @click="confirmApprove">Setujui</AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
