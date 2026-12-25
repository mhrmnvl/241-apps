// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, reactive } from 'vue'
import { toast } from 'vue-sonner'
import { addressApi } from '../api/addressApi'
import type { AddressRecord } from '../types'
import { useAddressForm } from './useAddressForm'

vi.mock('vue-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }))
vi.mock('../api/addressApi', () => ({
  addressApi: {
    createMyAddress: vi.fn(),
    createAddressForUser: vi.fn(),
    updateMyAddress: vi.fn(),
    updateAddressForUser: vi.fn(),
  },
}))

const codes = {
  provinceCode: '32',
  regencyCode: '32.04',
  districtCode: '32.04.01',
  villageCode: '32.04.01.2001',
}
const names = {
  province: 'JAWA BARAT',
  city: 'KABUPATEN BANDUNG',
  district: 'CILEUNYI',
  village: 'CIBIRU HILIR',
}
const saved: AddressRecord = {
  id: 'addr-1',
  isPrimary: true,
  street: 'Jl. Merdeka',
  rt: '001',
  rw: '002',
  postalCode: '40393',
  country: 'Indonesia',
  ...names,
  ...codes,
}

function setup(address: AddressRecord | null, userId?: string) {
  const onSaved = vi.fn()
  const props = reactive({ open: true, address, userId })
  let form!: ReturnType<typeof useAddressForm>
  mount(
    defineComponent({
      setup() {
        form = useAddressForm(props, onSaved)
        return () => null
      },
    }),
  )
  return { form, onSaved }
}

beforeEach(() => {
  vi.clearAllMocks()
})

describe('useAddressForm', () => {
  it('restores the saved names and codes', () => {
    const { form } = setup(saved)

    expect(form.regionCodes.value).toEqual(codes)
    expect(form.form.values).toMatchObject(names)
  })

  it('saves the chosen region of the own address', async () => {
    const { form, onSaved } = setup(saved)
    const nextCodes = {
      provinceCode: '31',
      regencyCode: '31.71',
      districtCode: '31.71.01',
      villageCode: '31.71.01.1001',
    }
    const nextNames = {
      province: 'DKI JAKARTA',
      city: 'JAKARTA PUSAT',
      district: 'GAMBIR',
      village: 'GAMBIR',
    }

    form.setRegionCodes(nextCodes)
    form.setRegionNames(nextNames)
    await form.onSubmit()

    expect(addressApi.updateMyAddress).toHaveBeenCalledWith(
      'addr-1',
      expect.objectContaining({
        street: 'Jl. Merdeka',
        ...nextCodes,
        ...nextNames,
      }),
    )
    expect(onSaved).toHaveBeenCalledOnce()
  })

  it('saves the address of the person whose profile is open', async () => {
    const { form } = setup(saved, 'user-2')

    await form.onSubmit()

    expect(addressApi.updateAddressForUser).toHaveBeenCalledWith(
      'user-2',
      'addr-1',
      expect.objectContaining(codes),
    )
    expect(addressApi.updateMyAddress).not.toHaveBeenCalled()
  })

  it('creates a primary address with empty text for the optional fields', async () => {
    const { form } = setup(null)

    form.form.setFieldValue('street', 'Jl. Merdeka')
    form.setRegionCodes(codes)
    form.setRegionNames(names)
    await form.onSubmit()

    expect(addressApi.createMyAddress).toHaveBeenCalledWith({
      street: 'Jl. Merdeka',
      rt: '',
      rw: '',
      postalCode: '',
      country: 'Indonesia',
      isPrimary: true,
      ...codes,
      ...names,
    })
  })

  it('requires the complete region chain', async () => {
    const { form, onSaved } = setup({
      ...saved,
      provinceCode: null,
      regencyCode: null,
      districtCode: null,
      villageCode: null,
    })

    await form.onSubmit()

    expect(addressApi.updateMyAddress).not.toHaveBeenCalled()
    expect(onSaved).not.toHaveBeenCalled()
    expect(form.regionErrors.value).toMatchObject({
      provinceCode: 'Provinsi wajib dipilih',
      villageCode: 'Desa / Kelurahan wajib dipilih',
    })
  })

  it('stays open and says so when saving fails', async () => {
    vi.mocked(addressApi.updateMyAddress).mockRejectedValue(new Error('down'))
    const { form, onSaved } = setup(saved)

    await form.onSubmit()
    await flushPromises()

    expect(onSaved).not.toHaveBeenCalled()
    expect(form.isSaving.value).toBe(false)
    expect(toast.error).toHaveBeenCalledWith(
      'Gagal memperbarui alamat',
      expect.anything(),
    )
  })
})
