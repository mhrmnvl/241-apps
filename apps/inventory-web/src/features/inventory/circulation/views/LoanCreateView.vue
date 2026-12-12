<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import {
  BackButton,
  DataTable,
  DatePicker,
  SearchInput,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { toast } from 'vue-sonner'
import { clampPageLimit } from '@/shared/format'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { createLendableUnitColumns } from '../components/lendableUnitColumns'
import { useLoanCreate } from '../composables/useLoanCreate'
import { createLoanSchema } from '../schemas/circulationSchemas'

const router = useRouter()
const { metadata } = useInventoryMetadata()
const {
  page,
  pageSize,
  search,
  units,
  totalItems,
  isPending,
  loadError,
  refetch,
  selection,
  createMutation,
} = useLoanCreate()

const { handleSubmit } = useForm({
  validationSchema: createLoanSchema,
  initialValues: {
    purpose: '',
    expectedReturnDate: '',
  },
})

const submitDisabled = computed(
  () => createMutation.isPending.value || Boolean(loadError.value),
)

const columns = computed(() =>
  createLendableUnitColumns({
    metadata: metadata.value,
    selection: {
      rows: () => units.value,
      isSelected: selection.isSelected,
      toggleOne: selection.toggleOne,
      toggleAllVisible: (checked) => selection.toggleAll(units.value, checked),
      ariaLabelAll: 'Pilih semua unit di halaman ini',
      ariaLabelRow: 'Pilih unit untuk dipinjam',
    },
  }),
)

const onSubmit = handleSubmit(async (values) => {
  if (selection.selectedCount.value === 0) {
    toast.error('Pilih minimal satu unit untuk dipinjam.')
    return
  }
  try {
    await createMutation.mutateAsync({
      purpose: values.purpose.trim(),
      expectedReturnDate: values.expectedReturnDate,
      unitIds: selection.selectedItems.value.map((unit) => unit.id),
    })
    void router.push({ name: 'inventory-loans' })
  } catch {
    return
  }
})

function handleCancel() {
  void router.push({ name: 'inventory-loans' })
}
</script>

<template>
  <div class="w-full space-y-6 p-4 sm:p-6">
    <Card gap="none">
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar peminjaman"
            @click="handleCancel"
          />
          <div>
            <CardTitle size="lg">Ajukan Peminjaman Aset</CardTitle>
            <p class="mt-1 text-sm text-muted-foreground">
              Tentukan tujuan, tanggal kembali, dan pilih unit aset yang akan
              dipinjam.
            </p>
          </div>
        </div>
      </CardHeader>

      <CardContent variant="standard">
        <form
          class="space-y-6"
          @submit.prevent="onSubmit"
        >
          <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
            <FloatingField
              v-slot="{ componentField }"
              name="purpose"
              label="Tujuan Peminjaman"
              required
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  :disabled="submitDisabled"
                />
              </FormControl>
            </FloatingField>

            <FloatingField
              v-slot="{ value, handleChange }"
              name="expectedReturnDate"
              label="Rencana Tanggal Kembali"
              required
            >
              <FormControl>
                <DatePicker
                  :model-value="String(value ?? '')"
                  :disabled="submitDisabled"
                  @update:model-value="handleChange($event ?? '')"
                />
              </FormControl>
            </FloatingField>
          </div>

          <div class="space-y-4">
            <div class="flex flex-wrap items-center justify-between gap-3">
              <div>
                <h3 class="text-sm font-semibold">Unit Tersedia</h3>
                <p class="text-xs text-muted-foreground">
                  {{ selection.selectedCount.value }} unit dipilih
                </p>
              </div>
              <div class="flex items-center gap-2">
                <Button
                  v-if="selection.selectedCount.value > 0"
                  type="button"
                  variant="outline"
                  size="sm"
                  @click="selection.clear()"
                >
                  Reset Pilihan
                </Button>
                <SearchInput
                  :model-value="search"
                  label="Cari unit tersedia"
                  @update:model-value="search = $event ?? ''"
                />
              </div>
            </div>

            <Alert
              v-if="loadError"
              variant="destructive"
              role="alert"
            >
              <AlertTitle>Gagal Memuat Unit Tersedia</AlertTitle>
              <AlertDescription class="flex items-center justify-between gap-4">
                <span>{{ loadError }}</span>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  @click="void refetch()"
                >
                  Coba Lagi
                </Button>
              </AlertDescription>
            </Alert>

            <DataTable
              :columns="columns"
              :data="units"
              :total-items="totalItems"
              :page="page"
              :page-size="clampPageLimit(pageSize)"
              :is-loading="isPending"
              item-label="unit"
              @update:page="page = $event"
              @update:page-size="pageSize = clampPageLimit($event)"
            />
          </div>

          <div class="flex items-center justify-end gap-3">
            <Button
              type="button"
              variant="outline"
              :disabled="createMutation.isPending.value"
              @click="handleCancel"
            >
              Batal
            </Button>
            <Button
              type="submit"
              :disabled="submitDisabled"
            >
              {{
                createMutation.isPending.value
                  ? 'Mengirim...'
                  : 'Ajukan Peminjaman'
              }}
            </Button>
          </div>
        </form>
      </CardContent>
    </Card>
  </div>
</template>
