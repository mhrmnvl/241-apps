import { describe, expect, it } from 'vitest'
import { useAddressSubform } from './useAddressSubform'

describe('useAddressSubform', () => {
  it('passes validation when all address fields are blank', () => {
    const { hasAddress, validateAddress } = useAddressSubform()

    expect(hasAddress.value).toBe(false)
    expect(validateAddress()).toBe(true)
  })

  it('fails validation when rt, rw, or postalCode are missing on a filled address', () => {
    const { address, hasAddress, validateAddress } = useAddressSubform()
    address.value.street = 'Jl. Merdeka No. 1'
    address.value.village = 'Sukamaju'
    address.value.district = 'Cibeunying'
    address.value.city = 'Bandung'
    address.value.province = 'Jawa Barat'

    expect(hasAddress.value).toBe(true)
    expect(validateAddress()).toBe(false)
  })

  it('marks hasAddress true when a non-street address field is filled', () => {
    const { address, hasAddress, validateAddress } = useAddressSubform()
    address.value.province = 'Jawa Barat'

    expect(hasAddress.value).toBe(true)
    expect(validateAddress()).toBe(false)
  })

  it('passes validation when all 8 required Rust PersonAddressInput fields are filled', () => {
    const { address, hasAddress, validateAddress } = useAddressSubform()
    address.value.street = 'Jl. Merdeka No. 1'
    address.value.rt = '01'
    address.value.rw = '02'
    address.value.village = 'Sukamaju'
    address.value.district = 'Cibeunying'
    address.value.city = 'Bandung'
    address.value.province = 'Jawa Barat'
    address.value.postalCode = '40123'

    expect(hasAddress.value).toBe(true)
    expect(validateAddress()).toBe(true)
  })
})
