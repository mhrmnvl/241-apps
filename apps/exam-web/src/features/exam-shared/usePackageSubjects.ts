import { onMounted, ref } from 'vue'
import { unwrapPage } from '@mts241alikhlash/web-shared/utils/service-client'
import { examClient } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { subjectApi } from '@/features/lookup/subject'

interface SubjectNames {
  byPackage: Map<string, string>
  bySubject: Map<string, string>
}

const EMPTY: SubjectNames = {
  byPackage: new Map<string, string>(),
  bySubject: new Map<string, string>(),
}

let loaded: SubjectNames | null = null
let inflight: Promise<SubjectNames> | null = null

async function fetchMap(): Promise<SubjectNames> {
  const [approved, locked, subjects] = await Promise.all([
    fetchAllPages((page, limit) =>
      unwrapPage(
        examClient.GET('/exam-packages', {
          params: { query: { status: 'APPROVED', page, limit } },
        }),
      ),
    ),
    fetchAllPages((page, limit) =>
      unwrapPage(
        examClient.GET('/exam-packages', {
          params: { query: { status: 'LOCKED', page, limit } },
        }),
      ),
    ),
    fetchAllPages((page, limit) => subjectApi.getSubjects({ page, limit })),
  ])
  const packages = [...approved, ...locked]
  const names = new Map(subjects.map((item) => [item.id, item.name]))
  const byPackage = new Map(
    packages.flatMap((item) => {
      const name = names.get(item.subjectId)
      return name === undefined ? [] : [[item.id, name] as const]
    }),
  )
  return { byPackage, bySubject: names }
}

async function loadMap(): Promise<SubjectNames> {
  if (loaded !== null) return loaded
  inflight ??= fetchMap()
    .then((map) => {
      loaded = map
      return map
    })
    .catch(() => EMPTY)
    .finally(() => {
      inflight = null
    })
  return inflight
}

export const subjectFromTitle = (title: string): string => {
  const subject = title
    .replace(
      /^(Paket\s+)?(ASAS|ASTS|UAS|UTS|PAS|PTS|UH|Ulangan Harian|Tugas)\s+/i,
      '',
    )
    .replace(/\s+Kelas\s+\d+.*$/i, '')
    .trim()
  return subject === '' ? title : subject
}

export function usePackageSubjects() {
  const names = ref(loaded ?? EMPTY)
  const ready = ref(loaded !== null)

  onMounted(async () => {
    names.value = await loadMap()
    ready.value = true
  })

  const subjectOf = (
    packageId: string | null,
    title: string | null,
    subjectId: string | null = null,
  ): string =>
    (packageId === null ? undefined : names.value.byPackage.get(packageId)) ??
    (subjectId === null ? undefined : names.value.bySubject.get(subjectId)) ??
    subjectFromTitle(title ?? '-')

  return { subjectOf, ready }
}
