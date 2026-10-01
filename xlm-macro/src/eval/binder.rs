pub(super) use super::binder_modes::{ArgumentMode, argument_modes_for_function};
use crate::semantics::{FunctionSignature, FunctionSpec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct BoundArgumentChoice {
    pub(super) index: usize,
    pub(super) diagnostic: Option<String>,
}

#[derive(Clone, Debug)]
pub(super) struct FunctionBinding {
    pub(super) _display_name: String,
    pub(super) _canonical_name: String,
    alias_languages: &'static [&'static str],
    spec: Option<FunctionSpec>,
    signature: Option<FunctionSignature>,
    arity: usize,
    argument_modes: Vec<ArgumentMode>,
}

impl FunctionBinding {
    pub(super) fn first_argument_with_mode(&self, mode: ArgumentMode) -> Option<usize> {
        self.argument_modes
            .iter()
            .position(|candidate| *candidate == mode)
    }

    pub(super) fn first_argument_with_mode_or_default(
        &self,
        mode: ArgumentMode,
        default_index: usize,
    ) -> BoundArgumentChoice {
        self.first_argument_with_mode(mode)
            .map(|index| BoundArgumentChoice {
                index,
                diagnostic: None,
            })
            .unwrap_or_else(|| self.default_argument_choice(mode, default_index))
    }

    pub(super) fn alias_languages(&self) -> &'static [&'static str] {
        self.alias_languages
    }

    pub(super) fn nth_argument_with_mode(
        &self,
        mode: ArgumentMode,
        ordinal: usize,
    ) -> Option<usize> {
        self.argument_modes
            .iter()
            .enumerate()
            .filter_map(|(index, candidate)| (*candidate == mode).then_some(index))
            .nth(ordinal)
    }

    pub(super) fn nth_argument_with_mode_or_default(
        &self,
        mode: ArgumentMode,
        ordinal: usize,
        default_index: usize,
    ) -> BoundArgumentChoice {
        self.nth_argument_with_mode(mode, ordinal)
            .map(|index| BoundArgumentChoice {
                index,
                diagnostic: None,
            })
            .unwrap_or_else(|| self.default_argument_choice(mode, default_index))
    }

    pub(super) fn has_argument_mode(&self, mode: ArgumentMode) -> bool {
        self.argument_modes
            .iter()
            .any(|candidate| *candidate == mode)
    }

    pub(super) fn argument_at_mode_or_default(
        &self,
        mode: ArgumentMode,
        index: usize,
    ) -> BoundArgumentChoice {
        if self
            .argument_modes
            .get(index)
            .is_some_and(|actual| *actual == mode)
        {
            return BoundArgumentChoice {
                index,
                diagnostic: None,
            };
        }
        let function_name = self
            .spec
            .map(|spec| spec.name())
            .unwrap_or(self._canonical_name.as_str());
        let actual = self
            .argument_modes
            .get(index)
            .map(|mode| mode.diagnostic_name())
            .unwrap_or("missing");
        BoundArgumentChoice {
            index,
            diagnostic: Some(format!(
                "argument-mode-mismatch: {}(args={}) argument {} is {}; expected {}",
                function_name,
                self.arity,
                index + 1,
                actual,
                mode.diagnostic_name()
            )),
        }
    }

    pub(super) fn formula_source_and_destination(
        &self,
        default_source_index: usize,
        default_destination_index: usize,
    ) -> (usize, usize) {
        let source_index = self
            .first_argument_with_mode(ArgumentMode::FormulaText)
            .unwrap_or(default_source_index);
        let destination_index = self
            .argument_modes
            .iter()
            .enumerate()
            .find(|(index, mode)| *index != source_index && **mode == ArgumentMode::Reference)
            .map(|(index, _)| index)
            .unwrap_or(default_destination_index);
        (source_index, destination_index)
    }

    pub(super) fn if_condition_and_branches(
        &self,
        default_condition_index: usize,
        default_true_index: usize,
        default_false_index: usize,
    ) -> (usize, usize, usize) {
        let mut lazy = self
            .argument_modes
            .iter()
            .enumerate()
            .filter_map(|(index, mode)| (*mode == ArgumentMode::LazyBranch).then_some(index));
        (
            default_condition_index,
            lazy.next().unwrap_or(default_true_index),
            lazy.next().unwrap_or(default_false_index),
        )
    }

    pub(super) fn first_lazy_argument_after(&self, index: usize) -> Option<usize> {
        self.argument_modes
            .iter()
            .enumerate()
            .skip(index.saturating_add(1))
            .find_map(|(index, mode)| (*mode == ArgumentMode::LazyBranch).then_some(index))
    }

    pub(super) fn semantic_diagnostics(&self) -> Vec<String> {
        let Some(spec) = self.spec else {
            return Vec::new();
        };
        if self.signature.is_some() {
            return Vec::new();
        }
        vec![format!(
            "unknown-signature: {}(args={}) expected {}",
            spec.name(),
            self.arity,
            spec.arity_text()
        )]
    }

    pub(super) fn fallback_diagnostic(&self, unresolved_upper: &str, is_external: bool) -> String {
        if let Some(spec) = self.spec {
            format!(
                "handler-fallback: {}(args={}) has semantic spec but no evaluator; using generic argument-list evaluation",
                spec.name(),
                self.arity
            )
        } else if is_external {
            format!(
                "external-function: {}(args={}) is declared by workbook external-name metadata; using generic argument-list evaluation",
                unresolved_upper, self.arity
            )
        } else {
            format!(
                "unknown-function: {}(args={}) has no semantic spec; using generic argument-list evaluation",
                unresolved_upper, self.arity
            )
        }
    }

    pub(super) fn partial_string_fallback_diagnostic(&self) -> String {
        let function_name = self
            .spec
            .map(|spec| spec.name())
            .unwrap_or(self._canonical_name.as_str());
        format!(
            "partial-string-fallback: {}(args={}) returned original formula text after typed evaluation was incomplete",
            function_name, self.arity
        )
    }

    pub(super) fn projection_diagnostic(
        &self,
        category: &str,
        argument_index: usize,
        expected: &str,
    ) -> String {
        let function_name = self
            .spec
            .map(|spec| spec.name())
            .unwrap_or(self._canonical_name.as_str());
        format!(
            "{category}: {}(args={}) argument {} did not resolve as {expected}",
            function_name,
            self.arity,
            argument_index + 1
        )
    }

    fn default_argument_choice(
        &self,
        mode: ArgumentMode,
        default_index: usize,
    ) -> BoundArgumentChoice {
        let function_name = self
            .spec
            .map(|spec| spec.name())
            .unwrap_or(self._canonical_name.as_str());
        BoundArgumentChoice {
            index: default_index,
            diagnostic: Some(format!(
                "unsupported-argument-mode: {}(args={}) has no {} argument binding; using argument {}",
                function_name,
                self.arity,
                mode.diagnostic_name(),
                default_index + 1
            )),
        }
    }
}

pub(super) fn bind_function_call(
    display_name: &str,
    canonical_name: &str,
    alias_languages: &'static [&'static str],
    spec: Option<FunctionSpec>,
    arity: usize,
) -> FunctionBinding {
    let signature = spec.and_then(|spec| spec.signature_for_arity(arity));
    FunctionBinding {
        _display_name: display_name.to_string(),
        _canonical_name: canonical_name.to_string(),
        alias_languages,
        spec,
        signature,
        arity,
        argument_modes: argument_modes_for_function(canonical_name, arity),
    }
}
