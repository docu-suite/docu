use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EnvironmentConfig {
    pub trace: bool,
    pub day: Option<u32>,
    pub now_start: f64,
    pub now_step_seconds: f64,
    pub now_values: Vec<f64>,
    pub rand_default: f64,
    pub rand_values: Vec<f64>,
    pub randbetween_values: Vec<i64>,
    pub rng_seed: u64,
    pub get_workspace: BTreeMap<usize, String>,
    pub get_workspace_lists: BTreeMap<usize, Vec<String>>,
    pub get_window: BTreeMap<usize, String>,
    pub get_workbook: BTreeMap<usize, String>,
    pub get_document: BTreeMap<usize, String>,
    pub documents: BTreeMap<usize, Vec<String>>,
    pub info: BTreeMap<String, String>,
    pub directory: String,
    pub dialog_box: f64,
    pub input: String,
    pub input_values: Vec<String>,
    pub open_dialog: String,
    pub open_dialog_values: Vec<String>,
    pub save_dialog: String,
    pub save_dialog_values: Vec<String>,
    pub show_dialog: String,
    pub show_dialog_values: Vec<String>,
}

impl Default for EnvironmentConfig {
    fn default() -> Self {
        Self {
            trace: false,
            day: None,
            now_start: 45_000.0,
            now_step_seconds: 2.0,
            now_values: Vec::new(),
            rand_default: 0.5,
            rand_values: Vec::new(),
            randbetween_values: Vec::new(),
            rng_seed: 0,
            get_workspace: BTreeMap::new(),
            get_workspace_lists: BTreeMap::new(),
            get_window: BTreeMap::new(),
            get_workbook: BTreeMap::new(),
            get_document: BTreeMap::new(),
            documents: BTreeMap::new(),
            info: BTreeMap::new(),
            directory: r"C:\Users\user\Documents".to_string(),
            dialog_box: 4.0,
            input: "False".to_string(),
            input_values: Vec::new(),
            open_dialog: "False".to_string(),
            open_dialog_values: Vec::new(),
            save_dialog: "False".to_string(),
            save_dialog_values: Vec::new(),
            show_dialog: "False".to_string(),
            show_dialog_values: Vec::new(),
        }
    }
}

impl EnvironmentConfig {
    pub fn apply_assignment(&mut self, assignment: &str) -> Result<(), String> {
        let Some((key, value)) = assignment.split_once('=') else {
            return Err(format!(
                "environment assignment must be KEY=VALUE: {assignment}"
            ));
        };
        let key = key.trim().to_ascii_lowercase().replace('-', "_");
        let value = value.trim();
        match key.as_str() {
            "trace" | "trace_environment" => self.trace = parse_bool(value)?,
            "day" => self.day = Some(parse_u32(value)?),
            "now" | "now_start" => self.now_start = parse_f64(value)?,
            "now_step_seconds" => self.now_step_seconds = parse_f64(value)?,
            "now_values" => self.now_values = parse_f64_list(value)?,
            "rand" | "rand_default" => self.rand_default = parse_f64(value)?,
            "rand_values" => self.rand_values = parse_f64_list(value)?,
            "randbetween_values" => self.randbetween_values = parse_i64_list(value)?,
            "rng_seed" => self.rng_seed = parse_u64(value)?,
            "directory" => self.directory = unquote(value).to_string(),
            "dialog_box" | "dialog" | "dialog_result" => self.dialog_box = parse_f64(value)?,
            "input" | "input_default" => self.input = unquote(value).to_string(),
            "input_values" => self.input_values = parse_string_list(value),
            "open_dialog" | "open_dialog_default" => self.open_dialog = unquote(value).to_string(),
            "open_dialog_values" => self.open_dialog_values = parse_string_list(value),
            "save_dialog" | "save_dialog_default" => self.save_dialog = unquote(value).to_string(),
            "save_dialog_values" => self.save_dialog_values = parse_string_list(value),
            "show_dialog" | "show_dialog_default" => self.show_dialog = unquote(value).to_string(),
            "show_dialog_values" => self.show_dialog_values = parse_string_list(value),
            _ if key.starts_with("get_workspace.") => {
                let number = parse_usize(&key["get_workspace.".len()..])?;
                self.get_workspace
                    .insert(number, unquote(value).to_string());
            }
            _ if key.starts_with("get_workspace_list.") => {
                let number = parse_usize(&key["get_workspace_list.".len()..])?;
                self.get_workspace_lists
                    .insert(number, parse_string_list(value));
            }
            _ if key.starts_with("get_window.") => {
                let number = parse_usize(&key["get_window.".len()..])?;
                self.get_window.insert(number, unquote(value).to_string());
            }
            _ if key.starts_with("get_workbook.") => {
                let number = parse_usize(&key["get_workbook.".len()..])?;
                self.get_workbook.insert(number, unquote(value).to_string());
            }
            _ if key.starts_with("get_document.") => {
                let number = parse_usize(&key["get_document.".len()..])?;
                self.get_document.insert(number, unquote(value).to_string());
            }
            _ if key.starts_with("documents.") => {
                let number = parse_usize(&key["documents.".len()..])?;
                self.documents.insert(number, parse_string_list(value));
            }
            _ if key.starts_with("info.") => {
                let info_type = key["info.".len()..].trim().to_ascii_lowercase();
                if info_type.is_empty() {
                    return Err("empty INFO environment key".to_string());
                }
                self.info.insert(info_type, unquote(value).to_string());
            }
            _ => return Err(format!("unknown environment assignment key: {key}")),
        }
        Ok(())
    }
}

fn parse_bool(value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(format!("invalid boolean environment value: {value}")),
    }
}

fn parse_f64(value: &str) -> Result<f64, String> {
    unquote(value)
        .parse::<f64>()
        .map_err(|error| format!("invalid numeric environment value `{value}`: {error}"))
}

fn parse_i64(value: &str) -> Result<i64, String> {
    unquote(value)
        .parse::<i64>()
        .map_err(|error| format!("invalid integer environment value `{value}`: {error}"))
}

fn parse_u32(value: &str) -> Result<u32, String> {
    unquote(value)
        .parse::<u32>()
        .map_err(|error| format!("invalid day environment value `{value}`: {error}"))
}

fn parse_u64(value: &str) -> Result<u64, String> {
    unquote(value)
        .parse::<u64>()
        .map_err(|error| format!("invalid seed environment value `{value}`: {error}"))
}

fn parse_usize(value: &str) -> Result<usize, String> {
    unquote(value)
        .parse::<usize>()
        .map_err(|error| format!("invalid environment index `{value}`: {error}"))
}

fn parse_f64_list(value: &str) -> Result<Vec<f64>, String> {
    split_list(value).into_iter().map(parse_f64).collect()
}

fn parse_i64_list(value: &str) -> Result<Vec<i64>, String> {
    split_list(value).into_iter().map(parse_i64).collect()
}

fn parse_string_list(value: &str) -> Vec<String> {
    split_list(value)
        .into_iter()
        .map(|item| unquote(item).to_string())
        .collect()
}

fn split_list(value: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let mut start = 0;
    let mut quote = None;
    let mut escaped = false;
    for (index, ch) in value.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        match quote {
            Some(active) if ch == active => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == ',' => {
                let item = value[start..index].trim();
                if !item.is_empty() {
                    items.push(item);
                }
                start = index + ch.len_utf8();
            }
            None => {}
        }
    }
    let item = value[start..].trim();
    if !item.is_empty() {
        items.push(item);
    }
    items
}

fn unquote(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            value
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
        .unwrap_or(value)
}
