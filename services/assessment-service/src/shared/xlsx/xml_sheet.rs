use super::xml_text::{find_tag_start, read_attr};

#[derive(Debug, Clone)]
pub(crate) struct XmlElementSpan<'a> {
    pub start: usize,
    pub end: usize,
    pub attrs: &'a str,
    pub open_tag_prefix: String,
    pub inner_xml: &'a str,
    pub raw: &'a str,
}

#[derive(Debug, Clone)]
pub(crate) struct ParsedRow<'a> {
    pub span: XmlElementSpan<'a>,
    pub row_number: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct ParsedCell<'a> {
    pub span: XmlElementSpan<'a>,
    pub cell_ref: &'a str,
    pub col_num: u32,
}

fn col_to_number(col: &str) -> Option<u32> {
    if col.is_empty() || !col.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    let mut total: u32 = 0;
    for byte in col.bytes() {
        total = total
            .checked_mul(26)?
            .checked_add(u32::from(byte - b'A' + 1))?;
    }
    Some(total)
}

fn parse_cell_ref(cell_ref: &str) -> Option<(u32, u32)> {
    let split_idx = cell_ref.find(|ch: char| ch.is_ascii_digit())?;
    let col = col_to_number(&cell_ref[..split_idx])?;
    let row = cell_ref[split_idx..].parse::<u32>().ok()?;
    if row == 0 {
        return None;
    }
    Some((col, row))
}

fn scan_elements<'a>(xml: &'a str, tag_name: &str) -> Vec<XmlElementSpan<'a>> {
    let mut spans = Vec::new();
    let open_len = 1 + tag_name.len();
    let close_tag = format!("</{tag_name}>");
    let mut cursor = 0;

    while let Some(start) = find_tag_start(xml, tag_name, cursor) {
        let Some(gt_rel) = xml[start..].find('>') else {
            break;
        };
        let gt = start + gt_rel;
        let self_closing = gt > start && xml.as_bytes()[gt - 1] == b'/';
        let attrs_end = if self_closing { gt - 1 } else { gt };
        let attrs = &xml[start + open_len..attrs_end];

        if self_closing {
            let end = gt + 1;
            spans.push(XmlElementSpan {
                start,
                end,
                attrs,
                open_tag_prefix: format!("<{tag_name}{attrs}>"),
                inner_xml: "",
                raw: &xml[start..end],
            });
            cursor = end;
            continue;
        }

        let Some(close_rel) = xml[gt + 1..].find(&close_tag) else {
            break;
        };
        let close = gt + 1 + close_rel;
        let end = close + close_tag.len();
        spans.push(XmlElementSpan {
            start,
            end,
            attrs,
            open_tag_prefix: xml[start..=gt].to_owned(),
            inner_xml: &xml[gt + 1..close],
            raw: &xml[start..end],
        });
        cursor = end;
    }
    spans
}

pub(crate) fn find_rows(sheet_xml: &str) -> Vec<ParsedRow<'_>> {
    scan_elements(sheet_xml, "row")
        .into_iter()
        .filter_map(|span| {
            let row_number = read_attr(span.attrs, "r")?.parse::<u32>().ok()?;
            (row_number > 0).then_some(ParsedRow { span, row_number })
        })
        .collect()
}

pub(crate) fn parse_cells(row_body: &str) -> Vec<ParsedCell<'_>> {
    scan_elements(row_body, "c")
        .into_iter()
        .filter_map(|span| {
            let cell_ref = read_attr(span.attrs, "r")?;
            let (col_num, _) = parse_cell_ref(cell_ref)?;
            Some(ParsedCell {
                span,
                cell_ref,
                col_num,
            })
        })
        .collect()
}
