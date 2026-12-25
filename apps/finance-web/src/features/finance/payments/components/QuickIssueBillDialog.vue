<script setup lang="ts">
import { useId } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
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
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type {
  AcademicYearRefItem,
  FeePackageItem,
  FeeTypeItem,
  SemesterRefItem,
  StudentBillItem,
} from '../../shared/types'
import { useQuickIssueBill } from '../composables/useQuickIssueBill'
import QuickIssueBillFields from './QuickIssueBillFields.vue'

const props = defineProps<{
  open: boolean
  payerKind: StudentBillItem['payerKind']
  payerUserId: string
  payerLabel: string
  feeTypes: FeeTypeItem[]
  feePackages: FeePackageItem[]
  academicYears: AcademicYearRefItem[]
  semesters: SemesterRefItem[]
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  issued: [bill: StudentBillItem]
}>()

const yearSelectId = useId()
const issueDateId = useId()
const noteInputId = useId()

const state = useQuickIssueBill(props, {
  onIssued: (bill) => emit('issued', bill),
  onClose: () => emit('update:open', false),
})
</script>

<template>
  <Dialog
    :open="open"
    :busy="state.issueMutation.isPending.value"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="quick-issue-bill-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Terbitkan Tagihan Cepat</DialogTitle>
        <DialogDescription>
          Terbitkan tagihan baru untuk {{ payerLabel || 'pembayar terpilih' }}
          agar langsung muncul di daftar pembayaran loket.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="state.submitError.value"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ state.submitError.value }}</AlertDescription>
        </Alert>

        <div class="flex gap-2">
          <Button
            type="button"
            size="sm"
            :variant="state.mode.value === 'FEE_TYPE' ? 'default' : 'outline'"
            :disabled="state.issueMutation.isPending.value"
            @click="state.mode.value = 'FEE_TYPE'"
          >
            Jenis Biaya Satuan
          </Button>
          <Button
            type="button"
            size="sm"
            :variant="
              state.mode.value === 'FEE_PACKAGE' ? 'default' : 'outline'
            "
            :disabled="state.issueMutation.isPending.value"
            @click="state.mode.value = 'FEE_PACKAGE'"
          >
            Paket Biaya
          </Button>
        </div>

        <div class="grid gap-3 sm:grid-cols-2">
          <div class="space-y-1.5">
            <Label :for="yearSelectId">Tahun Ajaran</Label>
            <Select
              v-model="state.academicYearId.value"
              :disabled="state.issueMutation.isPending.value"
              data-testid="quick-issue-year-select"
            >
              <SelectTrigger
                :id="yearSelectId"
                class="w-full"
              >
                <SelectValue placeholder="Pilih tahun ajaran" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="year in academicYears"
                  :key="year.id"
                  :value="year.id"
                >
                  {{ year.name }}{{ year.isActive ? ' (Aktif)' : '' }}
                </SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div class="space-y-1.5">
            <Label :for="issueDateId">Tanggal Terbit</Label>
            <DatePicker
              :id="issueDateId"
              v-model="state.issueDate.value"
              allow-future-dates
              :disabled="state.issueMutation.isPending.value"
            />
          </div>
        </div>

        <QuickIssueBillFields
          v-model:fee-type-id="state.feeTypeId.value"
          v-model:fee-package-id="state.feePackageId.value"
          v-model:semester-id="state.semesterId.value"
          v-model:period-month="state.periodMonth.value"
          v-model:period-year="state.periodYear.value"
          v-model:amount="state.amount.value"
          :mode="state.mode.value"
          :fee-types="feeTypes"
          :active-fee-types="state.activeFeeTypes.value"
          :active-fee-packages="state.activeFeePackages.value"
          :selected-fee-type="state.selectedFeeType.value"
          :selected-fee-package="state.selectedFeePackage.value"
          :filtered-semesters="state.filteredSemesters.value"
          :disabled="state.issueMutation.isPending.value"
        />

        <div class="space-y-1.5">
          <Label :for="noteInputId">Catatan (Opsional)</Label>
          <Input
            :id="noteInputId"
            v-model="state.note.value"
            placeholder="Keterangan singkat tagihan"
            :disabled="state.issueMutation.isPending.value"
          />
        </div>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="state.issueMutation.isPending.value"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="state.issueMutation.isPending.value"
          data-testid="quick-issue-submit-button"
          @click="state.handleSubmit"
        >
          {{
            state.issueMutation.isPending.value
              ? 'Menerbitkan...'
              : 'Terbitkan Tagihan'
          }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
