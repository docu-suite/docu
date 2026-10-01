#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FunctionSpec {
    pub(crate) name: &'static str,
    pub(crate) min_args: usize,
    pub(crate) max_args: Option<usize>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FunctionSignature {
    pub(crate) min_args: usize,
    pub(crate) max_args: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionNameResolution {
    pub(crate) canonical: String,
    pub(crate) alias_languages: &'static [&'static str],
}

impl FunctionSpec {
    pub fn name(self) -> &'static str {
        self.name
    }

    pub fn min_args(self) -> usize {
        self.min_args
    }

    pub fn max_args(self) -> Option<usize> {
        self.max_args
    }

    pub fn accepts_arity(self, arity: usize) -> bool {
        self.signature_for_arity(arity).is_some()
    }

    pub fn signature(self) -> FunctionSignature {
        FunctionSignature {
            min_args: self.min_args,
            max_args: self.max_args,
        }
    }

    pub fn signature_for_arity(self, arity: usize) -> Option<FunctionSignature> {
        let signature = self.signature();
        signature.accepts_arity(arity).then_some(signature)
    }

    pub fn arity_text(self) -> String {
        self.signature().arity_text()
    }
}

impl FunctionSignature {
    pub fn min_args(self) -> usize {
        self.min_args
    }

    pub fn max_args(self) -> Option<usize> {
        self.max_args
    }

    pub fn accepts_arity(self, arity: usize) -> bool {
        arity >= self.min_args && self.max_args.is_none_or(|max| arity <= max)
    }

    pub fn arity_text(self) -> String {
        match self.max_args {
            Some(max) if max == self.min_args => self.min_args.to_string(),
            Some(max) => format!("{}..{}", self.min_args, max),
            None => format!("{}..", self.min_args),
        }
    }
}

impl FunctionNameResolution {
    pub fn canonical(&self) -> &str {
        &self.canonical
    }

    pub fn alias_languages(&self) -> &'static [&'static str] {
        self.alias_languages
    }
}
