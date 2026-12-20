use crate::IfcLoadError;
pub(crate) fn error(code: &'static str, message: impl Into<String>) -> IfcLoadError {
    IfcLoadError {
        code,
        message: message.into(),
    }
}
pub(crate) fn check_step_envelope(bytes: &[u8]) -> Result<&[u8], IfcLoadError> {
    check_step_envelope_with_cancel(bytes, &crate::IfcLoadCancellation::default())
}

pub(crate) fn check_step_envelope_with_cancel<'a>(
    bytes: &'a [u8],
    cancel: &crate::IfcLoadCancellation,
) -> Result<&'a [u8], IfcLoadError> {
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
        if i.is_multiple_of(65536) {
            cancel.check()?;
        }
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
    // Consume every section in order. Quoted/comment text is already masked,
    // so semicolons here are actual statement boundaries.
    let mut cursor = 0;
    fn statement<'a>(text: &'a str, cursor: &mut usize) -> Option<(usize, &'a str)> {
        let start = *cursor;
        let end = start + text[start..].find(';')?;
        *cursor = end + 1;
        Some((start, text[start..end].trim()))
    }
    let (_, opening) = statement(text, &mut cursor).ok_or_else(fail)?;
    if opening != "ISO-10303-21" {
        return Err(fail());
    }
    let (_, header) = statement(text, &mut cursor).ok_or_else(fail)?;
    if header != "HEADER" {
        return Err(fail());
    }
    loop {
        let (_, record) = statement(text, &mut cursor).ok_or_else(fail)?;
        if record == "ENDSEC" {
            break;
        }
        if record.is_empty() || !record.ends_with(')') {
            return Err(fail());
        }
    }
    let schema = ifc_lite_core::parser::header::first_declared_schema(
        content,
        ifc_lite_core::SchemaFamily::of_file_schema,
    )
    .ok_or_else(fail)?;
    if !matches!(
        schema,
        ifc_lite_core::SchemaFamily::Ifc2x3
            | ifc_lite_core::SchemaFamily::Ifc4
            | ifc_lite_core::SchemaFamily::Ifc4x3
    ) {
        return Err(fail());
    }
    let (_, section) = statement(text, &mut cursor).ok_or_else(fail)?;
    if section != "DATA" {
        return Err(fail());
    }
    let data = cursor;
    let end = loop {
        cancel.check()?;
        let (start, record) = statement(text, &mut cursor).ok_or_else(fail)?;
        if record == "ENDSEC" {
            break start;
        }
    };
    let (_, terminal) = statement(text, &mut cursor).ok_or_else(fail)?;
    if terminal != "END-ISO-10303-21" || !text[cursor..].trim().is_empty() {
        return Err(fail());
    }
    let mut level = 0i64;
    for block in masked[data..end].chunks(65536) {
        cancel.check()?;
        for b in block {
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
    }
    if level != 0 || (!text[data..end].trim().is_empty() && !text[data..end].trim().ends_with(';'))
    {
        return Err(fail());
    }
    let mut scanner = ifc_lite_core::EntityScanner::new(content);
    // The backend scanner deliberately skips unrecognized text. Reject unconsumed
    // DATA statements here instead of accepting a partially read model.
    let mut ids = Vec::new();
    for statement in text[data..end].split(';') {
        cancel.check()?;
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
        if id == 0 {
            return Err(fail());
        }
        ids.push(id);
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
    cancel.check()?;
    ids.sort_unstable();
    if ids.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(fail());
    }
    let count = ids.len();
    drop(ids);
    drop(masked);
    let mut project = false;
    let mut decoded = 0;
    // Keep spans bounded even for large files. Entity admission is independent
    // and uncached. Reject the entire source if any worker refuses a record.
    let mut spans = Vec::new();
    let check = |spans: &[(usize, usize)]| -> Result<(), IfcLoadError> {
        cancel.check()?;
        let init = || ifc_lite_core::EntityDecoder::new(content);
        #[cfg(not(target_arch = "wasm32"))]
        if spans.len() >= 8192 {
            use rayon::prelude::*;
            return ifc_lite_processing::run_on_geometry_pool(|| {
                spans
                    .par_iter()
                    .with_min_len(1024)
                    .try_for_each_init(init, |d, &(a, b)| {
                        d.decode_at_uncached(a, b).map(|_| ()).map_err(|_| fail())
                    })
            })
            .map_err(|_| fail())?;
        }
        let decoder = init();
        for &(start, end) in spans {
            decoder.decode_at_uncached(start, end).map_err(|_| fail())?;
            #[cfg(test)]
            if decoder.get_cached(1).is_some() {
                RETAINED.with(|n| n.set(n.get() + 1));
            }
        }
        Ok(())
    };
    while let Some((_, kind, start, end)) = scanner.next_entity() {
        spans.push((start, end));
        if spans.len() == 65536 {
            check(&spans)?;
            spans.clear();
        }
        decoded += 1;
        project |= kind.eq_ignore_ascii_case("IFCPROJECT");
    }
    check(&spans)?;
    if !project || decoded != count {
        return Err(fail());
    }
    Ok(content)
}

#[cfg(test)]
thread_local! { static RETAINED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
#[cfg(test)]
#[test]
fn admission_does_not_retain_decoded_records() {
    RETAINED.with(|n| n.set(0));
    check_step_envelope(include_bytes!("../tests/fixtures/two-walls.ifc")).unwrap();
    assert_eq!(RETAINED.with(|n| n.get()), 0);
}

#[test]
fn large_admission_checks_every_chunk_and_rejects_duplicate_ids() {
    use std::fmt::Write;
    let mut source = String::from("ISO-10303-21;HEADER;FILE_SCHEMA(('IFC4'));ENDSEC;DATA;#1=IFCPROJECT('0000000000000000000001',$,'demo',$,$,$,$,$,$);");
    for id in 2..=65537 {
        writeln!(source, "#{id}=IFCCARTESIANPOINT((1.,2.,3.));").unwrap();
    }
    source.push_str("ENDSEC;END-ISO-10303-21;");
    check_step_envelope(source.as_bytes()).unwrap();
    assert!(check_step_envelope(source.replace("#65537=", "#2=").as_bytes()).is_err());
    assert!(check_step_envelope(
        source
            .replace(
                "#65537=IFCCARTESIANPOINT((1.,2.,3.))",
                "#65537=IFCCARTESIANPOINT((@))"
            )
            .as_bytes()
    )
    .is_err());
}
