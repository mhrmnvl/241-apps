import { computed, type ComputedRef, watch } from 'vue'
import { settingsService } from '@/features/correspondence/settings/services/settingsService'
import type {
  CorrespondenceSetting,
  CorrespondenceSigner,
} from '@/features/correspondence/settings/types'
import { useAuthenticatedAsset } from '@mts241alikhlash/web-shared/composables/useAuthenticatedAsset'
import { outgoingService } from '../services/outgoingService'
import type {
  LetterPrintAssetUrls,
  LetterPrintLetterhead,
  LetterPrintSigner,
  OutgoingLetter,
  SnapshotAssetSlot,
} from '../types'

export function resolvePrintLetterhead(
  letter: OutgoingLetter | undefined,
  setting: CorrespondenceSetting | undefined,
  isFrozen: boolean,
): LetterPrintLetterhead {
  const source = isFrozen ? letter?.letterheadSnapshot : setting
  return {
    arabicInstitutionName:
      source?.arabicInstitutionName ??
      'المدرسة الثانوية برساتوان إسلام ٢٤١ الإخلاص',
    institutionTitle:
      source?.institutionTitle ?? 'MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH',
    addressLines: source?.addressLines ?? '',
    phone: source?.phone ?? null,
    email: source?.email ?? null,
    accreditationBar: source?.accreditationBar ?? null,
    closingMottoArabic: source?.closingMottoArabic ?? null,
  }
}

export function resolvePrintSigner(
  letter: OutgoingLetter | undefined,
  liveSigner: CorrespondenceSigner | null,
  isFrozen: boolean,
): LetterPrintSigner | null {
  if (isFrozen && letter?.signerSnapshot) {
    return letter.signerSnapshot
  }
  return liveSigner
}

export interface SnapshotAssetSource {
  mode: 'editor' | 'print'
  letter: ComputedRef<OutgoingLetter | undefined>
  setting: ComputedRef<CorrespondenceSetting | undefined>
  liveSigner: ComputedRef<CorrespondenceSigner | null>
  isFrozen: ComputedRef<boolean>
}

function readSlotKey(
  slot: SnapshotAssetSlot,
  source: SnapshotAssetSource,
): string | null | undefined {
  const letter = source.letter.value
  const frozen = source.isFrozen.value
  if (slot === 'signature') {
    return frozen
      ? letter?.signerSnapshot?.signatureStorageKey
      : source.liveSigner.value?.signatureStorageKey
  }
  const snap = letter?.letterheadSnapshot
  const setting = source.setting.value
  if (slot === 'logo') {
    return frozen ? snap?.logoStorageKey : setting?.logoStorageKey
  }
  if (slot === 'stamp') {
    return frozen ? snap?.stampStorageKey : setting?.stampStorageKey
  }
  return frozen ? snap?.basmalahStorageKey : setting?.basmalahStorageKey
}

function isPrintSlotEnabled(
  slot: SnapshotAssetSlot,
  letter: OutgoingLetter | undefined,
): boolean {
  if (!letter) return false
  if (slot === 'stamp') return letter.useDigitalStamp
  if (slot === 'basmalah') return letter.showBasmalah
  if (slot === 'signature') return letter.useDigitalSignature
  return true
}

function fetchSlotBlob(
  slot: SnapshotAssetSlot,
  source: SnapshotAssetSource,
): Promise<Blob | null> {
  const letter = source.letter.value
  const hasKey = Boolean(readSlotKey(slot, source))
  if (source.mode === 'print') {
    if (!letter || !isPrintSlotEnabled(slot, letter)) {
      return Promise.resolve(null)
    }
    return outgoingService.downloadSnapshotAssetOrNull(letter.id, slot, hasKey)
  }
  if (letter && source.isFrozen.value) {
    return outgoingService.downloadSnapshotAssetOrNull(letter.id, slot, hasKey)
  }
  if (slot === 'signature') {
    const signer = source.liveSigner.value
    if (!signer?.signatureStorageKey) return Promise.resolve(null)
    return settingsService.downloadSignatureOrNull(signer.id, true)
  }
  return settingsService.downloadAssetOrNull(slot, hasKey)
}

export function useLetterSnapshotAssets(source: SnapshotAssetSource) {
  function bindSlot(slot: SnapshotAssetSlot) {
    const asset = useAuthenticatedAsset(() => fetchSlotBlob(slot, source), {
      immediate: false,
    })

    watch(
      () => [
        source.isFrozen.value,
        source.letter.value?.id,
        source.letter.value?.status,
        source.mode === 'print'
          ? isPrintSlotEnabled(slot, source.letter.value)
          : true,
        readSlotKey(slot, source),
        slot === 'signature' ? source.liveSigner.value?.id : undefined,
      ],
      ([, , , enabled, key]) => {
        if (enabled && Boolean(key)) {
          void asset.reload()
          return
        }
        asset.clear()
      },
      { immediate: true },
    )

    return asset
  }

  const logo = bindSlot('logo')
  const stamp = bindSlot('stamp')
  const basmalah = bindSlot('basmalah')
  const signature = bindSlot('signature')

  const failedAssets = computed(() =>
    [logo, stamp, basmalah, signature].filter((asset) => asset.error.value),
  )

  return {
    assetUrls: computed<LetterPrintAssetUrls>(() => ({
      logoUrl: logo.objectUrl.value,
      stampUrl: stamp.objectUrl.value,
      basmalahUrl: basmalah.objectUrl.value,
      signatureUrl: signature.objectUrl.value,
    })),
    failedAssets,
  }
}
