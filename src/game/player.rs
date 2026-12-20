use serde::{Deserialize, Serialize};

/// 稳定的选手标识。运行期间不会因姓名修改或列表移动而变化。
pub type PlayerId = u32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub initial_lives: i32,
    pub current_lives: i32,
    pub position: String,
    pub table_id: Option<i32>,
    pub wins: u32,
    pub losses: u32,
    pub streak: u32,
    pub max_streak: u32,
}

impl Player {
    pub fn new(id: PlayerId, name: impl Into<String>, initial_lives: i32) -> Self {
        Self {
            id,
            name: name.into(),
            initial_lives,
            current_lives: initial_lives,
            position: "场外候补".to_string(),
            table_id: None,
            wins: 0,
            losses: 0,
            streak: 0,
            max_streak: 0,
        }
    }

    #[allow(dead_code)]
    pub fn lose_life(&mut self) -> bool {
        if self.current_lives > 0 {
            self.current_lives -= 1;
            true
        } else {
            false
        }
    }

    pub fn is_eliminated(&self) -> bool {
        self.current_lives <= 0
    }

    pub fn win_match(&mut self) {
        self.wins += 1;
        self.streak += 1;
        if self.streak > self.max_streak {
            self.max_streak = self.streak;
        }
    }

    pub fn lose_match(&mut self) {
        self.losses += 1;
        self.streak = 0;
    }

    /// 原始胜率（未四舍五入），用于排序。
    pub fn raw_win_rate(&self) -> f64 {
        let total = self.wins + self.losses;
        if total == 0 {
            0.0
        } else {
            self.wins as f64 / total as f64
        }
    }

    /// 与原版 `win_rate` 属性一致：保留两位小数。
    pub fn win_rate(&self) -> f64 {
        (self.raw_win_rate() * 100.0).round() / 100.0
    }

    /// 原版界面/CSV 中显示的百分比整数文案，例如 `67%`。
    pub fn win_rate_text(&self) -> String {
        format!("{}%", (self.win_rate() * 100.0).round() as i64)
    }
}

/// 核心数据统计表的排序字段。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatsSortField {
    MaxStreak,
    Streak,
    Wins,
    Losses,
    WinRate,
}

impl StatsSortField {
    pub fn label(self) -> &'static str {
        match self {
            Self::MaxStreak => "最大连胜",
            Self::Streak => "当前连胜",
            Self::Wins => "胜场数",
            Self::Losses => "负场数",
            Self::WinRate => "胜率",
        }
    }
}

/// 玩家快照，字段与 Python 版状态文件一致。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerSnapshot {
    pub name: String,
    pub initial_lives: i32,
    pub current_lives: i32,
    #[serde(default)]
    pub position: String,
    #[serde(default)]
    pub table_id: Option<i32>,
    #[serde(default)]
    pub wins: u32,
    #[serde(default)]
    pub losses: u32,
    #[serde(default)]
    pub streak: u32,
    #[serde(default)]
    pub max_streak: u32,
}

impl PlayerSnapshot {
    pub fn from_player(p: &Player) -> Self {
        Self {
            name: p.name.clone(),
            initial_lives: p.initial_lives,
            current_lives: p.current_lives,
            position: p.position.clone(),
            table_id: p.table_id,
            wins: p.wins,
            losses: p.losses,
            streak: p.streak,
            max_streak: p.max_streak,
        }
    }

    pub fn into_player(self, id: PlayerId) -> Player {
        Player {
            id,
            name: self.name,
            initial_lives: self.initial_lives,
            current_lives: self.current_lives,
            position: self.position,
            table_id: self.table_id,
            wins: self.wins,
            losses: self.losses,
            streak: self.streak,
            max_streak: self.max_streak,
        }
    }
}

/// 按统计列排序选手 ID。稳定排序，与原版 Python `sorted` 一致。
pub fn sorted_player_ids(
    players: &[Player],
    field: StatsSortField,
    reverse: bool,
) -> Vec<PlayerId> {
    let mut list: Vec<&Player> = players.iter().collect();
    list.sort_by(|a, b| {
        let ord = match field {
            StatsSortField::MaxStreak => a.max_streak.cmp(&b.max_streak),
            StatsSortField::Streak => a.streak.cmp(&b.streak),
            StatsSortField::Wins => a.wins.cmp(&b.wins),
            StatsSortField::Losses => a.losses.cmp(&b.losses),
            StatsSortField::WinRate => a
                .raw_win_rate()
                .partial_cmp(&b.raw_win_rate())
                .unwrap_or(std::cmp::Ordering::Equal),
        };
        if reverse { ord.reverse() } else { ord }
    });
    list.into_iter().map(|p| p.id).collect()
}
