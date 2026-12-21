import { describe, expect, it } from 'vitest'
import {
  makePackFilename,
  parseImportedPackJson,
  serializeQuestionPack,
} from '../json-codec'
import { createSeedPacks } from '../seed-packs'

describe('question pack json codec', () => {
  it('round-trips a valid pack and generates safe .241quiz.json filename', () => {
    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (!pack) return
    const raw = serializeQuestionPack(pack)
    const parsed = parseImportedPackJson(raw, new Set())
    expect(parsed.ok).toBe(true)
    if (parsed.ok) {
      expect(parsed.pack.questions).toHaveLength(pack.questions.length)
    }
    expect(makePackFilename('IPA Kelas 7: Klasifikasi!')).toBe(
      'ipa-kelas-7-klasifikasi.241quiz.json',
    )
  })

  it('regenerates pack and question IDs when imported pack ID already exists', () => {
    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (!pack) return
    const parsed = parseImportedPackJson(
      serializeQuestionPack(pack),
      new Set([pack.id]),
    )
    expect(parsed.ok).toBe(true)
    if (parsed.ok) {
      expect(parsed.pack.id).not.toBe(pack.id)
      expect(parsed.pack.questions[0]?.id).not.toBe(pack.questions[0]?.id)
    }
  })

  it('rejects unsupported or missing schemaVersion, non-data imageDataUrl, and malformed JSON with Indonesian errors', () => {
    const badVersion = parseImportedPackJson(
      JSON.stringify({ schemaVersion: 2 }),
      new Set(),
    )
    expect(badVersion.ok).toBe(false)
    if (!badVersion.ok) expect(badVersion.error).toMatch(/versi|format/i)

    const stringVersion = parseImportedPackJson(
      JSON.stringify({ schemaVersion: '2' }),
      new Set(),
    )
    expect(stringVersion.ok).toBe(false)
    if (!stringVersion.ok) {
      expect(stringVersion.error).not.toMatch(/Invalid input/i)
      expect(stringVersion.error).toMatch(/versi/i)
    }

    const emptyObj = parseImportedPackJson(JSON.stringify({}), new Set())
    expect(emptyObj.ok).toBe(false)
    if (!emptyObj.ok) {
      expect(emptyObj.error).not.toMatch(/Invalid input/i)
      expect(emptyObj.error).toMatch(/versi/i)
    }

    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (pack) {
      const externalImg = structuredClone(pack)
      if (externalImg.questions[0]) {
        externalImg.questions[0].imageDataUrl = 'https://evil.example/track.png'
      }
      const resExternal = parseImportedPackJson(
        JSON.stringify(externalImg),
        new Set(),
      )
      expect(resExternal.ok).toBe(false)

      const svgImg = structuredClone(pack)
      if (svgImg.questions[0]) {
        svgImg.questions[0].imageDataUrl =
          'data:image/svg+xml;base64,PHN2Zz48L3N2Zz4='
      }
      const resSvg = parseImportedPackJson(JSON.stringify(svgImg), new Set())
      expect(resSvg.ok).toBe(false)
    }

    const badJson = parseImportedPackJson('{broken', new Set())
    expect(badJson.ok).toBe(false)
    if (!badJson.ok) expect(badJson.error).toMatch(/JSON/i)
  })
})
