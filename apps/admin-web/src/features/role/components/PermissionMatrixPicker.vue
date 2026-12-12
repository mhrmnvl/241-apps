<script setup lang="ts">
import { computed } from 'vue'
import { ChevronDown, ChevronUp } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { translatePermission } from '../constants/permissionLabels'
import { usePermissionMatrix } from '../composables/usePermissionMatrix'
import type { PermissionCatalogItem } from '../types'

const props = defineProps<{
  permissions: PermissionCatalogItem[]
  loading: boolean
}>()

const permissionIds = defineModel<string[]>({ required: true })

const {
  expandedGroups,
  searchQuery,
  selectedApp,
  appBuckets,
  filteredGroupedPermissions,
  totalFilteredPermissionsCount,
  toggleGroup,
  isAllModuleSelected,
  isSomeModuleSelected,
  toggleModuleAll,
  togglePermission,
  selectAll,
  deselectAll,
} = usePermissionMatrix(
  computed(() => props.permissions),
  permissionIds,
)
</script>

<template>
  <Card
    gap="none"
    class="overflow-hidden"
  >
    <CardHeader standard>
      <CardTitle size="md">
        Hak Akses - {{ permissionIds.length }} Terpilih
      </CardTitle>

      <div class="flex items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="selectAll"
        >
          Pilih Semua
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="deselectAll"
        >
          Batal Semua
        </Button>
      </div>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <SearchInput
        v-model="searchQuery"
        label="Cari modul atau hak akses"
        class="sm:w-full"
      />

      <div
        v-if="appBuckets.length > 0"
        class="flex flex-wrap gap-2"
      >
        <Button
          type="button"
          size="sm"
          :variant="selectedApp === 'ALL' ? 'default' : 'outline'"
          @click="selectedApp = 'ALL'"
        >
          Semua ({{ permissions.length }})
        </Button>
        <Button
          v-for="bucket in appBuckets"
          :key="bucket.key"
          type="button"
          size="sm"
          :variant="selectedApp === bucket.key ? 'default' : 'outline'"
          @click="selectedApp = bucket.key"
        >
          <span>{{ bucket.label }}</span>
          <Badge
            v-if="bucket.selected > 0"
            variant="secondary"
            class="ml-1"
          >
            {{ bucket.selected }}/{{ bucket.total }}
          </Badge>
        </Button>
      </div>

      <div
        v-if="loading"
        class="flex flex-col items-center justify-center py-12"
      >
        <span class="text-sm text-muted-foreground">
          Memuat daftar hak akses...
        </span>
      </div>

      <div
        v-else-if="permissions.length === 0"
        class="text-center py-12 text-muted-foreground text-sm"
      >
        Tidak ada data hak akses yang tersedia.
      </div>

      <div
        v-else-if="totalFilteredPermissionsCount === 0"
        class="text-center py-12 text-muted-foreground text-sm"
      >
        Tidak ada hak akses yang cocok dengan pencarian "{{ searchQuery }}".
      </div>

      <div
        v-else
        class="space-y-4 max-h-[500px] overflow-y-auto pr-1"
      >
        <div
          v-for="(modulePerms, groupKey) in filteredGroupedPermissions"
          :key="groupKey"
          class="border rounded-xl bg-card overflow-hidden"
        >
          <div
            class="flex items-center justify-between px-4 py-3 bg-muted/20 border-b"
          >
            <div class="flex items-center gap-3 min-w-0 flex-1 mr-2">
              <Checkbox
                :model-value="
                  isAllModuleSelected(modulePerms)
                    ? true
                    : isSomeModuleSelected(modulePerms)
                      ? 'indeterminate'
                      : false
                "
                class="shrink-0"
                @update:model-value="
                  (val: boolean | 'indeterminate') =>
                    toggleModuleAll(modulePerms, val)
                "
              />
              <span class="font-semibold text-sm select-none truncate">
                {{ groupKey }}
              </span>
              <Badge variant="secondary">
                {{
                  modulePerms.filter((p) => permissionIds.includes(p.id)).length
                }}
                / {{ modulePerms.length }}
              </Badge>
            </div>

            <Button
              type="button"
              variant="ghost"
              size="icon"
              :aria-label="
                expandedGroups[groupKey] ? 'Tutup modul' : 'Buka modul'
              "
              @click="toggleGroup(String(groupKey))"
            >
              <ChevronUp
                v-if="expandedGroups[groupKey]"
                class="size-4"
              />
              <ChevronDown
                v-else
                class="size-4"
              />
            </Button>
          </div>

          <div
            v-show="expandedGroups[groupKey]"
            class="p-4 grid grid-cols-1 md:grid-cols-2 gap-3"
          >
            <div
              v-for="perm in modulePerms"
              :key="perm.id"
              class="flex items-center gap-3 p-3 rounded-xl border hover:bg-muted/40 cursor-pointer transition-colors"
              @click="togglePermission(perm.id)"
            >
              <Checkbox
                :model-value="permissionIds.includes(perm.id)"
                class="shrink-0"
                @click.stop
                @update:model-value="() => togglePermission(perm.id)"
              />
              <div class="select-none flex-1 min-w-0">
                <div class="text-xs font-semibold truncate">
                  {{
                    translatePermission(
                      perm.code,
                      perm.description ?? undefined,
                    )
                  }}
                </div>
                <div class="text-xs text-muted-foreground truncate">
                  {{ perm.code }}
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
