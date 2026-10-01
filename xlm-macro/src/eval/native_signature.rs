#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct NativePrototype {
    raw: String,
    return_type: Option<NativeTypeCode>,
    argument_types: Vec<NativeTypeCode>,
}

impl NativePrototype {
    pub(super) fn parse(type_text: &str) -> Option<Self> {
        let raw = type_text.trim();
        if raw.is_empty() {
            return None;
        }
        let mut chars = raw.chars().filter(|ch| !ch.is_whitespace());
        let return_type = chars.next().map(NativeTypeCode::new);
        let argument_types = chars.map(NativeTypeCode::new).collect::<Vec<_>>();
        Some(Self {
            raw: raw.to_string(),
            return_type,
            argument_types,
        })
    }

    pub(super) fn raw(&self) -> &str {
        &self.raw
    }

    pub(super) fn argument_count(&self) -> usize {
        self.argument_types.len()
    }

    pub(super) fn return_type(&self) -> Option<NativeTypeCode> {
        self.return_type
    }

    pub(super) fn argument_types(&self) -> &[NativeTypeCode] {
        &self.argument_types
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct NativeTypeCode {
    code: char,
}

impl NativeTypeCode {
    fn new(code: char) -> Self {
        Self {
            code: code.to_ascii_uppercase(),
        }
    }

    pub(super) fn code(self) -> char {
        self.code
    }
}
