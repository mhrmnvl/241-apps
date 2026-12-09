<script setup lang="ts">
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
import type { SchoolProfileRef } from '@/features/counseling/references/types'
import type { GatePass } from '../types'
import GatePassPrintSlip from './GatePassPrintSlip.vue'

defineProps<{
  open: boolean
  gatePass: GatePass | null
  schoolProfile?: SchoolProfileRef | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-gate-pass-slip-dialog
    >
      <DialogHeader
        standard
        class="print:hidden"
      >
        <DialogTitle>Slip Izin Keluar-Masuk</DialogTitle>
        <DialogDescription>
          Cetak atau simpan slip izin keluar-masuk santri sebagai bukti izin
          resmi di gerbang madrasah.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <GatePassPrintSlip
          v-if="gatePass"
          :gate-pass="gatePass"
          :school-profile="schoolProfile"
        />
      </DialogBody>
      <DialogFooter
        standard
        class="justify-end print:hidden"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
