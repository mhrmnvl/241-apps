const DIGITS = '٠١٢٣٤٥٦٧٨٩'

export function arabicDigits(text: string): string {
  return text.replace(/\d/g, (digit) => DIGITS[Number(digit)] ?? digit)
}
