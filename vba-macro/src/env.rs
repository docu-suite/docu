use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct VbaEnvironmentConfig {
    pub trace: bool,
    pub today: NaiveDate,
    pub day: Option<u32>,
}

impl Default for VbaEnvironmentConfig {
    fn default() -> Self {
        Self {
            trace: false,
            today: NaiveDate::from_ymd_opt(2026, 6, 25)
                .expect("default VBA environment date is valid"),
            day: None,
        }
    }
}

impl VbaEnvironmentConfig {
    pub fn apply_assignment(&mut self, assignment: &str) -> Result<(), String> {
        let Some((key, value)) = assignment.split_once('=') else {
            return Err(format!(
                "VBA environment assignment must be KEY=VALUE: {assignment}"
            ));
        };
        let key = key.trim().to_ascii_lowercase().replace('-', "_");
        let value = value.trim().trim_matches('"');
        match key.as_str() {
            "trace" | "trace_environment" => self.trace = parse_bool(value)?,
            "day" => self.day = Some(parse_u32(value)?),
            "today" | "date" => self.today = parse_date(value)?,
            _ => return Err(format!("unknown VBA environment assignment key: {key}")),
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct VbaEnvironment {
    config: VbaEnvironmentConfig,
}

impl Default for VbaEnvironment {
    fn default() -> Self {
        Self::new(VbaEnvironmentConfig::default())
    }
}

impl VbaEnvironment {
    pub fn new(config: VbaEnvironmentConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &VbaEnvironmentConfig {
        &self.config
    }

    pub fn trace_enabled(&self) -> bool {
        self.config.trace
    }

    pub fn date_text(&self) -> String {
        format_vba_date(self.config.today)
    }

    pub fn day(&self) -> u32 {
        self.config.day.unwrap_or_else(|| self.config.today.day())
    }

    pub fn month(&self) -> u32 {
        self.config.today.month()
    }

    pub fn year(&self) -> i32 {
        self.config.today.year()
    }

    pub fn weekday(&self, first_day_of_week: Option<f64>) -> u32 {
        let first_day = first_day_of_week.unwrap_or(1.0).round() as i32;
        let sunday_based = self.config.today.weekday().number_from_sunday() as i32;
        let value = match first_day {
            // vbMonday.
            2 => self.config.today.weekday().number_from_monday() as i32,
            // vbTuesday..vbSaturday are rare in malware, but the rotation is
            // deterministic and follows VBA's 1..7 weekday return domain.
            3..=7 => ((sunday_based - first_day).rem_euclid(7)) + 1,
            _ => sunday_based,
        };
        value as u32
    }
}

fn format_vba_date(date: NaiveDate) -> String {
    format!("{:02}.{:02}.{:04}", date.day(), date.month(), date.year())
}

fn parse_bool(value: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => Err(format!("invalid boolean VBA environment value `{value}`")),
    }
}

fn parse_u32(value: &str) -> Result<u32, String> {
    value
        .trim()
        .parse::<u32>()
        .map_err(|error| format!("invalid integer VBA environment value `{value}`: {error}"))
}

fn parse_date(value: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(value, "%d.%m.%Y")
        .or_else(|_| NaiveDate::parse_from_str(value, "%Y-%m-%d"))
        .map_err(|error| format!("invalid VBA environment date `{value}`: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_vba_environment_is_deterministic() {
        let environment = VbaEnvironment::default();

        assert_eq!(environment.date_text(), "25.06.2026");
        assert_eq!(environment.day(), 25);
        assert_eq!(environment.month(), 6);
        assert_eq!(environment.year(), 2026);
        assert_eq!(environment.weekday(None), 5);
        assert_eq!(environment.weekday(Some(2.0)), 4);
    }

    #[test]
    fn config_accepts_day_trace_and_today_assignments() {
        let mut config = VbaEnvironmentConfig::default();
        config.apply_assignment("trace=true").unwrap();
        config.apply_assignment("day=7").unwrap();
        config.apply_assignment("today=01.02.2024").unwrap();
        let environment = VbaEnvironment::new(config);

        assert!(environment.trace_enabled());
        assert_eq!(environment.date_text(), "01.02.2024");
        assert_eq!(environment.day(), 7);
        assert_eq!(environment.month(), 2);
        assert_eq!(environment.year(), 2024);
    }
}
