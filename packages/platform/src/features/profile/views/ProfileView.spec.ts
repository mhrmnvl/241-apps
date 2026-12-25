// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { expect, it, vi } from 'vitest'
import { addressApi, EditAddressDialog } from '../../address'
import { useAuthStore } from '../../auth'
import { profileApi } from '../api/profileApi'
import { profileRoutes } from '../routes'
import type { ProfileRecord } from '../types'
import ProfileView from './ProfileView.vue'

const PROFILE: ProfileRecord = {
  id: 'profile-2',
  userId: 'user-2',
  username: 'guru02',
  isActive: true,
  name: 'Budi Santoso',
  nik: '3204010101800001',
  birthPlace: 'Bandung',
  birthDate: '1980-01-01',
  gender: 'MALE',
  maritalStatus: 'MARRIED',
}
const ADDRESS = {
  id: 'addr-1',
  isPrimary: true,
  street: 'Jl. Merdeka',
  rt: '001',
  rw: '002',
  village: 'CIBIRU HILIR',
  district: 'CILEUNYI',
  city: 'KABUPATEN BANDUNG',
  province: 'JAWA BARAT',
  postalCode: '40393',
  country: 'Indonesia',
}

async function openProfile(path: string) {
  setActivePinia(createPinia())
  useAuthStore().setUser({
    id: 'admin-1',
    username: 'admin',
    isActive: true,
    roles: ['ADMIN'],
    permissions: ['users.update'],
  })
  vi.spyOn(profileApi, 'getMyProfile').mockResolvedValue(PROFILE)
  vi.spyOn(profileApi, 'getProfileByUserId').mockResolvedValue(PROFILE)
  vi.spyOn(addressApi, 'getMyAddresses').mockResolvedValue([ADDRESS])
  vi.spyOn(addressApi, 'getAddressesByUserId').mockResolvedValue([ADDRESS])
  const router = createRouter({
    history: createMemoryHistory(),
    routes: profileRoutes,
  })
  await router.push(path)
  const wrapper = mount(ProfileView, {
    global: {
      plugins: [router],
      stubs: { ChangePasswordSection: true, EditAddressDialog: true },
    },
  })
  await flushPromises()
  const shown = () =>
    wrapper.findAll('input[disabled]').map((input) => {
      const element = input.element
      return element instanceof HTMLInputElement ? element.value : ''
    })
  const openTab = async (label: string) => {
    const tab = wrapper
      .findAll('[role="tab"]')
      .find((candidate) => candidate.text() === label)
    await tab?.trigger('mousedown', { button: 0 })
    await flushPromises()
  }
  return { wrapper, shown, openTab }
}

it('shows the personal data as read-only text', async () => {
  const { shown } = await openProfile('/profile')

  expect(shown()).toEqual(
    expect.arrayContaining([
      'Budi Santoso',
      '3204010101800001',
      '1 Januari 1980',
      'Laki-laki',
      'Menikah',
    ]),
  )
})

it('edits the address of the opened profile, not the own one', async () => {
  const { wrapper, shown, openTab } = await openProfile(
    '/profile/teacher/user-2',
  )
  await openTab('Alamat')

  expect(shown()).toEqual(
    expect.arrayContaining(['Jl. Merdeka', 'CIBIRU HILIR', 'JAWA BARAT']),
  )
  await wrapper
    .findAll('button')
    .find((button) => button.text() === 'Ubah Alamat')
    ?.trigger('click')

  expect(wrapper.findComponent(EditAddressDialog).props()).toMatchObject({
    open: true,
    address: ADDRESS,
    userId: 'user-2',
  })
})
