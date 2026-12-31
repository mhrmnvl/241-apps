fn non_empty_trimmed(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|part| !part.is_empty())
}

pub fn classroom_display_name(
    code: Option<&str>,
    alias: Option<&str>,
    grade_name: Option<&str>,
) -> String {
    let code = non_empty_trimmed(code);
    let alias = non_empty_trimmed(alias)
        .filter(|alias| code.is_none_or(|code| !code.eq_ignore_ascii_case(alias)));
    let grade = non_empty_trimmed(grade_name);

    match (code, alias, grade) {
        (Some(code), Some(alias), _) => format!("{code} ({alias})"),
        (Some(code), None, _) => code.to_owned(),
        (None, Some(alias), Some(grade)) => format!("{grade} {alias}"),
        (None, None, Some(grade)) => grade.to_owned(),
        (None, Some(alias), None) => alias.to_owned(),
        (None, None, None) => String::new(),
    }
}
