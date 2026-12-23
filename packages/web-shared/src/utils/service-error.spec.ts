import { describe, expect, it } from 'vitest'
import {
  isOutageMessage,
  isServiceUnavailable,
  serviceUnavailableMessage,
} from './service-error'

const withStatus = (status: number) => ({ response: { status } })

describe('isServiceUnavailable', () => {
  it('is true when the origin never answered', () => {
    expect(isServiceUnavailable({ code: 'ERR_NETWORK' })).toBe(true)
    expect(isServiceUnavailable({ message: 'Network Error' })).toBe(true)
  })

  it.each([502, 503, 504])('is true for a %i', (status) => {
    expect(isServiceUnavailable(withStatus(status))).toBe(true)
  })

  it.each([403, 404, 409, 500])('is false for a %i', (status) => {
    expect(isServiceUnavailable(withStatus(status))).toBe(false)
  })

  it('is false for a resolved response and for nothing at all', () => {
    expect(isServiceUnavailable(undefined)).toBe(false)
    expect(isServiceUnavailable(null)).toBe(false)
    expect(isServiceUnavailable({})).toBe(false)
  })
})

describe('serviceUnavailableMessage', () => {
  it('names an outage, a timeout and a lost connection apart', () => {
    expect(serviceUnavailableMessage(withStatus(502))).toBe(
      'Salah satu layanan sedang tidak berjalan, jadi data ini belum bisa ditampilkan.',
    )
    expect(serviceUnavailableMessage(withStatus(504))).toBe(
      'Server terlalu lama merespons. Silakan coba lagi.',
    )
    expect(serviceUnavailableMessage({ code: 'ERR_NETWORK' })).toContain(
      'koneksi internet',
    )
  })

  it('gives messages that isOutageMessage recognises', () => {
    for (const err of [
      withStatus(503),
      withStatus(504),
      { code: 'ERR_NETWORK' },
    ]) {
      expect(isOutageMessage(serviceUnavailableMessage(err))).toBe(true)
    }
    expect(isOutageMessage('Data siswa tidak ditemukan.')).toBe(false)
    expect(isOutageMessage('')).toBe(false)
  })
})
