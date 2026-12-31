import type { LandingSectionKey } from '../../landing/types'
import type { LandingImagePurpose } from '../../shared/types'
import type { LandingRecord } from '../types'

export type LandingField =
  | {
      kind: 'text'
      name: string
      label: string
      max: number
      multiline?: boolean
      optional?: boolean
    }
  | {
      kind: 'lines'
      name: string
      label: string
      maxLines: number
      max: number
    }
  | { kind: 'tags'; name: string; label: string; maxItems: number; max: number }
  | {
      kind: 'image'
      name: string
      label: string
      purpose: LandingImagePurpose
      optional?: boolean
      builtIn?: string
    }
  | { kind: 'group'; name: string; label: string; fields: LandingField[] }
  | {
      kind: 'list'
      name: string
      label: string
      itemLabel: string
      itemNoun: string
      min: number
      max: number
      titleField: string
      fields: LandingField[]
      blank: () => LandingRecord
      itemCheck?: (
        item: LandingRecord,
        defaults: LandingRecord,
      ) => { path: string; message: string } | null
    }

export interface LandingSectionConfig {
  key: LandingSectionKey
  label: string
  hint: string
  fields: LandingField[]
}

export function textField(
  name: string,
  label: string,
  max: number,
  extra: { multiline?: boolean; optional?: boolean } = {},
): LandingField {
  return { kind: 'text', name, label, max, ...extra }
}

export function linesField(
  name: string,
  label: string,
  maxLines: number,
  max: number,
): LandingField {
  return { kind: 'lines', name, label, maxLines, max }
}

export function imageField(
  name: string,
  label: string,
  purpose: LandingImagePurpose,
  extra: { optional?: boolean; builtIn?: string } = {},
): LandingField {
  return { kind: 'image', name, label, purpose, ...extra }
}

export const CORE_LANDING_SECTIONS: LandingSectionConfig[] = [
  {
    key: 'hero',
    label: 'Bagian atas',
    hint: 'Judul, tombol, dan dua foto yang pertama dilihat pengunjung.',
    fields: [
      textField('eyebrow', 'Teks kecil di atas judul', 100),
      linesField('titleLines', 'Judul (satu baris per kolom)', 3, 60),
      textField('description', 'Deskripsi', 300, { multiline: true }),
      textField('registerLabel', 'Tombol pendaftaran', 40),
      textField('guideLabel', 'Tautan cara mendaftar', 40),
      textField('exploreLabel', 'Tautan mengenal sekolah', 80),
      linesField('photoNoteLines', 'Catatan di bawah foto', 3, 40),
      {
        kind: 'group',
        name: 'schoolPhoto',
        label: 'Foto besar',
        fields: [
          imageField('image', 'Foto', 'photo', { builtIn: '/hero/baiat.webp' }),
          textField('alt', 'Deskripsi foto (untuk pembaca layar)', 200),
          textField('caption', 'Keterangan foto', 120),
        ],
      },
      {
        kind: 'group',
        name: 'studyPhoto',
        label: 'Foto kecil',
        fields: [
          imageField('image', 'Foto', 'photo', {
            builtIn: '/hero/tahfidz.webp',
          }),
          textField('alt', 'Deskripsi foto (untuk pembaca layar)', 200),
          textField('title', 'Judul foto', 60),
          textField('tag', 'Label kecil', 40),
        ],
      },
    ],
  },
  {
    key: 'life',
    label: 'Mengenal sekolah',
    hint: 'Teks pengantar dan galeri foto kegiatan yang bisa digulir.',
    fields: [
      textField('label', 'Teks kecil di atas judul', 80),
      linesField('titleLines', 'Judul (satu baris per kolom)', 3, 40),
      textField('description', 'Deskripsi', 300, { multiline: true }),
      textField('footnote', 'Kalimat penutup', 100),
      textField('linkLabel', 'Label tautan jadwal', 40),
      {
        kind: 'list',
        name: 'photos',
        label: 'Foto kegiatan',
        itemLabel: 'Foto',
        itemNoun: 'foto',
        min: 1,
        max: 12,
        titleField: 'title',
        fields: [
          imageField('image', 'Foto', 'photo'),
          textField('alt', 'Deskripsi foto (untuk pembaca layar)', 200),
          textField('title', 'Judul', 60),
          textField('caption', 'Keterangan', 160, { multiline: true }),
        ],
        blank: () => ({ image: null, alt: '', title: '', caption: '' }),
      },
    ],
  },
  {
    key: 'info',
    label: 'Informasi PPDB',
    hint: 'Poster informasi pendaftaran, ukuran potret 1080 × 1920. Kosongkan daftar untuk menyembunyikan bagian ini.',
    fields: [
      textField('title', 'Judul', 80),
      textField('description', 'Deskripsi', 300, { multiline: true }),
      {
        kind: 'list',
        name: 'posters',
        label: 'Poster',
        itemLabel: 'Poster',
        itemNoun: 'poster',
        min: 0,
        max: 10,
        titleField: 'alt',
        fields: [
          imageField('image', 'Poster (potret 9:16)', 'poster'),
          textField('alt', 'Deskripsi poster (untuk pembaca layar)', 200),
          textField('caption', 'Keterangan (opsional)', 120, {
            optional: true,
          }),
        ],
        blank: () => ({ image: null, alt: '', caption: '' }),
      },
    ],
  },
]
