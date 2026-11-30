// Calls on a single P-code line can render identically. Match their operands in
// evaluation order, without treating a function name inside a VBA literal as a read.
use vba_macro::HostActionValue;

#[derive(Default, Clone)]
pub(super) struct CallResults {
    line: Option<usize>,
    values: Vec<(String, Option<HostActionValue>)>,
}

impl CallResults {
    pub(super) fn values_pending(&self) -> bool {
        !self.values.is_empty()
    }

    pub(super) fn at(&mut self, line: usize) {
        if self.line != Some(line) {
            self.line = Some(line);
            self.values.clear();
        }
    }

    pub(super) fn push(&mut self, expression: String, value: Option<HostActionValue>) {
        self.values.push((expression, value));
    }

    pub(super) fn take_value(&mut self, text: &str) -> Option<Option<HostActionValue>> {
        let mut operand = text.trim();
        loop {
            if let Some(i) = self.values.iter().position(|(expr, _)| expr == operand) {
                return Some(self.values.remove(i).1);
            }
            operand = operand.strip_prefix('(')?.strip_suffix(')')?.trim();
        }
    }

    pub(super) fn substitute(&mut self, text: &str) -> String {
        self.substitute_with_buffers(text, |_, _| {})
    }

    pub(super) fn substitute_with_buffers(
        &mut self,
        text: &str,
        mut buffer: impl FnMut(&str, Vec<u8>),
    ) -> String {
        if self.values.is_empty() {
            return text.into();
        }
        let mut out = String::new();
        let mut quoted = false;
        let mut at = 0;
        while at < text.len() {
            let rest = &text[at..];
            let ch = rest.chars().next().unwrap();
            let identifier = |c: char| c.is_alphanumeric() || c == '_';
            if !quoted
                && !text[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| identifier(c) || c == '.')
                && let Some(i) = self.values.iter().position(|(expr, _)| {
                    !expr.is_empty()
                        && rest
                            .strip_prefix(expr)
                            .is_some_and(|suffix| !suffix.chars().next().is_some_and(identifier))
                })
            {
                let (key, value) = self.values.remove(i);
                let rendered = value.as_ref().and_then(HostActionValue::render_operand);
                if let (Some(label), Some(HostActionValue::Bytes(bytes))) = (&rendered, value) {
                    buffer(label, bytes);
                }
                out.push_str(rendered.as_deref().unwrap_or(&key));
                at += key.len();
                continue;
            }
            if quoted
                && ch == '\\'
                && let Some(escaped) = rest[1..].chars().next()
            {
                out.push(ch);
                out.push(escaped);
                at += 1 + escaped.len_utf8();
                continue;
            }
            if ch == '"' {
                quoted = !quoted;
            }
            out.push(ch);
            at += ch.len_utf8();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_preview_is_not_used_as_the_host_call_buffer() {
        let mut r = CallResults::default();
        let data = vec![7; 4300];
        r.push("Echo()".into(), Some(HostActionValue::Bytes(data.clone())));
        let mut captured = None;
        let text = r.substitute_with_buffers("Inspect(Echo())", |_, bytes| captured = Some(bytes));
        assert!(text.contains("preview="));
        assert_eq!(captured, Some(data));
    }

    #[test]
    fn replacements_skip_literals_members_and_longer_identifiers() {
        let mut r = CallResults::default();
        r.push("F()".into(), Some(HostActionValue::Scalar(1.0)));
        r.push("F()".into(), Some(HostActionValue::Scalar(2.0)));
        assert_eq!(
            r.substitute(r#"Show("F()", other.F(), AF(), F(), F())"#),
            r#"Show("F()", other.F(), AF(), 1, 2)"#
        );
    }
}
