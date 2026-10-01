pub(crate) struct ProjectIdentifierPcodeEncoding {
    vba_version: Option<u8>,
    is_64bit: bool,
}

impl ProjectIdentifierPcodeEncoding {
    pub(crate) fn new(vba_version: Option<u8>, is_64bit: bool) -> Self {
        Self {
            vba_version,
            is_64bit,
        }
    }

    pub(crate) fn primary_id(&self, index: usize) -> Option<u16> {
        let mut encoded = index.checked_add(PROJECT_IDENTIFIER_ID_BASE)?;
        if self.uses_vba7_bias() {
            encoded = encoded.checked_add(VBA7_PROJECT_IDENTIFIER_ID_BIAS)?;
            if self.is_64bit {
                encoded = encoded.checked_add(VBA7_64BIT_PROJECT_IDENTIFIER_ID_BIAS_DELTA)?;
            }
        }
        // special case: observed VBA7 cache slots remain contiguous beyond
        // index 0xbe; indices 0x144..=0x146 have descriptor IDs 0x490..=0x494.
        // sha256: 08e387fe6398e4dc400009134edd728981e64a23f9d749a256bec09148b2a831
        // sha256: 86aaf98415740a53d11d2793f3579d8b115a6d14864b108ff915102d69daa58a
        encoded_pcode_id(encoded)
    }

    pub(crate) fn alternate_ids(&self, index: usize) -> Vec<u16> {
        // The `_VBA_PROJECT` identifier table layout is reverse-engineered
        // rather than covered by [MS-OVBA]. Keep the primary mapping stable
        // for rendering, but retain adjacent VBA7 bias candidates so runtime
        // code can recover a small set of exact documented built-in names when
        // independent evidence matches.
        let mut ids = Vec::new();
        if self.uses_vba7_bias() {
            if let Some(id) = project_identifier_pcode_id_with_bias(index, 0) {
                ids.push(id);
            }
            if let Some(id) =
                project_identifier_pcode_id_with_bias(index, VBA7_PROJECT_IDENTIFIER_ID_BIAS)
            {
                ids.push(id);
            }
            if self.is_64bit
                && let Some(id) = project_identifier_pcode_id_with_bias(
                    index,
                    VBA7_PROJECT_IDENTIFIER_ID_BIAS + VBA7_64BIT_PROJECT_IDENTIFIER_ID_BIAS_DELTA,
                )
            {
                ids.push(id);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    fn uses_vba7_bias(&self) -> bool {
        self.vba_version.is_some_and(|version| version >= 7)
    }
}

fn project_identifier_pcode_id_with_bias(index: usize, bias: usize) -> Option<u16> {
    let encoded = index
        .checked_add(PROJECT_IDENTIFIER_ID_BASE)?
        .checked_add(bias)?;
    encoded_pcode_id(encoded)
}

fn encoded_pcode_id(encoded: usize) -> Option<u16> {
    let encoded = encoded.checked_mul(2)?;
    u16::try_from(encoded).ok()
}

const PROJECT_IDENTIFIER_ID_BASE: usize = 0x100;
const VBA7_PROJECT_IDENTIFIER_ID_BIAS: usize = 4;
const VBA7_64BIT_PROJECT_IDENTIFIER_ID_BIAS_DELTA: usize = 3;
