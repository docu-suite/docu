use chrono::{Datelike, Duration, NaiveDate};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::env_defaults::{default_get_window, default_get_workspace, default_info_value};
use crate::env_value::EnvValue;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_random_replays_without_system_entropy() {
        let sequence = |env: &mut EmulationEnvironment| {
            (0..32)
                .map(|_| env.rand_between(-1000, 1000).text)
                .collect::<Vec<_>>()
        };
        let mut first = EmulationEnvironment::default();
        let expected = sequence(&mut first);
        assert_eq!(expected, sequence(&mut EmulationEnvironment::default()));
        first.set_rng_seed(0);
        assert_eq!(expected, sequence(&mut first));
        first.set_rng_seed(1);
        assert_ne!(expected, sequence(&mut first));

        let mut configured = EmulationEnvironment::new(EnvironmentConfig {
            rand_values: vec![0.25, 0.75],
            rand_default: 0.5,
            randbetween_values: vec![8, -5],
            ..EnvironmentConfig::default()
        });
        assert_eq!(configured.rand().text, "0.25");
        assert_eq!(configured.rand().text, "0.75");
        assert_eq!(configured.rand().text, "0.5");
        assert_eq!(configured.rand_between(1, 10).text, "8");
        assert_eq!(configured.rand_between(1, 10).text, "1");
    }
}

pub use crate::env_config::EnvironmentConfig;

#[derive(Clone, Debug)]
pub(crate) struct EmulationEnvironment {
    config: EnvironmentConfig,
    rng: StdRng,
    now_count: usize,
    rand_count: usize,
    randbetween_count: usize,
    input_count: usize,
    open_dialog_count: usize,
    save_dialog_count: usize,
    show_dialog_count: usize,
}

impl Default for EmulationEnvironment {
    fn default() -> Self {
        Self::new(EnvironmentConfig::default())
    }
}

impl EmulationEnvironment {
    pub(crate) fn new(config: EnvironmentConfig) -> Self {
        let rng = StdRng::seed_from_u64(config.rng_seed);
        Self {
            config,
            rng,
            now_count: 0,
            rand_count: 0,
            randbetween_count: 0,
            input_count: 0,
            open_dialog_count: 0,
            save_dialog_count: 0,
            show_dialog_count: 0,
        }
    }

    pub(crate) fn config(&self) -> &EnvironmentConfig {
        &self.config
    }

    pub(crate) fn set_rng_seed(&mut self, seed: u64) {
        self.config.rng_seed = seed;
        self.rng = StdRng::seed_from_u64(seed);
    }

    pub(crate) fn trace_enabled(&self) -> bool {
        self.config.trace
    }

    pub(crate) fn get_workspace(&self, number: usize) -> Option<EnvValue> {
        self.config
            .get_workspace_lists
            .get(&number)
            .cloned()
            .map(EnvValue::text_array)
            .or_else(|| {
                self.config
                    .get_workspace
                    .get(&number)
                    .map(|value| EnvValue::text(value.clone()))
            })
            .or_else(|| default_get_workspace(number).map(EnvValue::text))
    }

    pub(crate) fn get_window(
        &self,
        workbook: &str,
        sheet: &str,
        number: usize,
    ) -> Option<EnvValue> {
        // special case: environment checks may compare the active workbook
        // identity across GET.WINDOW(31), GET.WORKBOOK(16), GET.DOCUMENT(88),
        // and WINDOWS(); inconsistent values can corrupt generated names.
        // sha256: d727163d625801916093ef36fe820961ed4afe5df16b2b4a2ee1f845eeb2a30a
        if matches!(number, 1 | 30 | 31) {
            let value = if number == 31 {
                workbook.to_string()
            } else {
                format!("[{workbook}]{sheet}")
            };
            return Some(EnvValue::text(value));
        }
        self.config
            .get_window
            .get(&number)
            .map(|value| EnvValue::text(value.clone()))
            .or_else(|| default_get_window(number).map(EnvValue::text))
    }

    pub(crate) fn documents(&self, number: usize) -> EnvValue {
        EnvValue::text_array(
            self.config
                .documents
                .get(&number)
                .cloned()
                .unwrap_or_default(),
        )
    }

    pub(crate) fn get_document(
        &self,
        workbook: &str,
        sheet: &str,
        number: usize,
    ) -> Option<EnvValue> {
        if let Some(value) = self.config.get_document.get(&number) {
            return Some(EnvValue::text(value.clone()));
        }
        // special case: active-workbook identity probes can compare
        // GET.DOCUMENT(88) with GET.WINDOW(31), GET.WORKBOOK(16), and
        // INDEX(WINDOWS(),1).
        // sha256: d727163d625801916093ef36fe820961ed4afe5df16b2b4a2ee1f845eeb2a30a
        match number {
            // GET.DOCUMENT(2) returns the directory/folder path containing the
            // workbook. The emulator uses its deterministic current directory
            // unless a case config supplies a more specific workbook location.
            // https://xlladdins.github.io/Excel4Macros/get.document.html
            2 => Some(EnvValue::text(self.config.directory.clone())),
            76 => Some(EnvValue::text(format!("[{workbook}]{sheet}"))),
            88 => Some(EnvValue::text(workbook.to_string())),
            _ => None,
        }
    }

    pub(crate) fn get_workbook(&self, workbook: &str, number: usize) -> Option<EnvValue> {
        if let Some(value) = self.config.get_workbook.get(&number) {
            return Some(EnvValue::text(value.clone()));
        }
        // special case: active-workbook identity probes can compare
        // GET.WORKBOOK(16) with GET.DOCUMENT(88) and INDEX(WINDOWS(),1).
        // sha256: d727163d625801916093ef36fe820961ed4afe5df16b2b4a2ee1f845eeb2a30a
        if number == 16 {
            return Some(EnvValue::text(workbook.to_string()));
        }
        // GET.WORKBOOK(24) returns TRUE when unsaved changes exist. The
        // emulator defaults to a clean workbook unless a case overrides it.
        // https://learn.microsoft.com/en-us/answers/questions/4796489/get-workbook-help-in-macro-language-in-excel-2011
        (number == 24).then(|| EnvValue::text("FALSE"))
    }

    pub(crate) fn windows(&self, workbook: &str) -> EnvValue {
        // special case: active-workbook identity checks may read the first
        // WINDOWS() entry.
        // sha256: d727163d625801916093ef36fe820961ed4afe5df16b2b4a2ee1f845eeb2a30a
        EnvValue::text_array(vec![workbook.to_string()])
    }

    pub(crate) fn directory(&self) -> EnvValue {
        EnvValue::text(self.config.directory.clone())
    }

    pub(crate) fn info(&self, info_type: &str) -> Option<EnvValue> {
        let key = info_type.trim().to_ascii_lowercase();
        if let Some(value) = self.config.info.get(&key) {
            return Some(EnvValue::text(value.clone()));
        }
        default_info_value(&key, &self.config.directory)
    }

    pub(crate) fn dialog_box(&self) -> EnvValue {
        // special case: noninteractive analysis must not preserve modal dialog
        // calls as re-evaluable formulas inside SET.NAME-driven loops.
        // sha256: b6841194305eaa993aa2c540f9c4cf13f23358bb7e00fd960d881b0c11ca85ce
        EnvValue::number(self.config.dialog_box)
    }

    pub(crate) fn input(&mut self) -> EnvValue {
        let value = self
            .config
            .input_values
            .get(self.input_count)
            .cloned()
            .unwrap_or_else(|| self.config.input.clone());
        self.input_count += 1;
        EnvValue::text(value)
    }

    pub(crate) fn open_dialog(&mut self) -> EnvValue {
        let value = self
            .config
            .open_dialog_values
            .get(self.open_dialog_count)
            .cloned()
            .unwrap_or_else(|| self.config.open_dialog.clone());
        self.open_dialog_count += 1;
        EnvValue::text(value)
    }

    pub(crate) fn save_dialog(&mut self) -> EnvValue {
        let value = self
            .config
            .save_dialog_values
            .get(self.save_dialog_count)
            .cloned()
            .unwrap_or_else(|| self.config.save_dialog.clone());
        self.save_dialog_count += 1;
        EnvValue::text(value)
    }

    pub(crate) fn show_dialog(&mut self) -> EnvValue {
        let value = self
            .config
            .show_dialog_values
            .get(self.show_dialog_count)
            .cloned()
            .unwrap_or_else(|| self.config.show_dialog.clone());
        self.show_dialog_count += 1;
        EnvValue::text(value)
    }

    pub(crate) fn now(&mut self) -> EnvValue {
        let value = self
            .config
            .now_values
            .get(self.now_count)
            .copied()
            .unwrap_or_else(|| {
                self.config.now_start
                    + (self.now_count as f64 * self.config.now_step_seconds / 86_400.0)
            });
        self.now_count += 1;
        EnvValue::number(value)
    }

    pub(crate) fn today(&self) -> EnvValue {
        let value = self
            .config
            .now_values
            .first()
            .copied()
            .unwrap_or(self.config.now_start)
            .floor();
        EnvValue::number(value)
    }

    pub(crate) fn day(&self, serial: Option<f64>) -> Option<EnvValue> {
        if let Some(day) = self.config.day {
            return Some(EnvValue::number(day as f64));
        }
        let serial = serial?;
        let day = excel_serial_day(serial)?;
        Some(EnvValue::number(day as f64))
    }

    pub(crate) fn rand(&mut self) -> EnvValue {
        let value = self
            .config
            .rand_values
            .get(self.rand_count)
            .copied()
            .unwrap_or(self.config.rand_default);
        self.rand_count += 1;
        EnvValue::number(value)
    }

    pub(crate) fn rand_between(&mut self, low: i64, high: i64) -> EnvValue {
        let (min, max) = if low <= high {
            (low, high)
        } else {
            (high, low)
        };
        let value = self
            .config
            .randbetween_values
            .get(self.randbetween_count)
            .copied()
            .map(|value| value.clamp(min, max))
            .unwrap_or_else(|| self.rng.gen_range(min..=max));
        self.randbetween_count += 1;
        EnvValue::number(value as f64)
    }
}

fn excel_serial_day(serial: f64) -> Option<u32> {
    if !serial.is_finite() {
        return None;
    }
    let base = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let date = base.checked_add_signed(Duration::days(serial.floor() as i64))?;
    Some(date.day())
}
