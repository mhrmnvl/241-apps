use chrono::{Datelike, NaiveDate};

pub const HIJRI_MONTHS: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabiul Awal",
    "Rabiul Akhir",
    "Jumadil Awal",
    "Jumadil Akhir",
    "Rajab",
    "Sya'ban",
    "Ramadhan",
    "Syawal",
    "Dzulqa'dah",
    "Dzulhijjah",
];

const START_HIJRI_YEAR: i32 = 1420;
const START_GREGORIAN_CE_DAYS: i32 = 729_861;

const YEAR_MONTH_MASKS: [u16; 61] = [
    0xbd2, 0xbc4, 0xb89, 0xa95, 0x52d, 0x5ad, 0xb6a, 0x6d4, 0xdc9, 0xd92, 0xaa6, 0x956, 0x2ae,
    0x56d, 0x36a, 0xb55, 0xaaa, 0x94d, 0x49d, 0x95d, 0x2ba, 0x5b5, 0x5aa, 0xd55, 0xa9a, 0x92e,
    0x26e, 0x55d, 0xada, 0x6d4, 0x6a5, 0xb27, 0xa4d, 0x4ad, 0x56d, 0xb5a, 0x754, 0xf49, 0xe92,
    0xd26, 0xa56, 0x356, 0x6b5, 0xbaa, 0xb92, 0xb25, 0x68b, 0xa9b, 0x55a, 0xada, 0x5b4, 0xda9,
    0xb52, 0xa9a, 0x536, 0x276, 0x575, 0xaf2, 0x6d4, 0x6a9, 0x555,
];

fn month_length(mask: u16, month_idx: usize) -> i32 {
    if (mask >> month_idx) & 1 == 1 { 30 } else { 29 }
}

fn resolve_month_day(mask: u16, mut offset: i32) -> Option<(usize, i32)> {
    for month_idx in 0..12 {
        let days = month_length(mask, month_idx);
        if offset < days {
            return Some((month_idx, offset + 1));
        }
        offset -= days;
    }
    None
}

pub fn format_hijri_date(date: NaiveDate) -> Option<String> {
    let mut offset = date.num_days_from_ce() - START_GREGORIAN_CE_DAYS;
    if offset < 0 {
        return None;
    }
    for (year_idx, &mask) in YEAR_MONTH_MASKS.iter().enumerate() {
        let year_days: i32 = (0..12).map(|m| month_length(mask, m)).sum();
        if offset < year_days {
            let (month_idx, day) = resolve_month_day(mask, offset)?;
            let year = START_HIJRI_YEAR + i32::try_from(year_idx).ok()?;
            let month_name = *HIJRI_MONTHS.get(month_idx)?;
            return Some(format!("{day} {month_name} {year} H"));
        }
        offset -= year_days;
    }
    None
}
