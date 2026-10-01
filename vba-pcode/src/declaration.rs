use std::collections::{BTreeMap, BTreeSet};

use crate::decoder::{read_u16_at, read_u32_at};
use crate::host_api::{
    is_known_pcode_native_or_host_api, normalize_pcode_runtime_call_name,
    pcode_known_native_arg_count, pcode_known_native_export_for_local_name,
    pcode_known_native_export_for_parameter_names, pcode_known_native_module_matches,
};
use crate::input::{PcodeOwnedProcedureContext, PcodeOwnedProcedureParameter};
use crate::model::{PcodeDeclarationContext, PcodeNativeBinding};
use crate::name_map::PcodeNameMap;
impl PcodeDeclarationContext {
    pub(crate) fn from_compiled(compiled: &[u8], big_endian: bool, is_64bit: bool) -> Self {
        // The compiled VBA p-code declaration/indirect/object tables are not
        // documented by [MS-OVBA]. Keep these reverse-engineered offsets
        // internal and fall back to raw operands when any bounds check fails.
        let declaration_table = extract_pcode_declaration_table(compiled, big_endian, is_64bit)
            .unwrap_or_default()
            .to_vec();
        let indirect_table = extract_pcode_indirect_table(compiled, big_endian, is_64bit)
            .unwrap_or_default()
            .to_vec();
        let object_table = extract_pcode_object_table(compiled, big_endian)
            .unwrap_or_default()
            .to_vec();
        Self {
            declaration_table,
            indirect_table,
            object_table,
        }
    }

    pub(crate) fn native_bindings_by_local_name(
        &self,
        names: &PcodeNameMap,
        big_endian: bool,
        vba_version: Option<u8>,
        is_64bit: bool,
    ) -> BTreeMap<String, PcodeNativeBinding> {
        let mut bindings = BTreeMap::new();
        let step = if is_64bit { 8 } else { 4 };
        let minimum_entry = if is_64bit { 82 } else { 66 };
        let mut offset = 0usize;
        while offset + minimum_entry <= self.indirect_table.len() {
            if let Some((local_name, binding)) =
                self.native_binding_at(offset, names, big_endian, vba_version, is_64bit)
            {
                bindings
                    .entry(normalize_pcode_runtime_call_name(&local_name))
                    .or_insert(binding);
            }
            offset += step;
        }
        bindings
    }

    fn native_binding_at(
        &self,
        offset: usize,
        names: &PcodeNameMap,
        big_endian: bool,
        vba_version: Option<u8>,
        is_64bit: bool,
    ) -> Option<(String, PcodeNativeBinding)> {
        let flags = read_u16_at(&self.indirect_table, offset, big_endian)?;
        if flags & 0x1000 == 0 {
            return None;
        }
        let local_name = self.table_name(offset.checked_add(2)?, names, big_endian)?;
        let (arg_offset, decl_offset) =
            self.function_decl_offsets(offset, big_endian, vba_version, is_64bit)?;
        if decl_offset == 0xffff {
            return None;
        }
        let lib_id = read_u16_at(
            &self.declaration_table,
            usize::from(decl_offset).checked_add(2)?,
            big_endian,
        )?;
        let module = resolved_identifier_name(lib_id, names)?;
        let arg_count = self.function_arg_count(arg_offset, big_endian, is_64bit)?;
        let parameter_names = self
            .function_parameter_names(arg_offset, names, big_endian, is_64bit)
            .unwrap_or_default();
        let procedure = pcode_known_native_export_for_parameter_names(&module, &parameter_names)
            .or_else(|| {
                self.declared_native_procedure_name(&local_name, &module, arg_count, decl_offset)
            })
            .or_else(|| {
                pcode_known_native_export_for_local_name(&local_name, &module, arg_count)
            })?;
        Some((
            local_name,
            PcodeNativeBinding {
                module,
                procedure,
                arg_count,
            },
        ))
    }

    pub(crate) fn compiled_procedure_context_at(
        &self,
        value: u32,
        names: &PcodeNameMap,
        big_endian: bool,
        vba_version: Option<u8>,
        is_64bit: bool,
    ) -> Option<PcodeOwnedProcedureContext> {
        // The compiled VBA p-code stream is undocumented by [MS-OVBA]. In
        // Office-generated fixtures and public corpus modules, `FuncDefn`
        // operands point into the compiled indirect table:
        // - +0: procedure/property/declaration flags
        // - +2: identifier-table id for the procedure name
        // - +(36 + version/bitness padding): first parameter descriptor
        //
        // Treat this as bounded metadata recovery, not execution semantics.
        // `compiled_procedure_contexts` requires every `FuncDefn` in the module
        // to resolve so an unknown table shape cannot shift later labels onto
        // the wrong procedure.
        //
        // special case: protected/stomped VBA can keep benign source text while
        // compiled `FuncDefn` metadata still names the hidden auto-entrypoints.
        // sha256: 98fefc24267f4e3e1b1da59c9d1868f446879f2a8d99e63e6300922468880bcd
        let offset = usize::try_from(value).ok()?;
        let flags = read_u16_at(&self.indirect_table, offset, big_endian)?;
        let name = self.table_name(offset.checked_add(2)?, names, big_endian)?;
        let kind = if flags & 0x2000 != 0 {
            "property_get"
        } else if flags & 0x4000 != 0 {
            "property_let"
        } else if flags & 0x8000 != 0 {
            "property_set"
        } else if flags & 0x1000 != 0 {
            "sub"
        } else {
            return None;
        };
        let (arg_offset, _) =
            self.function_decl_offsets(offset, big_endian, vba_version, is_64bit)?;
        let parameters = self
            .function_parameters(arg_offset, names, big_endian, is_64bit)
            .unwrap_or_default();
        Some(PcodeOwnedProcedureContext {
            name,
            kind,
            parameters,
        })
    }

    fn function_decl_offsets(
        &self,
        offset: usize,
        big_endian: bool,
        vba_version: Option<u8>,
        is_64bit: bool,
    ) -> Option<(u32, u16)> {
        let mut extra = if vba_version.is_some_and(|version| version > 5) {
            4usize
        } else {
            0usize
        };
        if is_64bit {
            extra = extra.checked_add(16)?;
        }
        let arg_offset = read_u32_at(
            &self.indirect_table,
            offset.checked_add(extra)?.checked_add(36)?,
            big_endian,
        )?;
        let decl_offset = read_u16_at(
            &self.indirect_table,
            offset.checked_add(extra)?.checked_add(44)?,
            big_endian,
        )?;
        Some((arg_offset, decl_offset))
    }

    fn function_arg_count(
        &self,
        mut arg_offset: u32,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<usize> {
        let mut count = 0usize;
        let mut seen = BTreeSet::new();
        let next_offset_delta = if is_64bit { 24usize } else { 20usize };
        while arg_offset != 0 && arg_offset != 0xffff_ffff {
            let offset = usize::try_from(arg_offset).ok()?;
            if offset.checked_add(next_offset_delta)?.checked_add(4)? > self.indirect_table.len()
                || !seen.insert(offset)
            {
                return None;
            }
            count = count.checked_add(1)?;
            arg_offset = read_u32_at(
                &self.indirect_table,
                offset.checked_add(next_offset_delta)?,
                big_endian,
            )?;
            if count > 255 {
                return None;
            }
        }
        Some(count)
    }

    fn function_parameters(
        &self,
        mut arg_offset: u32,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<Vec<PcodeOwnedProcedureParameter>> {
        let mut parameters = Vec::new();
        let mut seen = BTreeSet::new();
        let next_offset_delta = if is_64bit { 24usize } else { 20usize };
        while arg_offset != 0 && arg_offset != 0xffff_ffff {
            let offset = usize::try_from(arg_offset).ok()?;
            if offset.checked_add(next_offset_delta)?.checked_add(4)? > self.indirect_table.len()
                || !seen.insert(offset)
            {
                return None;
            }
            parameters.push(self.function_parameter_at(offset, names, big_endian, is_64bit)?);
            arg_offset = read_u32_at(
                &self.indirect_table,
                offset.checked_add(next_offset_delta)?,
                big_endian,
            )?;
            if parameters.len() > 255 {
                return None;
            }
        }
        Some(parameters)
    }

    fn function_parameter_names(
        &self,
        mut arg_offset: u32,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<Vec<String>> {
        let mut parameters = Vec::new();
        let mut seen = BTreeSet::new();
        let next_offset_delta = if is_64bit { 24usize } else { 20usize };
        while arg_offset != 0 && arg_offset != 0xffff_ffff {
            let offset = usize::try_from(arg_offset).ok()?;
            if offset.checked_add(next_offset_delta)?.checked_add(4)? > self.indirect_table.len()
                || !seen.insert(offset)
            {
                return None;
            }
            parameters.push(self.table_name(offset.checked_add(2)?, names, big_endian)?);
            arg_offset = read_u32_at(
                &self.indirect_table,
                offset.checked_add(next_offset_delta)?,
                big_endian,
            )?;
            if parameters.len() > 255 {
                return None;
            }
        }
        Some(parameters)
    }

    fn function_parameter_at(
        &self,
        offset: usize,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<PcodeOwnedProcedureParameter> {
        let flags = read_u16_at(&self.indirect_table, offset, big_endian)?;
        let name = self.table_name(offset.checked_add(2)?, names, big_endian)?;
        let typ = if flags & 0x0020 != 0 {
            let type_offset = offset.checked_add(if is_64bit { 16 } else { 12 })?;
            Some(self.variable_type_name(type_offset, names, big_endian, is_64bit)?)
        } else {
            None
        };
        Some(PcodeOwnedProcedureParameter { name, typ })
    }

    fn declared_native_procedure_name(
        &self,
        local_name: &str,
        module: &str,
        arg_count: usize,
        decl_offset: u16,
    ) -> Option<String> {
        // [MS-OVBA] documents VBA source module records, but not this compiled
        // declaration-table layout. Keep this as bounded metadata recovery: a
        // candidate export is accepted only when nearby declaration bytes,
        // resolved library id, and decoded argument-list arity all agree.
        let search_start = usize::from(decl_offset).saturating_sub(128);
        let search_end = usize::from(decl_offset)
            .checked_add(160)
            .unwrap_or(self.declaration_table.len())
            .min(self.declaration_table.len());
        let mut candidates =
            declaration_table_ascii_strings(&self.declaration_table[search_start..search_end])
                .into_iter()
                .map(|(offset, text)| (search_start + offset, text))
                .collect::<Vec<_>>();
        candidates.sort_by_key(|(offset, text)| {
            (
                !pcode_known_native_module_matches(module, text),
                pcode_known_native_arg_count(text) != Some(arg_count),
                offset.abs_diff(usize::from(decl_offset)),
            )
        });
        candidates
            .into_iter()
            .filter(|(_, text)| pcode_known_native_module_matches(module, text))
            .filter(|(_, text)| pcode_known_native_arg_count(text) == Some(arg_count))
            .map(|(_, text)| text)
            .find(|text| {
                let normalized_local = normalize_pcode_runtime_call_name(local_name);
                let normalized_text = normalize_pcode_runtime_call_name(text);
                normalized_text == normalized_local
                    || normalized_text == format!("{normalized_local}a")
                    || normalized_text == format!("{normalized_local}w")
                    || !is_known_pcode_native_or_host_api(&normalized_local, Some(arg_count))
            })
    }

    pub(crate) fn render_variable_definition(
        &self,
        value: u32,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<String> {
        let offset = usize::try_from(value).ok()?;
        if offset.checked_add(16)? > self.indirect_table.len() {
            return None;
        }
        // Compiled variable declaration entries start with two flag bytes;
        // corpus fixtures use bit 0x20 in byte 0 for `As` and bit 0x20 in
        // byte 1 for `New`.
        let flag1 = *self.indirect_table.get(offset)?;
        let flag2 = *self.indirect_table.get(offset + 1)?;
        let has_as = flag1 & 0x20 != 0;
        let has_new = flag2 & 0x20 != 0;
        let mut rendered = self.table_name(offset + 2, names, big_endian)?;
        let mut type_parts = Vec::new();
        if has_new {
            type_parts.push("New".to_string());
        }
        if has_as {
            let type_offset = offset.checked_add(if is_64bit { 16 } else { 12 })?;
            if let Some(type_name) =
                self.variable_type_name(type_offset, names, big_endian, is_64bit)
            {
                type_parts.push(format!("As {type_name}"));
            }
        }
        if !type_parts.is_empty() {
            rendered.push(' ');
            rendered.push_str(&type_parts.join(" "));
        }
        Some(rendered)
    }

    fn variable_type_name(
        &self,
        offset: usize,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<String> {
        let word = read_u16_at(&self.indirect_table, offset.checked_add(2)?, big_endian)?;
        if word == 0xffff {
            let type_id = *self.indirect_table.get(offset)?;
            return pcode_type_name(type_id);
        }
        self.object_type_name(offset, names, big_endian, is_64bit)
    }

    pub(crate) fn redim_as_type_name(
        &self,
        type_ref: u16,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<String> {
        let offset = usize::from(type_ref);
        if let Some(type_name) = self.variable_type_name(offset, names, big_endian, is_64bit) {
            return Some(type_name);
        }
        // special case: compiled p-code `RedimAs` stores a compact type
        // reference whose descriptor offset is held at +2; observed scalar
        // descriptors store the VBA type id at descriptor +4. The compiled
        // declaration tables are reverse-engineered rather than documented by
        // [MS-OVBA], so unresolved shapes fall back to raw `type_ref` output.
        // sha256: b6841194305eaa993aa2c540f9c4cf13f23358bb7e00fd960d881b0c11ca85ce
        let descriptor_offset = usize::from(read_u16_at(
            &self.indirect_table,
            offset.checked_add(2)?,
            big_endian,
        )?);
        let marker = read_u32_at(&self.indirect_table, descriptor_offset, big_endian)?;
        if marker != 1 {
            return None;
        }
        let type_id = *self.indirect_table.get(descriptor_offset.checked_add(4)?)?;
        pcode_type_name(type_id)
    }

    fn object_type_name(
        &self,
        offset: usize,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<String> {
        let type_desc =
            usize::try_from(read_u32_at(&self.indirect_table, offset, big_endian)?).ok()?;
        let flags = read_u16_at(&self.indirect_table, type_desc, big_endian)?;
        if flags & 0x02 != 0 {
            let type_id = *self.indirect_table.get(type_desc.checked_add(6)?)?;
            return pcode_type_name(type_id);
        }
        let word = read_u16_at(&self.indirect_table, type_desc.checked_add(2)?, big_endian)?;
        if word == 0 {
            return None;
        }
        self.object_ref_type_name(word, names, big_endian, is_64bit)
    }

    pub(crate) fn object_ref_type_name(
        &self,
        object_ref: u16,
        names: &PcodeNameMap,
        big_endian: bool,
        is_64bit: bool,
    ) -> Option<String> {
        // The compiled VBA p-code object table is not documented by [MS-OVBA].
        // Office-generated fixtures and public p-code samples show object
        // references using 5-byte rows for VBA7/64 and 10-byte rows for older
        // 32-bit projects.
        // sha256: e64763d05790dfd592318d1739bca32689518848077cc072b3bc59fd5e2636b4
        let row_width = if is_64bit { 5 } else { 10 };
        let object_offset = usize::from(object_ref >> 2).checked_mul(row_width)?;
        if object_offset.checked_add(8)? > self.object_table.len() {
            return None;
        }
        let name_id = read_u16_at(
            &self.object_table,
            object_offset.checked_add(6)?,
            big_endian,
        )?;
        resolved_explicit_identifier_name(name_id, names)
    }

    pub(crate) fn type_definition_name(
        &self,
        value: u32,
        names: &PcodeNameMap,
        big_endian: bool,
    ) -> Option<String> {
        // special case: compiled p-code `Type` records point at declaration
        // table entries whose user-defined type name id is stored at +2.
        // sha256: 35733630b962758efb6fa9665592bac54f3e7af215655291781b0222fbabec22
        // sha256: 9404cbeacd30e170fe03bfdeb54663cb1439ccf73309e172e11349aa64fdbd00
        let offset = usize::try_from(value).ok()?.checked_add(2)?;
        self.table_name(offset, names, big_endian)
    }

    pub(crate) fn declaration_entry_name(
        &self,
        value: u32,
        names: &PcodeNameMap,
        big_endian: bool,
    ) -> Option<String> {
        // Generated Excel fixtures show declaration records such as
        // `Implements PersonalData` and `Public Event Changed(...)` using
        // operands that point at declaration-table entries whose name id is at
        // +2. These compiled p-code tables are not documented by [MS-OVBA], so
        // unresolved shapes keep the raw operand rendering.
        let offset = usize::try_from(value).ok()?.checked_add(2)?;
        self.table_name(offset, names, big_endian)
    }

    #[cfg(test)]
    pub(crate) fn object_type_name_candidates(
        &self,
        object_ref: u16,
        names: &PcodeNameMap,
        big_endian: bool,
    ) -> Vec<String> {
        let object_ref = usize::from(object_ref);
        let Some(search_end) = object_ref.checked_add(20) else {
            return Vec::new();
        };
        let mut candidates = Vec::new();
        for offset in (0..self.object_table.len()).step_by(10) {
            if offset < object_ref || offset > search_end {
                continue;
            }
            let Some(name_id) = read_u16_at(&self.object_table, offset + 6, big_endian) else {
                continue;
            };
            let Some(name) = resolved_identifier_name(name_id, names) else {
                continue;
            };
            if !candidates.iter().any(|candidate| candidate == &name) {
                candidates.push(name);
            }
        }
        candidates
    }

    fn table_name(&self, offset: usize, names: &PcodeNameMap, big_endian: bool) -> Option<String> {
        let id = read_u16_at(&self.indirect_table, offset, big_endian)?;
        if let Some(name) = resolved_identifier_name(id, names) {
            return Some(name);
        }
        // special case: compiled VBA p-code declaration-table entries can
        // store a local variable name id with the low bit set while expression
        // opcodes reference the same variable through the adjacent even id.
        // These declaration tables are reverse-engineered rather than
        // documented by [MS-OVBA], so this fallback is intentionally scoped to
        // declaration-table name resolution.
        // sha256: 254a6bb528a75351ff897f626f95aa1f2e10427c586422525622fe2406e4da61
        // sha256: 1c7e069b92805296b607b1a1fb8f3312266e03c700870f304e1d3fde40ca561f
        if id & 1 != 0 {
            return resolved_explicit_identifier_name(id & !1, names);
        }
        None
    }
}

fn resolved_identifier_name(id: u16, names: &PcodeNameMap) -> Option<String> {
    names.identifier(id).map(ToOwned::to_owned)
}

fn resolved_explicit_identifier_name(id: u16, names: &PcodeNameMap) -> Option<String> {
    names.explicit_identifier(id).map(ToOwned::to_owned)
}

fn extract_pcode_indirect_table(
    compiled: &[u8],
    big_endian: bool,
    is_64bit: bool,
) -> Option<&[u8]> {
    let first_table_length = usize::try_from(read_u32_at(compiled, 0x0011, big_endian)?).ok()?;
    let table_start = first_table_length.checked_add(if is_64bit { 12 } else { 10 })?;
    let length = usize::try_from(read_u32_at(compiled, table_start, big_endian)?).ok()?;
    let start = table_start.checked_add(4)?;
    let end = start.checked_add(length)?;
    compiled.get(start..end)
}

fn extract_pcode_declaration_table(
    compiled: &[u8],
    big_endian: bool,
    is_64bit: bool,
) -> Option<&[u8]> {
    let candidates = if is_64bit {
        [(0x0043usize, 0x0047usize), (0x003f, 0x0043)]
    } else {
        [(0x003fusize, 0x0043usize), (0x0043, 0x0047)]
    };
    candidates.iter().find_map(|(length_offset, start)| {
        let length = usize::try_from(read_u32_at(compiled, *length_offset, big_endian)?).ok()?;
        let end = start.checked_add(length)?;
        compiled.get(*start..end)
    })
}

fn extract_pcode_object_table(compiled: &[u8], big_endian: bool) -> Option<&[u8]> {
    let base = usize::try_from(read_u32_at(compiled, 0x0005, big_endian)?).ok()?;
    let length_offset = base.checked_add(0x8a)?;
    let length = usize::try_from(read_u32_at(compiled, length_offset, big_endian)?).ok()?;
    let start = length_offset.checked_add(4)?;
    let end = start.checked_add(length)?;
    compiled.get(start..end)
}

fn declaration_table_ascii_strings(bytes: &[u8]) -> Vec<(usize, String)> {
    let mut strings = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if !(0x20..=0x7e).contains(&bytes[index]) {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len() && (0x20..=0x7e).contains(&bytes[index]) {
            index += 1;
        }
        if index - start >= 3 {
            strings.push((
                start,
                String::from_utf8_lossy(&bytes[start..index]).into_owned(),
            ));
        }
    }
    strings
}

fn pcode_type_name(type_id: u8) -> Option<String> {
    let pointer = type_id & 0x80 != 0;
    let base = match type_id & !0xe0 {
        1 => "Null",
        2 => "Integer",
        3 => "Long",
        4 => "Single",
        5 => "Double",
        6 => "Currency",
        7 => "Date",
        8 => "String",
        9 => "Object",
        10 => "Error",
        11 => "Boolean",
        12 => "Variant",
        14 => "Decimal",
        17 => "Byte",
        _ => return None,
    };
    let mut name = base.to_string();
    if pointer {
        name.push_str("Ptr");
    }
    Some(name)
}
