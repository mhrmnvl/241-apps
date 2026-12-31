import { computed, ref, toValue, type MaybeRefOrGetter } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  usePortalMediaLibraryQuery,
  type MediaSelection,
} from '@/features/media'

export function useDownloadFiles(hasFiles: MaybeRefOrGetter<boolean>) {
  const { can } = useRoleGuard()
  const canRead = computed(() => can('portal-posts.read'))
  const canUpload = computed(() => can('files.create'))
  const canPick = computed(() => canRead.value || canUpload.value)

  const permissionNote = computed(() => {
    if (!canPick.value) {
      return 'Anda tidak punya izin membuka pustaka media atau mengunggah berkas. Minta petugas yang punya izin untuk memilih berkasnya.'
    }
    if (!canRead.value) {
      return 'Anda tidak punya izin membuka pustaka media, jadi hanya bisa mengunggah berkas baru.'
    }
    if (!canUpload.value) {
      return 'Anda tidak punya izin mengunggah berkas, jadi hanya bisa memilih dari pustaka media.'
    }
    return null
  })

  const library = usePortalMediaLibraryQuery(
    () => canRead.value && toValue(hasFiles),
  )
  const pickedNames = ref<Record<string, string>>({})

  function rememberName({ fileId, originalName }: MediaSelection) {
    pickedNames.value = { ...pickedNames.value, [fileId]: originalName }
  }

  function describeFile(fileId: string | null): string {
    if (!fileId) return 'Belum ada berkas. Pilih PDF dulu sebelum menyimpan.'
    const name =
      pickedNames.value[fileId] ??
      library.data.value?.find((item) => item.id === fileId)?.originalName
    if (name) return name
    if (!canRead.value) {
      return 'Berkas sudah terpasang. Namanya hanya terlihat oleh petugas yang boleh membuka pustaka media.'
    }
    if (library.isError.value) {
      return 'Berkas sudah terpasang, tetapi namanya gagal dimuat.'
    }
    return library.data.value
      ? 'Berkas ini tidak ada lagi di pustaka media. Pilih berkas lain.'
      : 'Memuat nama berkas…'
  }

  return { canPick, permissionNote, rememberName, describeFile }
}
