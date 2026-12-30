import type { Club } from '../data/sampleActivities'

export type ClubPicture =
  | 'camera'
  | 'drum'
  | 'target'
  | 'ball'
  | 'book'
  | 'pen'
  | 'voice'
  | 'flag'
  | 'robot'
  | 'star'

const PICTURE_WORDS: [ClubPicture, RegExp][] = [
  ['camera', /jurnalis|foto|film|video|multimedia/i],
  ['drum', /hadroh|marawis|nasyid|rebana|musik|angklung/i],
  ['target', /panah/i],
  ['ball', /futsal|voli|basket|bola/i],
  ['book', /tahfi|tilawah|qiro|qur.?an|baca/i],
  ['pen', /kaligrafi|menulis|gambar|desain/i],
  ['voice', /bahasa|english|\barab|nahwu|shorof|pidato|debat/i],
  ['flag', /pramuka|pecinta alam|kemah/i],
  ['robot', /robot|komputer|program/i],
]

export function clubPicture({ name, description }: Club): ClubPicture {
  for (const text of [name, description]) {
    const match = PICTURE_WORDS.find(([, words]) => words.test(text))
    if (match) return match[0]
  }
  return 'star'
}
