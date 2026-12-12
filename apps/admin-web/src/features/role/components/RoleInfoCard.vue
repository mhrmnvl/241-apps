<script setup lang="ts">
import { Info } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  isEditing: boolean
  isSystemRole: boolean
  isSaving: boolean
}>()

const emit = defineEmits<{
  codeInput: [value: string]
}>()

function onCodeInput(event: Event) {
  if (event.target instanceof HTMLInputElement) {
    emit('codeInput', event.target.value.toUpperCase())
  }
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Informasi Role</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <FloatingField
        v-slot="{ componentField }"
        name="name"
        label="Nama Role"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="code"
        label="Kode Role"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="isEditing || isSaving"
            @input="onCodeInput"
          />
        </FormControl>
      </FloatingField>

      <p
        v-if="isEditing"
        class="text-xs text-muted-foreground"
      >
        Kode role tidak dapat diubah setelah dibuat.
      </p>

      <FloatingField
        v-slot="{ componentField }"
        name="description"
        label="Deskripsi"
      >
        <FormControl>
          <Textarea
            rows="3"
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>

      <Alert v-if="isSystemRole">
        <Info class="size-4" />
        <AlertTitle>Role Sistem</AlertTitle>
        <AlertDescription>
          Ini adalah role bawaan sistem. Hak akses dapat dikonfigurasi, namun
          kode role dilindungi dan tidak dapat dihapus.
        </AlertDescription>
      </Alert>
    </CardContent>
  </Card>
</template>
