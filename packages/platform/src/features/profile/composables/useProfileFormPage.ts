import { useForm } from '@mts241alikhlash/ui/form'
import { storeToRefs } from 'pinia'
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { profileService } from '../services/profileService'
import { useProfileStore } from '../stores/profileStore'
import { profileFormSchema } from './profileFormSchema'
import { useProfileTarget } from './useProfileTarget'
import type { ProfileRecord, ProfileUpdatePayload } from '../types'

const orNull = (value: string | undefined) =>
  value && value !== 'none' ? value : null

export function useProfileFormPage() {
  const router = useRouter()
  const { userId, viewRoute } = useProfileTarget()
  const { loading, profile, isSaving } = storeToRefs(useProfileStore())

  const activeTab = ref('utama')

  const form = useForm({
    validationSchema: profileFormSchema(() => profile.value),
    initialValues: {
      name: '',
      nik: '',
      gender: undefined as ProfileRecord['gender'] | undefined,
      birthPlace: '',
      birthDate: '',
      email: '',
      phone: '',
      bloodTypeId: undefined as string | undefined,
      religionId: undefined as string | undefined,
      maritalStatus: undefined as
        NonNullable<ProfileRecord['maritalStatus']> | undefined,
      kk: '',
      npwp: '',
    },
  })

  function populate(data: ProfileRecord) {
    form.resetForm({
      values: {
        name: data.name,
        nik: data.nik,
        gender: data.gender,
        birthPlace: data.birthPlace,
        birthDate: data.birthDate,
        email: data.email ?? '',
        phone: data.phone ?? '',
        bloodTypeId: data.bloodType?.id,
        religionId: data.religion?.id,
        maritalStatus: data.maritalStatus ?? undefined,
        kk: data.noKk ?? '',
        npwp: data.npwp ?? '',
      },
    })
  }

  async function reloadProfile() {
    await profileService.fetchProfile(userId.value)
    if (profile.value) populate(profile.value)
  }

  onMounted(reloadProfile)

  const back = () => router.push(viewRoute.value)

  const onSubmit = form.handleSubmit(
    async ({ kk, ...values }) => {
      const payload: ProfileUpdatePayload = {
        name: values.name,
        nik: values.nik,
        gender: values.gender,
        birthPlace: values.birthPlace,
        birthDate: values.birthDate,
        email: orNull(values.email),
        phone: orNull(values.phone),
        bloodTypeId: orNull(values.bloodTypeId),
        religionId: orNull(values.religionId),
        maritalStatus:
          values.maritalStatus === 'none' ? null : values.maritalStatus || null,
        noKk: orNull(kk),
        npwp: orNull(values.npwp),
      }
      if (await profileService.updateProfile(payload, userId.value))
        await back()
    },
    () => {
      toast.error('Gagal Menyimpan', {
        description:
          'Ada input yang belum valid atau masih kosong di tab sebelumnya.',
      })
    },
  )

  async function handleNext() {
    const result = await form.validate()
    if (result.valid) activeTab.value = 'lanjutan'
  }

  function handleBack() {
    if (activeTab.value === 'lanjutan') {
      activeTab.value = 'utama'
    } else {
      void back()
    }
  }

  return {
    loading,
    profile,
    reloadProfile,
    isSaving,
    activeTab,
    form,
    onSubmit,
    handleNext,
    handleBack,
  }
}
