<script setup lang="ts">
import { AlertCircle, Loader2, Send } from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'
import { rdmPushAllColumns } from '../components/rdmPushAllColumns'
import { useRdmPushAll } from '../composables/useRdmPushAll'

const state = useRdmPushAll()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kirim ke RDM</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="!state.canReadSemesters.value"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>
            Akun Anda belum memiliki izin baca semester (semesters.read) untuk
            memuat daftar kelas dan memulai pengiriman ke RDM.
          </AlertDescription>
        </Alert>

        <div class="flex flex-wrap items-center gap-4">
          <div class="flex items-center gap-2">
            <Checkbox
              id="rdm-resend"
              v-model="state.resend.value"
              :disabled="state.running.value || !state.canReadSemesters.value"
            />
            <Label for="rdm-resend">
              Kirim ulang yang sudah terkirim (capaian yang diedit di RDM
              kembali otomatis)
            </Label>
          </div>
          <Button
            :disabled="
              state.running.value ||
              state.loading.value ||
              !state.semesterId.value ||
              !state.canReadSemesters.value
            "
            @click="state.pushAll"
          >
            <Loader2
              v-if="state.running.value"
              class="animate-spin"
            />
            <Send v-else />
            Kirim semua
          </Button>
        </div>

        <p
          v-if="state.error.value"
          role="alert"
          class="text-control text-destructive"
        >
          {{ state.error.value }}
        </p>

        <DataTable
          :columns="rdmPushAllColumns"
          :data="state.rows.value"
          :is-loading="state.loading.value"
          hide-pagination
        />
      </CardContent>
    </Card>
  </div>
</template>
