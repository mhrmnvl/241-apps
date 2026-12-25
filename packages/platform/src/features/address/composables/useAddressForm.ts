import { computed, ref, watch } from 'vue'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { optionalField } from '@mts241alikhlash/web-shared/utils/fields'
import { toast } from 'vue-sonner'
import * as z from 'zod'
import { addressApi } from '../api/addressApi'
import { EMPTY_REGION_CODES } from '../types'
import type {
  AddressRecord,
  AddressSavePayload,
  RegionCodes,
  RegionNames,
} from '../types'

export interface AddressFormProps {
  open: boolean
  address: AddressRecord | null
  userId?: string
}

const EMPTY_ADDRESS = {
  street: '',
  rt: '',
  rw: '',
  village: '',
  district: '',
  city: '',
  province: '',
  postalCode: '',
  country: 'Indonesia',
  ...EMPTY_REGION_CODES,
}

function valuesOf(address: AddressRecord | null) {
  if (!address) return EMPTY_ADDRESS
  return {
    street: address.street,
    rt: address.rt,
    rw: address.rw,
    village: address.village,
    district: address.district,
    city: address.city,
    province: address.province,
    postalCode: address.postalCode,
    country: address.country,
    provinceCode: address.provinceCode ?? '',
    regencyCode: address.regencyCode ?? '',
    districtCode: address.districtCode ?? '',
    villageCode: address.villageCode ?? '',
  }
}

export function useAddressForm(props: AddressFormProps, onSaved: () => void) {
  const isSaving = ref(false)

  const formSchema = toTypedSchema(
    z.object({
      street: z
        .string()
        .min(1, 'Jalan / Dusun wajib diisi')
        .max(255, 'Maksimal 255 karakter'),
      rt: z.string().max(5, 'Maksimal 5 karakter'),
      rw: z.string().max(5, 'Maksimal 5 karakter'),
      village: z.string().max(100, 'Maksimal 100 karakter'),
      district: z.string().max(100, 'Maksimal 100 karakter'),
      city: z.string().max(100, 'Maksimal 100 karakter'),
      province: z.string().max(100, 'Maksimal 100 karakter'),
      provinceCode: z.string().min(1, 'Provinsi wajib dipilih'),
      regencyCode: z.string().min(1, 'Kabupaten / Kota wajib dipilih'),
      districtCode: z.string().min(1, 'Kecamatan wajib dipilih'),
      villageCode: z.string().min(1, 'Desa / Kelurahan wajib dipilih'),
      postalCode: optionalField('postalCode', () => props.address?.postalCode),
      country: z
        .string()
        .min(1, 'Negara wajib diisi')
        .max(100, 'Maksimal 100 karakter'),
    }),
  )

  const form = useForm({
    validationSchema: formSchema,
    initialValues: EMPTY_ADDRESS,
  })

  watch(
    () => [props.open, props.address] as const,
    ([open, address]) => {
      if (open) form.resetForm({ values: valuesOf(address) })
    },
    { immediate: true },
  )

  async function save(body: AddressSavePayload) {
    const { address, userId } = props
    if (!address) {
      const first = { ...body, isPrimary: true }
      return userId
        ? addressApi.createAddressForUser(userId, first)
        : addressApi.createMyAddress(first)
    }
    return userId
      ? addressApi.updateAddressForUser(userId, address.id, body)
      : addressApi.updateMyAddress(address.id, body)
  }

  const onSubmit = form.handleSubmit(async (values) => {
    isSaving.value = true
    try {
      await save({ ...values, postalCode: values.postalCode ?? '' })
      toast.success('Berhasil', {
        description: 'Data alamat berhasil diperbarui',
      })
      onSaved()
    } catch (err) {
      toast.error('Gagal memperbarui alamat', {
        description: readServiceError(
          err,
          'Terjadi kesalahan saat menyimpan data.',
        ),
      })
    } finally {
      isSaving.value = false
    }
  })

  const regionCodes = computed<RegionCodes>(() => ({
    provinceCode: form.values.provinceCode ?? '',
    regencyCode: form.values.regencyCode ?? '',
    districtCode: form.values.districtCode ?? '',
    villageCode: form.values.villageCode ?? '',
  }))

  const regionErrors = computed(() => ({
    provinceCode: form.errors.value.provinceCode,
    regencyCode: form.errors.value.regencyCode,
    districtCode: form.errors.value.districtCode,
    villageCode: form.errors.value.villageCode,
  }))

  function setRegionCodes(codes: RegionCodes) {
    form.setValues(codes)
  }

  function setRegionNames(names: RegionNames) {
    form.setValues(names)
  }

  return {
    isSaving,
    regionCodes,
    regionErrors,
    setRegionCodes,
    setRegionNames,
    form,
    onSubmit,
  }
}
