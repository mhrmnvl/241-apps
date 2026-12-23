<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { computed, ref } from 'vue'
import type { FormApplicationRecord } from '../types'

const props = defineProps<{
  application: FormApplicationRecord
  academicYearName: string | null
  requiresAgreement: boolean
}>()

const emit = defineEmits<{ start: [] }>()
const agreed = ref(false)

const requiredDocuments = computed(() =>
  props.application.documentTypes
    .filter((type) => type.requirement === 'REQUIRED')
    .map((type) => type.name),
)
</script>

<template>
  <div class="space-y-4 text-control">
    <Card gap="none">
      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <section class="space-y-1 border-b pb-4">
          <p class="text-xs font-medium text-muted-foreground">
            Gelombang Pendaftaran
          </p>
          <p class="break-words text-base font-medium">
            {{ application.wave?.name }}
            <span
              v-if="academicYearName"
              class="font-normal text-muted-foreground"
            >
              · {{ academicYearName }}
            </span>
          </p>
          <p v-if="application.wave">
            Periode {{ formatDate(application.wave.startDate, 'long') }} –
            {{ formatDate(application.wave.endDate, 'long') }} · Biaya
            {{ formatRupiah(application.wave.registrationFee) }}
          </p>
          <p class="text-muted-foreground">
            No. Pendaftaran {{ application.registrationNumber }}
          </p>
        </section>

        <section class="space-y-3">
          <h2 class="text-base font-medium">Ketentuan Pendaftaran</h2>
          <p
            v-if="application.wave?.description"
            class="whitespace-pre-line"
          >
            {{ application.wave.description }}
          </p>
          <ol class="list-decimal space-y-2 pl-4">
            <li>
              Isi data sesuai dokumen resmi (Kartu Keluarga, akta kelahiran, dan
              ijazah/SKL).
            </li>
            <li>
              Isian tersimpan setiap berpindah langkah, jadi formulir bisa
              dilanjutkan kapan saja sebelum dikirim.
            </li>
            <li>
              Siapkan berkas wajib
              <template v-if="requiredDocuments.length">
                ({{ requiredDocuments.join(', ') }})
              </template>
              dalam format JPG, PNG, atau PDF, maksimal 10 MB per berkas.
            </li>
            <li v-if="application.wave">
              Biaya pendaftaran
              {{ formatRupiah(application.wave.registrationFee) }} ditransfer ke
              rekening yang tertera di langkah Pembayaran. Bukti transfer boleh
              diunggah setelah formulir dikirim.
            </li>
            <li v-if="application.wave">
              Formulir dikirim paling lambat
              {{ formatDate(application.wave.endDate, 'long') }}.
            </li>
            <li>
              Setelah dikirim, formulir tidak dapat diubah kecuali panitia
              meminta revisi. Pengumuman hasil disampaikan melalui akun ini.
            </li>
          </ol>
        </section>
      </CardContent>
    </Card>

    <label
      v-if="requiresAgreement"
      class="flex items-start gap-2"
    >
      <Checkbox
        :model-value="agreed"
        class="mt-0.5"
        @update:model-value="agreed = $event === true"
      />
      <span>
        Saya sudah membaca dan memahami ketentuan pendaftaran, dan data yang
        saya isi adalah data yang benar.
      </span>
    </label>

    <div class="flex justify-end">
      <Button
        :disabled="requiresAgreement && !agreed"
        @click="emit('start')"
      >
        {{ requiresAgreement ? 'Mulai Isi Formulir' : 'Tutup' }}
      </Button>
    </div>
  </div>
</template>
