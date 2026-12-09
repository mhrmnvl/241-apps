import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import { templatesService } from '../services/templatesService'
import type {
  CreateCategoryPayload,
  CreateTemplatePayload,
  SetCategorySequencePayload,
  UpdateCategoryPayload,
  UpdateTemplatePayload,
} from '../types'

export function useTemplates() {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const currentYear = new Date().getFullYear()
  const selectedYear = ref<number>(currentYear)

  const yearOptions = computed(() => {
    const years = [
      currentYear - 2,
      currentYear - 1,
      currentYear,
      currentYear + 1,
    ]
    if (!years.includes(selectedYear.value)) {
      years.push(selectedYear.value)
    }
    return [...new Set(years)].sort((left, right) => right - left)
  })

  const canManage = computed(() =>
    hasPermission('correspondence-categories.manage'),
  )

  const categoriesQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'categories',
      selectedYear.value,
    ]),
    queryFn: () =>
      templatesService.listCategories({
        year: selectedYear.value,
        includeInactive: true,
      }),
  })

  const templatesQuery = useQuery({
    queryKey: ['correspondence', 'templates'],
    queryFn: () => templatesService.listTemplates({ includeInactive: true }),
  })

  function invalidateCategories(): void {
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'categories'],
    })
  }

  function invalidateTemplates(): void {
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'templates'],
    })
  }

  const createCategoryMutation = useMutation({
    mutationFn: (payload: CreateCategoryPayload) =>
      templatesService.createCategory(payload),
    onSuccess: () => {
      invalidateCategories()
      toast.success('Kategori surat berhasil ditambahkan.')
    },
  })

  const updateCategoryMutation = useMutation({
    mutationFn: (input: { id: string; payload: UpdateCategoryPayload }) =>
      templatesService.updateCategory(input.id, input.payload),
    onSuccess: () => {
      invalidateCategories()
      toast.success('Kategori surat berhasil diperbarui.')
    },
  })

  const deleteCategoryMutation = useMutation({
    mutationFn: (id: string) => templatesService.deleteCategory(id),
    onSuccess: () => {
      invalidateCategories()
      toast.success('Kategori surat berhasil dihapus.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menghapus kategori surat.'),
      )
    },
  })

  const setCategorySequenceMutation = useMutation({
    mutationFn: (input: { id: string; payload: SetCategorySequencePayload }) =>
      templatesService.setCategorySequence(input.id, input.payload),
    onSuccess: () => {
      invalidateCategories()
      toast.success('Nomor urut kategori berhasil diperbarui.')
    },
  })

  const createTemplateMutation = useMutation({
    mutationFn: (payload: CreateTemplatePayload) =>
      templatesService.createTemplate(payload),
    onSuccess: () => {
      invalidateTemplates()
      toast.success('Template surat berhasil ditambahkan.')
    },
  })

  const updateTemplateMutation = useMutation({
    mutationFn: (input: { id: string; payload: UpdateTemplatePayload }) =>
      templatesService.updateTemplate(input.id, input.payload),
    onSuccess: () => {
      invalidateTemplates()
      toast.success('Template surat berhasil diperbarui.')
    },
  })

  const deleteTemplateMutation = useMutation({
    mutationFn: (id: string) => templatesService.deleteTemplate(id),
    onSuccess: () => {
      invalidateTemplates()
      toast.success('Template surat berhasil dihapus.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menghapus template surat.'),
      )
    },
  })

  const duplicateTemplateMutation = useMutation({
    mutationFn: (id: string) => templatesService.duplicateTemplate(id),
    onSuccess: () => {
      invalidateTemplates()
      toast.success('Template surat berhasil diduplikasi.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menduplikasi template surat.'),
      )
    },
  })

  return {
    canManage,
    selectedYear,
    yearOptions,
    setYear: (year: number) => {
      selectedYear.value = year
    },
    categoriesQuery,
    templatesQuery,
    categories: computed(() => categoriesQuery.data.value ?? []),
    categoriesPending: categoriesQuery.isPending,
    categoriesError: categoriesQuery.isError,
    refetchCategories: categoriesQuery.refetch,
    templates: computed(() => templatesQuery.data.value ?? []),
    templatesPending: templatesQuery.isPending,
    templatesError: templatesQuery.isError,
    refetchTemplates: templatesQuery.refetch,
    createCategoryMutation,
    updateCategoryMutation,
    deleteCategoryMutation,
    setCategorySequenceMutation,
    createTemplateMutation,
    updateTemplateMutation,
    deleteTemplateMutation,
    duplicateTemplateMutation,
  }
}
