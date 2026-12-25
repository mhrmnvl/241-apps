<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import {
  DataTable,
  DataTableEmpty,
  DatePicker,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { toast } from 'vue-sonner'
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
  isFetching,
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
  <PageCard
    title="Pinjam Aset"
    back-label="Kembali ke daftar peminjaman"
    @back="handleCancel"
  >
    <form
      id="loan-form"
      class="grid grid-cols-1 gap-4 md:grid-cols-2"
      @submit.prevent="onSubmit"
    >
      <FloatingField
        v-slot="{ componentField }"
        name="purpose"
        label="Tujuan Peminjaman"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="500"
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
            :min-date="todayWib()"
            allow-future-dates
            :disabled="submitDisabled"
            @update:model-value="handleChange($event ?? '')"
          />
        </FormControl>
      </FloatingField>
    </form>
    <ServiceUnavailable
      v-if="loadError"
      subject="Unit tersedia"
      :message="loadError"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="units"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      :is-loading="isPending"
      item-label="unit"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
    >
      <template #header-left>
        <p class="text-sm text-muted-foreground">
          {{ selection.selectedCount.value }} unit dipilih
        </p>
        <Button
          v-if="selection.selectedCount.value > 0"
          type="button"
          variant="outline"
          size="sm"
          @click="selection.clear()"
        >
          Atur Ulang Pilihan
        </Button>
      </template>
      <template #header-right>
        <SearchInput
          v-model="search"
          label="Cari unit tersedia"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada unit tersedia yang sesuai." />
      </template>
    </DataTable>
    <template #footer>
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
        form="loan-form"
        :disabled="submitDisabled"
      >
        {{
          createMutation.isPending.value ? 'Mengirim...' : 'Ajukan Peminjaman'
        }}
      </Button>
    </template>
  </PageCard>
</template>
