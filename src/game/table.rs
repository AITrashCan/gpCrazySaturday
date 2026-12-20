use serde::{Deserialize, Serialize};

use super::player::PlayerId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub table_id: i32,
    /// 擂主
    pub host: Option<PlayerId>,
    /// 挑战者
    pub challenger: Option<PlayerId>,
    /// 球台候补
    pub waiting: Vec<PlayerId>,
    pub active: bool,
}

impl Table {
    pub fn new(table_id: i32) -> Self {
        Self {
            table_id,
            host: None,
            challenger: None,
            waiting: Vec::new(),
            active: true,
        }
    }

    pub fn has_match(&self) -> bool {
        self.host.is_some() && self.challenger.is_some()
    }
}

/// 球台快照，选手以姓名保存，与 Python 版状态文件一致。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TableSnapshot {
    pub table_id: i32,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub challenger: Option<String>,
    #[serde(default)]
    pub waiting: Vec<String>,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}
