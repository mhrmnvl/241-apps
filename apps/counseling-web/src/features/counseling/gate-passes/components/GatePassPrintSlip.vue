<script setup lang="ts">
import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { SchoolProfileRef } from '@/features/counseling/references/types'
import {
  GATE_PASS_DIRECTION_LABELS,
  GATE_PASS_REASON_LABELS,
  GATE_PASS_STATUS_LABELS,
} from '@/shared/labels'
import type { GatePass } from '../types'

const props = defineProps<{
  gatePass: GatePass
  schoolProfile?: SchoolProfileRef | null
}>()

const madrasahName = computed(
  () => props.schoolProfile?.name || 'MTs Persis 241 Al-Ikhlash',
)

function hmLabel(raw: string | null | undefined): string {
  const formatted = formatTime(raw)
  return formatted === '-' ? '-' : `${formatted} WIB`
}

const pickupLabel = computed(() => {
  const name = props.gatePass.pickupPersonName?.trim()
  const relation = props.gatePass.pickupPersonRelation?.trim()
  if (!name && !relation) return ''
  if (name && relation) return `${name} (${relation})`
  return name || relation || ''
})

function handlePrint() {
  if (typeof window.print === 'function') {
    window.print()
  }
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex justify-end print:hidden">
      <Button
        type="button"
        data-testid="print-gate-pass-slip"
        @click="handlePrint"
      >
        <Printer aria-hidden="true" />
        Cetak Slip
      </Button>
    </div>

    <div
      data-testid="gate-pass-print-slip"
      class="gate-pass-slip rounded-md border border-border bg-card p-6 text-card-foreground shadow-xs print:border-foreground print:shadow-none"
    >
      <div class="border-b border-border pb-3 text-center">
        <p
          class="text-xs font-semibold uppercase tracking-wide text-muted-foreground"
        >
          {{ madrasahName }}
        </p>
        <h3 class="mt-1 text-base font-bold uppercase tracking-wider">
          SLIP IZIN KELUAR-MASUK SANTRI
        </h3>
        <p class="mt-1 text-xs font-medium text-muted-foreground tabular-nums">
          No. {{ gatePass.passNumber }}
        </p>
      </div>

      <dl class="mt-4 grid gap-3 text-sm sm:grid-cols-2">
        <div>
          <dt class="text-xs text-muted-foreground">Nama Santri</dt>
          <dd class="font-semibold">{{ gatePass.studentNameSnapshot }}</dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">NIS / Kelas</dt>
          <dd class="font-medium tabular-nums">
            {{ gatePass.studentNisSnapshot ?? '-' }} ·
            {{ gatePass.classroomNameSnapshot ?? '-' }}
          </dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">Tanggal Izin</dt>
          <dd class="font-medium">
            {{ formatDate(gatePass.passDate, 'long') }}
          </dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">Jenis &amp; Status</dt>
          <dd class="font-medium">
            {{ GATE_PASS_DIRECTION_LABELS[gatePass.direction] }} ·
            {{ GATE_PASS_STATUS_LABELS[gatePass.status] }}
          </dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">Kategori Alasan</dt>
          <dd class="font-medium">
            {{ GATE_PASS_REASON_LABELS[gatePass.reasonCategory] }}
          </dd>
        </div>
        <div>
          <dt class="text-xs text-muted-foreground">Jam Keluar</dt>
          <dd class="font-semibold tabular-nums">
            {{ hmLabel(gatePass.departureTime) }}
          </dd>
        </div>
        <div v-if="gatePass.direction === 'EXIT_RETURN'">
          <dt class="text-xs text-muted-foreground">Perkiraan Kembali</dt>
          <dd class="font-medium tabular-nums">
            {{ hmLabel(gatePass.expectedReturnTime) }}
          </dd>
        </div>
        <div v-if="gatePass.actualReturnTime">
          <dt class="text-xs text-muted-foreground">Jam Kembali Aktual</dt>
          <dd class="font-semibold tabular-nums">
            {{ hmLabel(gatePass.actualReturnTime) }}
          </dd>
        </div>
        <div
          v-if="pickupLabel"
          class="sm:col-span-2"
        >
          <dt class="text-xs text-muted-foreground">Penjemput</dt>
          <dd class="font-medium">{{ pickupLabel }}</dd>
        </div>
        <div class="sm:col-span-2">
          <dt class="text-xs text-muted-foreground">Alasan Izin</dt>
          <dd class="font-medium">{{ gatePass.reason }}</dd>
        </div>
        <div
          v-if="gatePass.notes"
          class="sm:col-span-2"
        >
          <dt class="text-xs text-muted-foreground">Catatan</dt>
          <dd>{{ gatePass.notes }}</dd>
        </div>
      </dl>

      <div
        class="mt-6 grid grid-cols-2 gap-6 border-t border-border pt-4 text-center text-xs"
      >
        <div>
          <p class="text-muted-foreground">Petugas Pemberi Izin</p>
          <div class="h-14" />
          <p class="font-semibold">
            {{ gatePass.approvedByName ?? 'Petugas Piket' }}
          </p>
        </div>
        <div>
          <p class="text-muted-foreground">Petugas Gerbang / Penjemput</p>
          <div class="h-14" />
          <p class="font-semibold">
            {{ gatePass.pickupPersonName || 'Petugas Gerbang' }}
          </p>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
@media print {
  .gate-pass-slip {
    max-width: 148mm;
    margin: 0 auto;
    page-break-inside: avoid;
  }
}
</style>
