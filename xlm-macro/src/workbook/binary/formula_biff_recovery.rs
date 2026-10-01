#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PreBiff8NamexPaddingRecovery {
    pub(super) skip: usize,
    pub(super) push_placeholder: bool,
}

pub(super) fn pre_biff8_namex_padding_recovery(
    rgce: &[u8],
) -> Option<PreBiff8NamexPaddingRecovery> {
    if rgce.len() <= 21
        || !rgce[2..8].iter().all(|byte| *byte == 0)
        || rgce[8] != 0x05
        || rgce[9] != 0x00
        || rgce[18] != 0x13
        || rgce[19] != 0x00
    {
        return None;
    }
    if rgce[20] == 0x00 && is_biff_formula_start_token(rgce[21]) {
        return Some(PreBiff8NamexPaddingRecovery {
            skip: 21,
            push_placeholder: false,
        });
    }
    if rgce.len() > 24
        && rgce[20..24] == [0x80, 0x58, 0x46, 0x0A]
        && is_biff_formula_start_token(rgce[24])
    {
        return Some(PreBiff8NamexPaddingRecovery {
            skip: 24,
            push_placeholder: true,
        });
    }
    if rgce.len() > 24 && is_biff_formula_start_token(rgce[24]) {
        // special case: legacy external-name formulas can carry a
        // four-byte cached scalar before the real token stream.
        // sha256: 2eb56d46618b75f2cd45197602d9c8e8c2fe63fd61fe25780d11f5e13a45959f
        // sha256: 0ce94b23e5b18fb2363393d70e7d20192e5fd3ded6523354b0997edddc330fd6
        return Some(PreBiff8NamexPaddingRecovery {
            skip: 24,
            push_placeholder: true,
        });
    }
    None
}

pub(super) fn is_biff_ref_token(ptg: u8) -> bool {
    matches!(
        ptg,
        0x24 | 0x44
            | 0x64
            | 0x25
            | 0x45
            | 0x65
            | 0x3a
            | 0x5a
            | 0x7a
            | 0x3b
            | 0x5b
            | 0x7b
            | 0x2a
            | 0x4a
            | 0x6a
            | 0x2b
            | 0x4b
            | 0x6b
    )
}

fn is_biff_formula_start_token(ptg: u8) -> bool {
    matches!(
        ptg,
        0x17 | 0x1D | 0x1E | 0x1F | 0x23 | 0x24 | 0x39 | 0x42 | 0x43 | 0x44
    )
}
