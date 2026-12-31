// @vitest-environment happy-dom
import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import { mountLoaded, mountWithQueries } from '@/test/prayerCalendar'
import { landingApi } from '../api/landingApi'
import type { EmployeeMessage, SchoolLeadershipMember } from '../types'
import LandingPeopleSection from './LandingPeopleSection.vue'

const leader = (
  userId: string,
  name: string,
  positionName: string,
): SchoolLeadershipMember => ({ userId, name, positionName })

const message = (
  name: string,
  group: EmployeeMessage['group'],
  position: string | null = null,
): EmployeeMessage => ({
  id: `m-${name}`,
  name,
  group,
  position,
  message: `Pesan dari ${name}.`,
})

const PRINCIPAL = leader('u1', 'Budi', 'Kepala Madrasah')
const VICE = leader('u2', 'Aisyah', 'Wakamad Kurikulum')

function serve(messages: EmployeeMessage[]) {
  return vi.spyOn(landingApi, 'getEmployeeMessages').mockResolvedValue(messages)
}

const people = (leadership: SchoolLeadershipMember[] = []) =>
  mountLoaded(LandingPeopleSection, { leadership })

enableAutoUnmount(afterEach)
beforeEach(() => vi.restoreAllMocks())

describe('people of the school', () => {
  it('shows the samples with their sign while nobody is known', async () => {
    serve([])
    const wrapper = await people()
    expect(wrapper.findAll('.person')).toHaveLength(10)
    expect(wrapper.text()).toContain('Contoh')
  })

  it('drops every invented person as soon as one is real', async () => {
    serve([message('Citra', 'EDUCATOR', 'Guru IPA')])
    const wrapper = await people()
    expect(wrapper.findAll('.person-name').map((name) => name.text())).toEqual([
      'Citra',
    ])
    expect(wrapper.text()).toContain('Guru IPA')
    expect(wrapper.text()).toContain('Pesan dari Citra.')
    expect(wrapper.text()).not.toContain('Contoh')
  })

  it('keeps a leader without a message, in the order of the school, and nobody twice', async () => {
    serve([
      message('Aisyah', 'LEADERSHIP', 'Wakamad Kurikulum'),
      message('Citra', 'EDUCATOR'),
      message('Dewi', null),
    ])
    const wrapper = await people([
      PRINCIPAL,
      VICE,
      leader('u1', 'Budi', 'Guru Fikih'),
    ])
    expect(wrapper.findAll('.person-name').map((name) => name.text())).toEqual([
      'Budi',
      'Aisyah',
      'Citra',
      'Dewi',
    ])
    expect(wrapper.findAll('button.person')).toHaveLength(3)
    await wrapper.get('.person').trigger('click')
    expect(wrapper.text()).toContain('Pesan dari Aisyah.')
    expect(wrapper.get('.person-role').text()).toBe(
      'Kepala Madrasah, Guru Fikih',
    )
  })

  it('offers only the groups with people and keeps the rest under Semua', async () => {
    serve([message('Aisyah', 'LEADERSHIP'), message('Dewi', null)])
    const wrapper = await people([PRINCIPAL])
    expect(wrapper.findAll('.marker-tab').map((tab) => tab.text())).toEqual([
      'Semua',
      'Pimpinan',
    ])
    await buttonNamed(wrapper, 'Pimpinan').trigger('click')
    expect(wrapper.text()).not.toContain('Dewi')
  })

  it('has nothing to press for leaders alone', async () => {
    serve([])
    const wrapper = await people([PRINCIPAL])
    expect(wrapper.find('button').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Ketuk')
    expect(wrapper.text()).not.toContain('akan ditulis di sini')
  })

  it('never shows invented people while it loads or after a failure', async () => {
    const get = vi
      .spyOn(landingApi, 'getEmployeeMessages')
      .mockRejectedValue(new Error('down'))
    const wrapper = mountWithQueries(LandingPeopleSection, { leadership: [] })
    expect(wrapper.text()).toContain('Memuat')
    expect(wrapper.text()).not.toContain('Contoh')
    await flushPromises()
    expect(wrapper.text()).toContain('belum bisa dimuat')
    expect(wrapper.text()).not.toContain('Contoh')
    get.mockResolvedValue([message('Citra', 'EDUCATOR')])
    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('Citra')
  })

  it('keeps the leaders when the messages fail', async () => {
    vi.spyOn(landingApi, 'getEmployeeMessages').mockRejectedValue(new Error())
    const wrapper = await people([PRINCIPAL])
    expect(wrapper.text()).toContain('Budi')
    expect(wrapper.text()).toContain('belum bisa dimuat')
  })
})
