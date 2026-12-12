<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { RichTextEditor } from '@/features/post'
import AgendaScheduleFields from '../components/AgendaScheduleFields.vue'
import { useAgendaForm } from '../composables/useAgendaForm'

const router = useRouter()
const { can } = useRoleGuard()
const canPublish = computed(() => can('portal-agendas.publish'))
const {
  isEdit,
  status,
  conflictDetected,
  detailQuery,
  values,
  errors,
  setFieldValue,
  busy,
  persist,
  handlePublish,
  handleUnpublish,
} = useAgendaForm()
</script>

<template>
  <div class="mx-auto w-full max-w-4xl space-y-4">
    <div class="flex items-center gap-3">
      <BackButton
        label="Kembali"
        @click="void router.push({ name: 'admin-agenda' })"
      />
      <h1 class="text-xl font-semibold">
        {{ isEdit ? 'Ubah Agenda' : 'Agenda Baru' }}
      </h1>
    </div>

    <Alert
      v-if="conflictDetected"
      variant="destructive"
      role="alert"
    >
      <AlertTriangle class="size-4" />
      <AlertTitle>Konflik pembaruan</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Agenda ini baru saja diubah pengguna lain.</span>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="() => void detailQuery.refetch()"
        >
          Muat ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Detail Agenda</CardTitle>
      </CardHeader>
      <CardContent class="space-y-4 px-4 py-4">
        <FloatingField
          v-slot="{ componentField }"
          name="title"
          label="Judul Agenda"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              name="title"
              placeholder="mis. Rapat Komite & Orang Tua Santri"
            />
          </FormControl>
        </FloatingField>

        <AgendaScheduleFields
          :start-time="values.startTime ?? ''"
          :end-time="values.endTime ?? ''"
          :start-error="errors.startTime"
          :end-error="errors.endTime"
          @update:start-time="setFieldValue('startTime', $event)"
          @update:end-time="setFieldValue('endTime', $event)"
        />

        <FloatingField
          v-slot="{ componentField }"
          name="location"
          label="Lokasi"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              name="location"
              placeholder="mis. Aula MTs Persis 241 Al-Ikhlash"
            />
          </FormControl>
        </FloatingField>

        <div class="space-y-1.5">
          <Label>Keterangan</Label>
          <RichTextEditor
            :model-value="values.description ?? ''"
            @update:model-value="setFieldValue('description', $event)"
          />
        </div>

        <div class="flex flex-wrap gap-2">
          <Button
            type="button"
            variant="outline"
            :disabled="busy"
            @click="void persist()"
          >
            Simpan
          </Button>
          <Button
            v-if="canPublish"
            type="button"
            :disabled="busy"
            @click="void handlePublish()"
          >
            Terbitkan
          </Button>
          <Button
            v-if="canPublish && isEdit && status === 'PUBLISHED'"
            type="button"
            variant="outline"
            :disabled="busy"
            @click="void handleUnpublish()"
          >
            Tarik ke draf
          </Button>
        </div>
      </CardContent>
    </Card>
  </div>
</template>
