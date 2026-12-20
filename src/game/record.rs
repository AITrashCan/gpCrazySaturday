use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct MatchRecord {
    pub table_id: i32,
    pub player_name: String,
    /// "擂主" or "挑战者"
    pub role: String,
    /// "胜者" or "失败者"
    pub result: String,
    pub start_time: NaiveDateTime,
    pub end_time: NaiveDateTime,
}

impl MatchRecord {
    #[allow(dead_code)]
    pub fn duration(&self) -> i64 {
        (self.end_time - self.start_time).num_seconds()
    }
}

/// Python `datetime.isoformat()` 兼容格式（无时区、微秒）。
pub fn format_python_datetime(date_time: &NaiveDateTime) -> String {
    date_time.format("%Y-%m-%dT%H:%M:%S%.6f").to_string()
}

/// 兼容原版无时区 ISO 字符串，同时容忍带时区/无微秒格式。
pub fn parse_python_datetime(value: &str) -> Option<NaiveDateTime> {
    if let Ok(date_time) = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f") {
        return Some(date_time);
    }
    if let Ok(date_time) = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
        return Some(date_time);
    }
    if let Ok(date_time) = chrono::DateTime::parse_from_rfc3339(value) {
        return Some(date_time.naive_local());
    }
    None
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchRecordSnapshot {
    pub table_id: i32,
    pub player_name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub result: String,
    #[serde(default)]
    pub start_time: String,
    #[serde(default)]
    pub end_time: String,
}

impl MatchRecordSnapshot {
    pub fn from_record(record: &MatchRecord) -> Self {
        Self {
            table_id: record.table_id,
            player_name: record.player_name.clone(),
            role: record.role.clone(),
            result: record.result.clone(),
            start_time: format_python_datetime(&record.start_time),
            end_time: format_python_datetime(&record.end_time),
        }
    }

    pub fn into_record(self) -> Option<MatchRecord> {
        let start_time = parse_python_datetime(&self.start_time)?;
        let end_time = parse_python_datetime(&self.end_time)?;
        Some(MatchRecord {
            table_id: self.table_id,
            player_name: self.player_name,
            role: self.role,
            result: self.result,
            start_time,
            end_time,
        })
    }
}
