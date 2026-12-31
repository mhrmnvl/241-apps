// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { Select } from '@mts241alikhlash/ui/select'
import {
  mediaApi,
  MediaLibraryDialog,
  type MediaSelection,
} from '@/features/media'
import {
  button,
  FILE_ID,
  filled,
  lastSaved,
  openSettings,
  plain,
  press,
  selectedTabs,
  wrapper,
} from '../test/settingsPage'
import ProfileNeedsList from '../components/ProfileNeedsList.vue'

const toast = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }))
vi.mock('vue-sonner', () => ({ toast }))

async function pickFile(selection: Partial<MediaSelection>) {
  wrapper.getComponent(MediaLibraryDialog).vm.$emit('select', {
    fileId: FILE_ID,
    originalName: 'tata-tertib.pdf',
    mimeType: 'application/pdf',
    publicUrl: '',
    previewUrl: '',
    altText: '',
    ...selection,
  })
  await flushPromises()
}

describe('structure and downloads in the school profile', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    toast.error.mockClear()
  })
  afterEach(() => wrapper.unmount())

  it('keeps both lists when another part is saved', async () => {
    vi.spyOn(mediaApi, 'listLibrary').mockResolvedValue([])
    const save = await openSettings(filled)
    await wrapper.get('input[name="hero.headline"]').setValue('Judul baru')
    await press('Simpan draf')
    expect(save.mock.calls[0]?.[0].structure).toEqual(filled.structure)
    expect(save.mock.calls[0]?.[0].downloads).toEqual(filled.downloads)
  })

  it('adds, moves and saves roles and needs', async () => {
    const save = await openSettings(plain)
    expect(button('Tambah urusan').attributes('disabled')).toBeDefined()
    await press('Tambah jabatan')
    await press('Tambah jabatan')
    await press('Tambah urusan')
    const texts = { name: 'Nama', duty: 'Tugas' }
    for (const index of [0, 1]) {
      for (const [field, text] of Object.entries(texts)) {
        const name = `structure.roles[${index}].${field}`
        await wrapper.get(`[name="${name}"]`).setValue(`${text} ${index}`)
      }
    }
    await wrapper.get('[name="structure.needs[0].label"]').setValue('Rapor')
    await press('Simpan draf')
    expect(save).not.toHaveBeenCalled()
    expect(selectedTabs()).toEqual(['Profil', 'Struktur Terisi'])
    expect(wrapper.text()).toContain('Pilih jabatan yang menangani.')

    await press('Naikkan jabatan 2')
    const handler = wrapper
      .getComponent(ProfileNeedsList)
      .findAllComponents(Select)
      .at(-1)
    const [first] = wrapper.getComponent(ProfileNeedsList).props('roles')
    handler?.vm.$emit('update:modelValue', first?.id)
    await flushPromises()
    await press('Simpan draf')
    expect(save.mock.calls[0]?.[0].structure).toMatchObject({
      roles: [
        { name: 'Nama 1', duty: 'Tugas 1', level: 3 },
        { name: 'Nama 0', duty: 'Tugas 0', level: 1 },
      ],
      needs: [{ label: 'Rapor', roleId: first?.id }],
    })
  })

  it('refuses to delete a role that still has needs, and names them', async () => {
    vi.spyOn(mediaApi, 'listLibrary').mockResolvedValue([])
    const save = await openSettings(filled)
    await press('Hapus jabatan 2')
    expect(wrapper.text()).toContain('masih menangani: Surat')
    const needSelect = wrapper
      .getComponent(ProfileNeedsList)
      .findAllComponents(Select)
      .at(-1)
    needSelect?.vm.$emit('update:modelValue', 'head')
    await flushPromises()
    expect(wrapper.text()).not.toContain('masih menangani')
    await press('Hapus jabatan 2')
    await press('Simpan draf')
    expect(save.mock.calls[0]?.[0].structure).toEqual({
      roles: [filled.structure?.roles?.[0]],
      needs: [{ label: 'Surat', roleId: 'head' }],
    })
  })

  it('fills the example at once when empty and asks before replacing', async () => {
    const save = await openSettings(plain)
    await press('Isi contoh', 'structure')
    expect(wrapper.text()).toContain('Jabatan (7 dari maks. 12)')
    await press('Hapus urusan 1')
    expect(wrapper.text()).toContain('Urusan (7 dari maks. 12)')

    await press('Isi contoh', 'structure')
    const dialog = document.body.querySelector('[role="alertdialog"]')
    expect(dialog?.textContent).toContain('7 jabatan dan 7 urusan')
    expect(wrapper.text()).toContain('Urusan (7 dari maks. 12)')
    const confirm = [...(dialog?.querySelectorAll('button') ?? [])].find(
      (el) => el.textContent?.trim() === 'Ganti dengan contoh',
    )
    confirm?.click()
    await flushPromises()
    expect(wrapper.text()).toContain('Urusan (8 dari maks. 12)')
    expect(save).not.toHaveBeenCalled()
  })

  it('asks for the file of an example download before saving', async () => {
    const save = await openSettings(plain, ['files.create'])
    await press('Isi contoh', 'downloads')
    expect(wrapper.text()).toContain('Belum ada berkas.')
    await press('Hapus unduhan 3')
    await press('Hapus unduhan 2')
    await press('Simpan draf')
    expect(save).not.toHaveBeenCalled()
    expect(selectedTabs()).toEqual(['Layanan', 'Unduhan Terisi'])
    expect(wrapper.text()).toContain('Pilih berkas PDF dulu.')

    await press('Pilih berkas unduhan 1')
    await pickFile({ mimeType: 'image/png' })
    expect(toast.error).toHaveBeenLastCalledWith(
      'Unduhan harus berupa berkas PDF. Pilih berkas lain.',
    )
    expect(wrapper.text()).toContain('Belum ada berkas.')
    await pickFile({})
    expect(wrapper.text()).toContain('tata-tertib.pdf')
    expect(wrapper.text()).not.toContain('Pilih berkas PDF dulu.')
    await press('Simpan draf')
    expect(save.mock.calls[0]?.[0].downloads).toEqual([
      {
        title: 'Kalender pendidikan',
        description: 'Hari belajar, ujian, dan libur.',
        fileId: FILE_ID,
      },
    ])
  })

  it('shows the name of a saved file from the library', async () => {
    vi.spyOn(mediaApi, 'listLibrary').mockResolvedValue([
      {
        id: FILE_ID,
        filename: `${FILE_ID}.pdf`,
        originalName: 'tata-tertib.pdf',
        mimeType: 'application/pdf',
        sizeBytes: 10,
        createdAt: '2026-12-30T00:00:00Z',
        previewUrl: '',
        publicUrl: '',
      },
    ])
    await openSettings(filled, ['portal-posts.read'])
    expect(wrapper.text()).toContain('tata-tertib.pdf')
    expect(wrapper.text()).toContain('tidak punya izin mengunggah berkas')
  })

  it('says when the user may neither read nor upload files', async () => {
    const list = vi.spyOn(mediaApi, 'listLibrary')
    await openSettings(filled)
    expect(list).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain(
      'tidak punya izin membuka pustaka media atau mengunggah berkas',
    )
    const pick = button('Ganti berkas unduhan 1')
    expect(pick.attributes('disabled')).toBeDefined()
  })

  it('fills, corrects and saves the four lists of school life', async () => {
    const save = await openSettings(plain)
    await press('Isi contoh', 'dayActivities')
    await press('Isi contoh', 'letters')
    await press('Tambah pilihan', 'graduates')
    await wrapper
      .get('[name="graduates[0].name"]')
      .setValue('Pendidikan lanjutan')
    await wrapper.get('[name="graduates[0].interest"]').setValue('Sains')
    await wrapper
      .get('[name="graduates[0].text"]')
      .setValue('Pelajari sains lebih lanjut.')
    await wrapper
      .get('[name="graduates[0].schools"]')
      .setValue(' SMA Contoh \n\n MA Contoh ')
    await wrapper.get('[name="letters[0].needs"]').setValue(' Nama \n\n Kelas')
    await wrapper.get('[name="dayActivities[0].startTime"]').setValue('04:00')
    await press('Simpan draf')
    expect(save).not.toHaveBeenCalled()
    expect(selectedTabs()).toEqual(['Kegiatan', 'Sehari di madrasah Terisi'])
    expect(wrapper.text()).toContain('Jam harus antara 05:00 dan 21:00.')

    await wrapper.get('[name="dayActivities[0].startTime"]').setValue('05:10')
    await press('Simpan draf')
    const saved = lastSaved(save)
    expect(saved?.graduates).toEqual([
      {
        name: 'Pendidikan lanjutan',
        interest: 'Sains',
        text: 'Pelajari sains lebih lanjut.',
        schools: ['SMA Contoh', 'MA Contoh'],
      },
    ])
    expect(saved?.dayActivities?.[0]?.startTime).toBe('05:10')
    expect(saved?.letters?.[0]?.needs).toEqual(['Nama', 'Kelas'])
  })

  it('shows which parts are empty and hides moving where time decides', async () => {
    await openSettings(plain)
    const label = () =>
      wrapper
        .findAll('[role="tab"]')
        .map((tab) => tab.text())
        .find((text) => text.startsWith('Sehari'))
    expect(label()).toBe('Sehari di madrasah Kosong')
    await press('Tambah kegiatan', 'dayActivities')
    expect(label()).toBe('Sehari di madrasah Terisi')
    expect(() => button('Naikkan kegiatan 1')).toThrow('no button')
    expect(button('Hapus kegiatan 1').exists()).toBe(true)
  })
})
