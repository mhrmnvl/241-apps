<script setup lang="ts">
import { computed, ref, toRef, watch } from 'vue'
import QRCode from 'qrcode'
import { Button } from '@mts241alikhlash/ui/button'
import { useCredentialPrintBatch } from '../composables/useCredentials'

const props = defineProps<{ userIds: string[] }>()

const batchQuery = useCredentialPrintBatch(toRef(props, 'userIds'))
const printBatch = computed(() => batchQuery.data.value ?? [])
const qrByCredential = ref<Record<string, string>>({})

async function renderCodes() {
  const rendered: Record<string, string> = {}
  for (const credential of printBatch.value) {
    rendered[credential.id] = await QRCode.toDataURL(credential.code, {
      errorCorrectionLevel: 'M',
      margin: 2,
      width: 320,
    })
  }
  qrByCredential.value = rendered
}

watch(
  printBatch,
  () => {
    void renderCodes()
  },
  { immediate: true },
)

function printSheet() {
  window.print()
}
</script>

<template>
  <div class="space-y-6 p-6">
    <div class="flex items-center justify-between print:hidden">
      <div>
        <h1 class="text-lg font-semibold">Cetak Kartu</h1>
        <p class="text-sm text-muted-foreground">
          {{ printBatch.length }} kartu siap dicetak.
        </p>
      </div>
      <Button
        :disabled="printBatch.length === 0"
        @click="printSheet"
      >
        Cetak
      </Button>
    </div>

    <div
      class="grid grid-cols-2 gap-4 print:grid-cols-2"
      data-testid="card-sheet"
    >
      <div
        v-for="credential in printBatch"
        :key="credential.id"
        class="flex break-inside-avoid items-center gap-4 rounded-lg border p-4"
      >
        <img
          v-if="qrByCredential[credential.id]"
          :src="qrByCredential[credential.id]"
          :alt="`QR ${credential.holder.displayName ?? ''}`"
          class="h-28 w-28"
        />
        <div class="min-w-0 space-y-1">
          <p class="truncate font-semibold">
            {{ credential.holder.displayName ?? 'Tanpa nama' }}
          </p>
          <p class="text-sm text-muted-foreground">
            {{ credential.holder.identifier }}
          </p>
          <p class="text-xs text-muted-foreground">
            {{ credential.subjectType === 'STUDENT' ? 'Siswa' : 'Pegawai' }}
          </p>
        </div>
      </div>
    </div>

    <p
      v-if="!batchQuery.isPending.value && printBatch.length === 0"
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Tidak ada kartu aktif untuk orang yang dipilih.
    </p>
  </div>
</template>
