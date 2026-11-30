use std::collections::BTreeMap;
use std::mem::{replace, take};

use super::HostActionBridge;

#[derive(Clone, Debug, Default)]
pub struct HostActionLocals {
    depth: usize,
    objects: BTreeMap<String, (String, Option<String>)>,
    aliases: BTreeMap<String, SlotAddress>,
    pub(super) scalars: BTreeMap<String, f64>,
    pub(super) strings: BTreeMap<String, String>,
    pub(super) bytes: BTreeMap<String, Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HostActionValue {
    Scalar(f64),
    String(String),
    Bytes(Vec<u8>),
    Object(String, Option<String>),
}

use HostActionValue as SlotValue;

impl HostActionValue {
    pub fn render_operand(&self) -> Option<String> {
        match self {
            Self::Scalar(n) => Some(super::render_adapter_number(*n)),
            Self::String(s) => Some(super::quote_vba_string(s)),
            Self::Bytes(b) => Some(super::render_host_bytes_literal(b)),
            Self::Object(..) => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum SlotAddress {
    Module(String),
    Local(usize, String),
}

pub(super) fn slot_key(name: &str) -> String {
    // A rendered call result may contain case-sensitive string literals.
    if name.contains('(') {
        name.to_owned()
    } else {
        name.to_ascii_lowercase()
    }
}

impl HostActionLocals {
    fn value(&self, name: &str) -> Option<SlotValue> {
        let key = slot_key(name);
        if let Some(s) = self.strings.get(&key) {
            Some(SlotValue::String(s.clone()))
        } else if let Some(n) = self.scalars.get(&key) {
            Some(SlotValue::Scalar(*n))
        } else {
            self.bytes
                .get(&key)
                .cloned()
                .map(SlotValue::Bytes)
                .or_else(|| {
                    self.objects
                        .get(&key)
                        .cloned()
                        .map(|(typ, source)| SlotValue::Object(typ, source))
                })
        }
    }

    fn argument_value(&self, expr: &str) -> Option<SlotValue> {
        let expr = super::strip_wrapping_parentheses(expr.trim());
        self.value(expr)
            .or_else(|| {
                super::evaluate_rendered_string_expr(expr, &self.strings, &self.scalars)
                    .map(SlotValue::String)
            })
            .or_else(|| {
                super::evaluate_rendered_numeric_expr(expr, &self.scalars).map(SlotValue::Scalar)
            })
    }

    fn store(&mut self, key: &str, value: Option<SlotValue>) {
        self.strings.remove(key);
        self.scalars.remove(key);
        self.bytes.remove(key);
        self.objects.remove(key);
        match value {
            Some(SlotValue::Scalar(n)) => {
                self.scalars.insert(key.into(), n);
            }
            Some(SlotValue::String(s)) => {
                self.strings.insert(key.into(), s);
            }
            Some(SlotValue::Bytes(b)) => {
                self.bytes.insert(key.into(), b);
            }
            Some(SlotValue::Object(typ, source)) => {
                self.objects.insert(key.into(), (typ, source));
            }
            None => {}
        }
    }

    fn attach(&mut self, name: &str, cell: SlotAddress, values: &BTreeMap<SlotAddress, SlotValue>) {
        let key = slot_key(name);
        self.store(&key, values.get(&cell).cloned());
        self.aliases.insert(key, cell);
    }
}

pub struct HostActionCheckpoint {
    locals: HostActionLocals,
    cells: BTreeMap<SlotAddress, SlotValue>,
}

impl HostActionBridge {
    pub fn checkpoint(&self) -> HostActionCheckpoint {
        HostActionCheckpoint {
            locals: self.locals.clone(),
            cells: self.cells.clone(),
        }
    }

    pub fn restore(&mut self, saved: HostActionCheckpoint) {
        self.locals = saved.locals;
        self.cells = saved.cells;
    }

    pub fn join(&mut self, other: HostActionCheckpoint) {
        self.locals
            .scalars
            .retain(|k, v| other.locals.scalars.get(k) == Some(v));
        self.locals
            .strings
            .retain(|k, v| other.locals.strings.get(k) == Some(v));
        self.locals
            .bytes
            .retain(|k, v| other.locals.bytes.get(k) == Some(v));
        self.locals
            .objects
            .retain(|k, v| other.locals.objects.get(k) == Some(v));
        self.cells.retain(|k, v| other.cells.get(k) == Some(v));
        self.locals
            .aliases
            .retain(|k, v| other.locals.aliases.get(k) == Some(v));
    }

    fn write_slot(&mut self, name: &str, value: Option<SlotValue>) {
        let key = slot_key(name);
        if let Some(cell) = self.locals.aliases.get(&key).cloned() {
            match &value {
                Some(v) => {
                    self.cells.insert(cell.clone(), v.clone());
                }
                None => {
                    self.cells.remove(&cell);
                }
            }
            let aliases: Vec<_> = self
                .locals
                .aliases
                .iter()
                .filter(|(k, c)| **k != key && **c == cell)
                .map(|(k, _)| k.clone())
                .collect();
            for alias in aliases {
                self.locals.store(&alias, value.clone());
            }
        }
        self.locals.store(&key, value);
    }

    pub fn bind_globals(&mut self, globals: &[(String, String)]) {
        for (name, addr) in globals {
            self.locals
                .attach(name, SlotAddress::Module(addr.clone()), &self.cells);
        }
    }

    pub fn enter_call(
        &mut self,
        inputs: &[(String, String)],
        references: &[(String, String)],
    ) -> HostActionLocals {
        let mut parent = take(&mut self.locals);
        self.locals.depth = parent.depth + 1;
        for (source, parameter) in inputs {
            self.locals
                .store(&slot_key(parameter), parent.argument_value(source));
        }
        for (source, parameter) in references {
            let key = slot_key(source);
            let cell = parent.aliases.get(&key).cloned().unwrap_or_else(|| {
                let cell = SlotAddress::Local(parent.depth, key.clone());
                if let Some(value) = parent.value(source) {
                    self.cells.insert(cell.clone(), value);
                }
                parent.aliases.insert(key, cell.clone());
                cell
            });
            self.locals.attach(parameter, cell, &self.cells);
        }
        parent
    }

    pub fn leave_call(
        &mut self,
        parent: HostActionLocals,
        result: Option<&str>,
    ) -> Option<HostActionValue> {
        let child = replace(&mut self.locals, parent);
        self.cells
            .retain(|addr, _| !matches!(addr,SlotAddress::Local(depth,_) if *depth==child.depth));
        let refresh: Vec<_> = self
            .locals
            .aliases
            .iter()
            .map(|(key, c)| (key.clone(), self.cells.get(c).cloned()))
            .collect();
        for (key, value) in refresh {
            self.locals.store(&key, value);
        }
        child.value(result?)
    }

    pub fn set_operand(&mut self, name: &str, value: HostActionValue) {
        self.write_slot(name, Some(value));
    }

    pub fn set_object(&mut self, name: &str, typ: String, source: Option<String>) {
        self.write_slot(name, Some(SlotValue::Object(typ, source)));
    }

    pub fn object(&self, name: &str) -> Option<&(String, Option<String>)> {
        self.locals.objects.get(&slot_key(name))
    }

    pub fn forget_value(&mut self, name: &str) {
        self.write_slot(name, None);
    }

    pub fn set_scalar(&mut self, name: impl Into<String>, value: f64) {
        self.write_slot(&name.into(), Some(SlotValue::Scalar(value)));
    }
    pub fn set_string(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.write_slot(&name.into(), Some(SlotValue::String(value.into())));
    }
    pub fn set_bytes(&mut self, name: impl Into<String>, value: Vec<u8>) {
        self.write_slot(&name.into(), Some(SlotValue::Bytes(value)));
    }
    pub fn bytes_operand(&self, expression: &str) -> Option<&[u8]> {
        let name = super::strip_wrapping_parentheses(expression.trim());
        self.locals.bytes.get(&slot_key(name)).map(Vec::as_slice)
    }

    pub fn string(&self, name: &str) -> Option<&str> {
        self.locals.strings.get(&slot_key(name)).map(String::as_str)
    }
}
