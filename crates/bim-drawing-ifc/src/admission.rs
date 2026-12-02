use crate::IfcLoadError;
pub(crate) fn error(code: &'static str, message: impl Into<String>) -> IfcLoadError {
    IfcLoadError {
        code,
        message: message.into(),
    }
}
pub(crate) fn check_step_envelope(bytes: &[u8]) -> Result<&[u8], IfcLoadError> {
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    let content = bytes.trim_ascii();
    let fail = || {
        error(
            "ifc.invalid_step",
            "Incomplete or malformed IFC STEP envelope",
        )
    };
    let mut masked = content.to_vec();
    let mut i = 0;
    while i < masked.len() {
        if content[i] == b'\'' {
            masked[i] = b' ';
            i += 1;
            let mut closed = false;
            while i < masked.len() {
                masked[i] = b' ';
                if content[i] == b'\'' {
                    i += 1;
                    if content.get(i) == Some(&b'\'') {
                        masked[i] = b' ';
                        i += 1;
                        continue;
                    }
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err(fail());
            }
        } else if content.get(i..i + 2) == Some(b"/*") {
            masked[i] = b' ';
            masked[i + 1] = b' ';
            i += 2;
            let mut closed = false;
            while i < masked.len() {
                if content.get(i..i + 2) == Some(b"*/") {
                    masked[i] = b' ';
                    masked[i + 1] = b' ';
                    i += 2;
                    closed = true;
                    break;
                }
                masked[i] = b' ';
                i += 1;
            }
            if !closed {
                return Err(fail());
            }
        } else {
            masked[i] = masked[i].to_ascii_uppercase();
            i += 1;
        }
    }
    let text = std::str::from_utf8(&masked).map_err(|_| fail())?;
    let trimmed = text.trim();
    if !trimmed.starts_with("ISO-10303-21;") || !trimmed.ends_with("END-ISO-10303-21;") {
        return Err(fail());
    }
    let header = text.find("HEADER;").ok_or_else(fail)?;
    let header_end = header + text[header..].find("ENDSEC;").ok_or_else(fail)?;
    let data = header_end + text[header_end..].find("DATA;").ok_or_else(fail)? + 5;
    let end = data + text[data..].find("ENDSEC;").ok_or_else(fail)?;
    let schema = header
        + text[header..header_end]
            .find("FILE_SCHEMA")
            .ok_or_else(fail)?;
    let schema_end = schema + text[schema..header_end].find(';').ok_or_else(fail)?;
    let schema_text = String::from_utf8_lossy(&content[schema..schema_end]).to_ascii_uppercase();
    if !["'IFC2X3'", "'IFC4'", "'IFC4X3"]
        .iter()
        .any(|s| schema_text.contains(s))
    {
        return Err(fail());
    }
    let mut level = 0i64;
    for b in &masked[data..end] {
        match b {
            b'(' => level += 1,
            b')' => {
                level -= 1;
                if level < 0 {
                    return Err(fail());
                }
            }
            _ => {}
        }
    }
    if level != 0 || (!text[data..end].trim().is_empty() && !text[data..end].trim().ends_with(';'))
    {
        return Err(fail());
    }
    let mut scanner = ifc_lite_core::EntityScanner::new(content);
    let mut decoder = ifc_lite_core::EntityDecoder::new(content);
    // The backend scanner deliberately skips unrecognized text. Reject unconsumed
    // DATA statements here instead of accepting a partially read model.
    let mut ids = std::collections::BTreeSet::new();
    for statement in text[data..end].split(';') {
        let statement = statement.trim();
        if statement.is_empty() {
            continue;
        }
        let (id, expression) = statement.split_once('=').ok_or_else(fail)?;
        let id = id.trim().strip_prefix('#').ok_or_else(fail)?;
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
            return Err(fail());
        }
        let id = id.parse::<u32>().map_err(|_| fail())?;
        if id == 0 || !ids.insert(id) {
            return Err(fail());
        }
        let expression = expression.trim();
        let (kind, _) = expression.split_once('(').ok_or_else(fail)?;
        if kind.trim().is_empty()
            || !kind
                .trim()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || !expression.ends_with(')')
        {
            return Err(fail());
        }
    }
    let mut project = false;
    let mut decoded = 0;
    while let Some((_, kind, start, end)) = scanner.next_entity() {
        decoder.decode_at(start, end).map_err(|_| fail())?;
        decoded += 1;
        project |= kind.eq_ignore_ascii_case("IFCPROJECT");
    }
    if !project || decoded != ids.len() {
        return Err(fail());
    }
    Ok(content)
}
