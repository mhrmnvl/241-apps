import { describe, expect, it } from 'vitest'
import {
  markerLabel,
  markerVariant,
  packageStatusLabel,
  statusVariant,
} from './labels'

describe('package labels', () => {
  it('names the five statuses in Indonesian', () => {
    expect(packageStatusLabel('DRAFT')).toBe('Draf')
    expect(packageStatusLabel('SUBMITTED')).toBe('Menunggu tinjauan')
    expect(packageStatusLabel('RETURNED')).toBe('Dikembalikan')
    expect(packageStatusLabel('APPROVED')).toBe('Disetujui')
    expect(packageStatusLabel('LOCKED')).toBe('Terjadwal')
  })

  it('names the question markers', () => {
    expect(markerLabel('NEW')).toBe('Baru')
    expect(markerLabel('CHANGED')).toBe('Diubah')
    expect(markerLabel('COPIED')).toBe('Salinan')
  })

  it('badges every status the same way in the list and on the page', () => {
    expect(statusVariant('DRAFT')).toBe('secondary')
    expect(statusVariant('SUBMITTED')).toBe('warning')
    expect(statusVariant('APPROVED')).toBe('success')
    expect(statusVariant('LOCKED')).toBe('info')
    expect(statusVariant('RETURNED')).toBe('destructive')
  })

  it('sets a new or changed question apart from a copied one, and never shows a change as an error', () => {
    expect(markerVariant('NEW')).toBe('default')
    expect(markerVariant('CHANGED')).toBe('default')
    expect(markerVariant('COPIED')).toBe('outline')
  })
})
