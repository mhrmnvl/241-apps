// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Select } from '@mts241alikhlash/ui/select'
import { ServiceRequestError } from '@/shared/api/clients'
import ProfileSelectField from '../components/ProfileSelectField.vue'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'
import {
  button,
  lastSaved,
  openSettings,
  plain,
  press,
  profileOf,
  selectedTabs,
  wrapper,
} from '../test/settingsPage'

const toast = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }))
vi.mock('vue-sonner', () => ({ toast }))

const HEADLINE = 'input[name="hero.headline"]'
const changed = () =>
  new ServiceRequestError(409, { message: '' }, 'PROFILE_CHANGED')

function headline() {
  return wrapper.get<HTMLInputElement>(HEADLINE).element.value
}

function newestOf(text: string) {
  return {
    ...profileOf(plain),
    draft: { ...plain, hero: { ...plain.hero, headline: text } },
    hasUnpublishedChanges: true,
    draftUpdatedAt: '2026-12-30T02:00:00Z',
  }
}

async function confirm(name: string) {
  const buttons = document.body.querySelectorAll<HTMLButtonElement>(
    '[role="alertdialog"] button',
  )
  ;[...buttons].find((el) => el.textContent?.trim() === name)?.click()
  await flushPromises()
}

beforeEach(() => vi.restoreAllMocks())
afterEach(() => wrapper.unmount())

describe('the other parts of the site in the school profile', () => {
  it('fills and saves every part, with the pages as tabs', async () => {
    const save = await openSettings(plain)
    for (const part of [
      'facilities',
      'visit',
      'pillars',
      'supportWays',
      'safetyGuides',
    ] as const) {
      await press('Isi contoh', part)
    }
    await wrapper
      .get('[name="video.address"]')
      .setValue('https://youtu.be/dQw4w9WgXcQ')
    await wrapper.get('[name="video.title"]').setValue('Tur')
    const monday = wrapper.findAllComponents(Checkbox)[0]
    monday?.vm.$emit('update:modelValue', false)
    await wrapper.get('[name="safetyGuides.parent"]').setValue('')
    await press('Simpan draf')

    const saved = lastSaved(save)
    expect(saved?.facilities?.map(({ building }) => building)).toEqual([
      'MOSQUE',
      'CLASSROOMS',
      'LABORATORY',
      'CLINIC',
      'LIBRARY',
      'OFFICE',
      'FIELD',
      'CANTEEN',
    ])
    expect(saved?.video).toEqual({ videoId: 'dQw4w9WgXcQ', title: 'Tur' })
    expect(saved?.visit).toEqual({
      days: [2, 3, 4, 5, 6],
      times: ['08:00', '09:30', '13:00'],
      maxPeople: 40,
    })
    expect(saved?.pillars).toHaveLength(3)
    expect(saved?.supportWays).toHaveLength(4)
    expect(saved?.safetyGuides?.victim).toHaveLength(4)
    expect(saved?.safetyGuides?.parent).toEqual([])
  })

  it('saves nothing for the parts that stay empty', async () => {
    const save = await openSettings(plain)
    await press('Isi contoh', 'visit')
    await press('Kosongkan', 'visit')
    await press('Simpan draf')
    const saved = lastSaved(save)
    expect(saved?.video).toBeNull()
    expect(saved?.visit).toBeNull()
    expect(saved?.pillars).toEqual([])
  })

  it('opens the part that has the mistake', async () => {
    const save = await openSettings(plain)
    await press('Tambah tempat', 'facilities')
    await press('Tambah tempat', 'facilities')
    const second = wrapper
      .findAllComponents(ProfileSelectField)
      .filter((field) => field.props('name').startsWith('facilities'))
      .at(-1)
      ?.getComponent(Select)
    for (const index of [0, 1]) {
      for (const field of ['name', 'text']) {
        const name = `facilities[${index}].${field}`
        await wrapper.get(`[name="${name}"]`).setValue('Isi')
      }
    }
    await press('Simpan draf')
    expect(selectedTabs()).toEqual(['Profil', 'Fasilitas Terisi'])
    expect(wrapper.text()).toContain('Bangunan ini sudah dipakai.')
    second?.vm.$emit('update:modelValue', 'CLINIC')
    await flushPromises()
    await press('Isi contoh', 'pillars')
    await press('Hapus gerbang 3', 'pillars')
    await press('Simpan draf')
    expect(selectedTabs()).toEqual(['Beranda', 'Tiga gerbang Terisi'])
    expect(wrapper.text()).toContain('Isi tepat tiga gerbang')
    expect(save).not.toHaveBeenCalled()
  })
})

describe('uniforms in the school profile', () => {
  it('chooses one outfit a day and leaves the other days out', async () => {
    const save = await openSettings({
      ...plain,
      uniforms: [{ dayOfWeek: 1, outfit: 'BLAZER' }],
    })
    const days = wrapper
      .findAllComponents(ProfileSelectField)
      .filter((field) => field.props('name').startsWith('uniforms'))
    expect(days.map((field) => field.props('label')).at(-1)).toBe('Minggu')
    expect(days[1]?.text()).toContain('Belum diatur')
    expect(days[1]?.props('options')).toEqual([
      { value: 'NONE', label: 'Belum diatur' },
      { value: 'WHITE_BROWN', label: 'Putih dan cokelat' },
      { value: 'BLUE_GOLD', label: 'Biru dan emas' },
      { value: 'LOGO_BATIK', label: 'Batik logo' },
      { value: 'SCOUT', label: 'Pramuka' },
      { value: 'SPORTS', label: 'Olahraga' },
      { value: 'BLAZER', label: 'Jas' },
    ])
    const choose = async (index: number, outfit: string) => {
      days[index]?.getComponent(Select).vm.$emit('update:modelValue', outfit)
      await flushPromises()
    }
    await choose(0, 'NONE')
    await choose(4, 'LOGO_BATIK')
    await press('Simpan draf')
    expect(lastSaved(save)?.uniforms).toEqual([
      { dayOfWeek: 5, outfit: 'LOGO_BATIK' },
    ])
  })
})

describe('two people in the school profile', () => {
  it('keeps what was typed and offers the newest version', async () => {
    const save = await openSettings(plain)
    save.mockRejectedValueOnce(changed())
    await wrapper.get(HEADLINE).setValue('Ketikan saya')
    await press('Simpan draf')
    expect(save.mock.calls[0]?.[1]).toMatchObject({ draftUpdatedAt: null })
    expect(headline()).toBe('Ketikan saya')
    expect(wrapper.text()).toContain('Profil ini sudah diubah orang lain')

    const get = vi.mocked(schoolProfileAdminApi.getProfile)
    get.mockResolvedValue(newestOf('Punya rekan'))
    await press('Muat versi terbaru')
    expect(headline()).toBe('Ketikan saya')
    await confirm('Muat dan ganti')
    expect(headline()).toBe('Punya rekan')
    expect(wrapper.text()).not.toContain('sudah diubah orang lain')

    await press('Simpan draf')
    expect(save.mock.calls[1]?.[1]).toMatchObject({
      draftUpdatedAt: '2026-12-30T02:00:00Z',
    })
  })

  it('shows the newest draft instead of publishing an unseen one', async () => {
    await openSettings(plain, [], newestOf('Yang saya lihat'))
    const publish = vi
      .spyOn(schoolProfileAdminApi, 'publish')
      .mockRejectedValue(changed())
    vi.mocked(schoolProfileAdminApi.getProfile).mockResolvedValue({
      ...newestOf('Yang baru'),
      draftUpdatedAt: '2026-12-30T03:00:00Z',
    })
    await press('Terbitkan')
    document.body
      .querySelector('[data-test="confirm-profile-action"]')
      ?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
    expect(publish.mock.calls[0]?.[0]).toMatchObject({
      draftUpdatedAt: '2026-12-30T02:00:00Z',
    })
    expect(headline()).toBe('Yang baru')
    expect(button('Terbitkan').attributes('disabled')).toBeUndefined()
  })
})
