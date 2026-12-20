pub mod player;
pub mod record;
pub mod snapshot;
pub mod table;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

use chrono::{Duration, Local, NaiveDateTime};
use indexmap::IndexMap;
use rand::prelude::*;

use self::player::{Player, PlayerId, PlayerSnapshot, StatsSortField, sorted_player_ids};
use self::record::{MatchRecord, MatchRecordSnapshot};
use self::snapshot::{GameSnapshot, GameStatesFile};
use self::table::{Table, TableSnapshot};

pub const DEFAULT_STATE_FILE: &str = "game_states.json";
pub const DEFAULT_TABLE_PRIORITY: [i32; 9] = [2, 3, 4, 5, 6, 7, 8, 9, 1];
pub const DEFAULT_TABLE_CLOSE_ORDER: [i32; 9] = [1, 9, 8, 7, 6, 5, 4, 3, 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Setup,
    Running,
    Finished,
}

impl GameState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Running => "running",
            Self::Finished => "finished",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "running" => Self::Running,
            "finished" => Self::Finished,
            _ => Self::Setup,
        }
    }
}

pub struct Game {
    pub players: Vec<Player>,
    pub tables: Vec<Table>,
    pub outside_waiting: Vec<PlayerId>,
    pub eliminated: Vec<PlayerId>,
    pub game_state: GameState,
    pub winner: Option<PlayerId>,

    pub table_priority: Vec<i32>,
    pub table_close_order: Vec<i32>,

    pub tables_to_close: HashSet<i32>,
    pub closing_tables: HashSet<i32>,
    pub leftover_tables_queue: Vec<i32>,

    pub state_history: Vec<GameSnapshot>,
    pub current_state_index: i64,
    pub max_states: usize,

    pub match_records: Vec<MatchRecord>,
    pub initial_table_count: usize,
    pub game_name: String,

    /// 撤台完成通知，由界面读取后清空（不持久化）。
    pub pending_table_closures: Vec<(i32, String)>,

    next_player_id: PlayerId,
    state_file: PathBuf,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        Self::with_state_file(DEFAULT_STATE_FILE)
    }

    pub fn with_state_file(path: impl Into<PathBuf>) -> Self {
        Self {
            players: Vec::new(),
            tables: Vec::new(),
            outside_waiting: Vec::new(),
            eliminated: Vec::new(),
            game_state: GameState::Setup,
            winner: None,
            table_priority: DEFAULT_TABLE_PRIORITY.to_vec(),
            table_close_order: DEFAULT_TABLE_CLOSE_ORDER.to_vec(),
            tables_to_close: HashSet::new(),
            closing_tables: HashSet::new(),
            leftover_tables_queue: Vec::new(),
            state_history: Vec::new(),
            current_state_index: -1,
            max_states: 10_000,
            match_records: Vec::new(),
            initial_table_count: 9,
            game_name: String::new(),
            pending_table_closures: Vec::new(),
            next_player_id: 1,
            state_file: path.into(),
        }
    }

    // ------------------------------------------------------------------
    // 查询辅助
    // ------------------------------------------------------------------

    pub fn player(&self, player_id: PlayerId) -> Option<&Player> {
        self.players.iter().find(|player| player.id == player_id)
    }

    pub fn player_mut(&mut self, player_id: PlayerId) -> Option<&mut Player> {
        self.players
            .iter_mut()
            .find(|player| player.id == player_id)
    }

    #[allow(dead_code)]
    pub fn player_name(&self, player_id: Option<PlayerId>) -> String {
        player_id
            .and_then(|player_id| self.player(player_id))
            .map(|player| player.name.clone())
            .unwrap_or_default()
    }

    fn player_index(&self, player_id: PlayerId) -> Option<usize> {
        self.players
            .iter()
            .position(|player| player.id == player_id)
    }

    #[allow(dead_code)]
    fn player_id_by_name(&self, name: &str) -> Option<PlayerId> {
        self.players
            .iter()
            .find(|player| player.name == name)
            .map(|player| player.id)
    }

    fn table_index(&self, table_id: i32) -> Option<usize> {
        self.tables
            .iter()
            .position(|table| table.table_id == table_id)
    }

    pub fn get_table_by_id(&self, table_id: i32) -> Option<&Table> {
        self.tables.iter().find(|table| table.table_id == table_id)
    }

    fn set_position(&mut self, player_id: PlayerId, position: String, table_id: Option<i32>) {
        if let Some(player) = self.player_mut(player_id) {
            player.position = position;
            player.table_id = table_id;
        }
    }

    pub fn is_name_duplicate(&self, name: &str) -> bool {
        self.players.iter().any(|player| player.name == name)
    }

    pub fn get_active_tables_count(&self) -> usize {
        self.tables.iter().filter(|table| table.active).count()
    }

    pub fn get_remaining_players_count(&self) -> usize {
        self.players
            .iter()
            .filter(|player| !player.is_eliminated())
            .count()
    }

    pub fn take_table_closures(&mut self) -> Vec<(i32, String)> {
        std::mem::take(&mut self.pending_table_closures)
    }

    #[allow(dead_code)]
    pub fn get_table_players_info_by_id(&self, table_id: i32) -> String {
        match self.get_table_by_id(table_id) {
            Some(table) => self.get_table_players_info(table),
            None => "无选手".to_string(),
        }
    }

    /// 获取球台选手信息
    pub fn get_table_players_info(&self, table: &Table) -> String {
        let mut player_lines = Vec::new();
        if let Some(host) = table.host.and_then(|player_id| self.player(player_id)) {
            player_lines.push(format!(
                "擂主: {}({}/{})",
                host.name, host.current_lives, host.initial_lives
            ));
        }
        if let Some(challenger) = table
            .challenger
            .and_then(|player_id| self.player(player_id))
        {
            player_lines.push(format!(
                "挑战者: {}({}/{})",
                challenger.name, challenger.current_lives, challenger.initial_lives
            ));
        }
        for (index, player_id) in table.waiting.iter().enumerate() {
            if let Some(player) = self.player(*player_id) {
                player_lines.push(format!(
                    "候补{}: {}({}/{})",
                    index + 1,
                    player.name,
                    player.current_lives,
                    player.initial_lives
                ));
            }
        }
        if player_lines.is_empty() {
            "无选手".to_string()
        } else {
            player_lines.join("\n")
        }
    }

    // ------------------------------------------------------------------
    // 设置阶段
    // ------------------------------------------------------------------

    /// 根据选手数量计算需要的球台数量（原版规则保留，当前界面不自动减桌）。
    #[allow(dead_code)]
    pub fn calculate_required_tables(&self, player_count: usize) -> usize {
        match player_count {
            0..=1 => 0,
            2..=6 => 1,
            7..=10 => 2,
            11..=14 => 3,
            15..=17 => 4,
            18..=20 => 5,
            21..=24 => 6,
            25..=27 => 7,
            28..=31 => 8,
            _ => 9,
        }
    }

    pub fn setup_tables(&mut self, table_count: Option<usize>, table_ids: Option<Vec<i32>>) {
        let tables_to_use: Vec<i32> = if let Some(table_ids) = table_ids {
            table_ids
        } else {
            let count = table_count.unwrap_or(self.initial_table_count).clamp(1, 20);
            self.table_priority.iter().copied().take(count).collect()
        };
        self.initial_table_count = tables_to_use.len();
        self.tables = tables_to_use.into_iter().map(Table::new).collect();
    }

    pub fn add_player(&mut self, name: &str, initial_lives: i32) -> bool {
        if self.is_name_duplicate(name) {
            return false;
        }
        let player_id = self.next_player_id;
        self.next_player_id += 1;
        self.players
            .push(Player::new(player_id, name, initial_lives));
        true
    }

    pub fn remove_player(&mut self, index: usize) -> Option<Player> {
        if index < self.players.len() {
            Some(self.players.remove(index))
        } else {
            None
        }
    }

    /// 开始比赛。`table_ids` 为自定义桌号顺序时，同时决定球台优先顺序与撤台倒序。
    pub fn start_game(&mut self, table_ids: Option<Vec<i32>>, game_name: &str) -> bool {
        if self.players.len() < 2 {
            return false;
        }

        if !game_name.is_empty() {
            self.game_name = game_name.to_string();
        }

        // 允许在同一个 Game 实例上重新开赛：清空上一局残留的状态与统计。
        self.tables_to_close.clear();
        self.closing_tables.clear();
        self.leftover_tables_queue.clear();
        self.outside_waiting.clear();
        self.eliminated.clear();
        self.winner = None;
        self.state_history.clear();
        self.current_state_index = -1;
        self.match_records.clear();
        self.pending_table_closures.clear();
        for player in &mut self.players {
            player.current_lives = player.initial_lives;
            player.position = "场外候补".to_string();
            player.table_id = None;
            player.wins = 0;
            player.losses = 0;
            player.streak = 0;
            player.max_streak = 0;
        }

        if let Some(table_ids) = table_ids {
            if !table_ids.is_empty() {
                self.table_priority = table_ids.clone();
                self.table_close_order = table_ids.iter().rev().copied().collect();
                self.setup_tables(None, Some(table_ids));
            } else {
                self.setup_tables(Some(self.initial_table_count), None);
            }
        } else {
            self.setup_tables(Some(self.initial_table_count), None);
        }

        let mut random_generator = rand::thread_rng();
        self.players.shuffle(&mut random_generator);

        let player_ids: Vec<PlayerId> = self.players.iter().map(|player| player.id).collect();
        let table_len = self.tables.len();
        let mut table_index = 0usize;
        for (index, player_id) in player_ids.into_iter().enumerate() {
            if index < table_len * 3 {
                let waiting_empty = self.tables[table_index].waiting.is_empty();
                if waiting_empty && self.tables[table_index].host.is_none() {
                    self.tables[table_index].host = Some(player_id);
                    self.set_position(
                        player_id,
                        format!("{}号台擂主", self.tables[table_index].table_id),
                        Some(self.tables[table_index].table_id),
                    );
                } else if waiting_empty && self.tables[table_index].challenger.is_none() {
                    self.tables[table_index].challenger = Some(player_id);
                    self.set_position(
                        player_id,
                        format!("{}号台挑战者", self.tables[table_index].table_id),
                        Some(self.tables[table_index].table_id),
                    );
                } else {
                    self.tables[table_index].waiting.push(player_id);
                    self.set_position(
                        player_id,
                        format!("{}号台候补", self.tables[table_index].table_id),
                        Some(self.tables[table_index].table_id),
                    );
                }
                table_index = (table_index + 1) % table_len;
            } else {
                self.outside_waiting.push(player_id);
                self.set_position(player_id, "场外候补".to_string(), None);
            }
        }

        self.game_state = GameState::Running;
        self.save_state("初始状态");
        true
    }

    // ------------------------------------------------------------------
    // 撤台
    // ------------------------------------------------------------------

    /// 检查是否需要减少球台（自动减桌已禁用，仅清理已关闭球台的标记）。
    pub fn check_table_reduction(&mut self) {
        self.cleanup_closed_tables();
    }

    pub fn cleanup_closed_tables(&mut self) {
        let stale_table_ids: Vec<i32> = self
            .tables_to_close
            .iter()
            .copied()
            .filter(|table_id| {
                self.get_table_by_id(*table_id)
                    .map(|table| !table.active)
                    .unwrap_or(true)
            })
            .collect();
        for table_id in stale_table_ids {
            self.tables_to_close.remove(&table_id);
            self.closing_tables.remove(&table_id);
        }
    }

    pub fn can_close_table_immediately(&self, table: &Table) -> bool {
        table.host.is_none() && table.challenger.is_none() && table.waiting.is_empty()
    }

    pub fn close_table_immediately(&mut self, table_id: i32) {
        if let Some(table_slot) = self.table_index(table_id) {
            self.tables[table_slot].active = false;
        }
    }

    /// 手动标记球台进入撤台状态。
    pub fn manual_close_table(&mut self, table_id: i32) -> bool {
        let Some(table) = self.get_table_by_id(table_id) else {
            return false;
        };
        if !table.active {
            return false;
        }
        if self.tables_to_close.contains(&table_id) {
            return false;
        }
        if self.get_active_tables_count() <= 1 {
            return false;
        }
        let can_immediately = self.can_close_table_immediately(table);
        self.tables_to_close.insert(table_id);
        self.closing_tables.insert(table_id);
        if can_immediately {
            self.close_table_immediately(table_id);
            self.cleanup_closed_tables();
        }
        true
    }

    fn process_closing_table_after_elimination(&mut self, table_id: i32) {
        if !self.tables_to_close.contains(&table_id) {
            return;
        }
        let Some(table_slot) = self.table_index(table_id) else {
            return;
        };
        if !self.tables[table_slot].waiting.is_empty() {
            if self.tables[table_slot].challenger.is_none() {
                let player = self.tables[table_slot].waiting.remove(0);
                self.tables[table_slot].challenger = Some(player);
                self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
            } else if self.tables[table_slot].host.is_none() {
                let player = self.tables[table_slot].waiting.remove(0);
                self.tables[table_slot].host = Some(player);
                self.set_position(player, format!("{table_id}号台擂主"), Some(table_id));
            }
        }
        if self.can_finally_close_table(table_id) {
            self.finalize_table_closing(table_id);
        }
    }

    pub fn can_finally_close_table(&self, table_id: i32) -> bool {
        let Some(table) = self.get_table_by_id(table_id) else {
            return false;
        };
        (table.host.is_some() && table.challenger.is_none())
            || (table.host.is_none() && table.challenger.is_some())
    }

    pub fn finalize_table_closing(&mut self, table_id: i32) {
        let Some(table_slot) = self.table_index(table_id) else {
            return;
        };

        let players_info = self.get_table_players_info(&self.tables[table_slot]);
        self.pending_table_closures.push((table_id, players_info));

        let host = self.tables[table_slot].host.take();
        let challenger = self.tables[table_slot].challenger.take();
        let waiting: Vec<PlayerId> = std::mem::take(&mut self.tables[table_slot].waiting);
        self.tables[table_slot].active = false;

        let mut players_to_move: Vec<PlayerId> = Vec::new();
        if let Some(host_player) = host {
            players_to_move.push(host_player);
        }
        if let Some(challenger_player) = challenger {
            players_to_move.push(challenger_player);
        }
        players_to_move.extend(waiting);

        for player_id in players_to_move {
            let alive = self
                .player(player_id)
                .map(|player| player.current_lives > 0)
                .unwrap_or(false);
            if alive {
                self.outside_waiting.push(player_id);
                self.set_position(player_id, "场外候补".to_string(), None);
            } else {
                self.eliminated.push(player_id);
                self.set_position(player_id, "已淘汰".to_string(), None);
            }
        }

        self.tables_to_close.remove(&table_id);
        self.closing_tables.remove(&table_id);
    }

    // ------------------------------------------------------------------
    // 判负离场
    // ------------------------------------------------------------------

    fn record_match(&mut self, table_id: i32, winner: PlayerId, loser: PlayerId) {
        let Some(table_slot) = self.table_index(table_id) else {
            return;
        };
        let winner_role = if self.tables[table_slot].host == Some(winner) {
            "擂主"
        } else {
            "挑战者"
        };
        let loser_role = if self.tables[table_slot].host == Some(loser) {
            "擂主"
        } else {
            "挑战者"
        };

        let winner_name = self
            .player(winner)
            .map(|player| player.name.clone())
            .unwrap_or_default();
        let loser_name = self
            .player(loser)
            .map(|player| player.name.clone())
            .unwrap_or_default();

        let end_time: NaiveDateTime = Local::now().naive_local();
        let start_time = end_time - Duration::minutes(5);

        self.match_records.push(MatchRecord {
            table_id,
            player_name: winner_name,
            role: winner_role.to_string(),
            result: "胜者".to_string(),
            start_time,
            end_time,
        });
        self.match_records.push(MatchRecord {
            table_id,
            player_name: loser_name,
            role: loser_role.to_string(),
            result: "失败者".to_string(),
            start_time,
            end_time,
        });

        // 场外候补区第一个成为球台候补（撤台中的球台不补）
        let is_marked =
            self.tables_to_close.contains(&table_id) || self.closing_tables.contains(&table_id);
        let is_active = self.tables[table_slot].active;
        if !is_marked && is_active && !self.outside_waiting.is_empty() {
            let new_waiting_player = self.outside_waiting.remove(0);
            self.tables[table_slot].waiting.push(new_waiting_player);
            self.set_position(
                new_waiting_player,
                format!("{table_id}号台候补"),
                Some(table_id),
            );
        }
    }

    /// 判负离场：败者 HP-1，按原版顺序完成统计、轮转、补位与撤台处理。
    pub fn eliminate_player(&mut self, loser: PlayerId, table_id: i32) -> bool {
        if self.player_index(loser).is_none() {
            return false;
        }
        let Some(table_slot) = self.table_index(table_id) else {
            return false;
        };

        let was_host = self.tables[table_slot].host == Some(loser);
        let was_challenger = self.tables[table_slot].challenger == Some(loser);
        if !was_host && !was_challenger {
            return false;
        }
        if self
            .player(loser)
            .is_none_or(|player| player.is_eliminated())
        {
            return false;
        }

        let winner = if was_challenger {
            self.tables[table_slot].host
        } else if was_host {
            self.tables[table_slot].challenger
        } else {
            None
        };

        if let Some(winner) = winner {
            if let Some(winner_player) = self.player_mut(winner) {
                winner_player.win_match();
            }
            self.record_match(table_id, winner, loser);
        }
        if let Some(loser_player) = self.player_mut(loser) {
            loser_player.lose_match();
            loser_player.current_lives -= 1;
            if loser_player.current_lives <= 0 {
                loser_player.current_lives = 0;
            }
        }

        let is_eliminated = self
            .player(loser)
            .map(|player| player.current_lives <= 0)
            .unwrap_or(false);
        if is_eliminated {
            self.move_to_eliminated(loser, table_id);
        } else {
            self.move_to_waiting(loser, table_id);
        }

        self.check_table_reduction();

        if was_challenger {
            self.adjust_table_positions_after_challenger_elimination(table_id);
        } else if was_host {
            self.adjust_table_positions_after_host_elimination(table_id);
        }

        // 特殊情况：没有挑战者且没有候补，标记为需要关闭
        if let Some(table) = self.get_table_by_id(table_id)
            && table.challenger.is_none()
            && table.waiting.is_empty()
            && table.host.is_some()
            && !self.tables_to_close.contains(&table_id)
        {
            self.tables_to_close.insert(table_id);
            self.closing_tables.insert(table_id);
        }

        if self.tables_to_close.contains(&table_id) {
            self.process_closing_table_after_elimination(table_id);
        }

        self.fill_leftover_tables();

        if self.tables_to_close.contains(&table_id) {
            let (challenger_missing, host_present) = self
                .get_table_by_id(table_id)
                .map(|table| (table.challenger.is_none(), table.host.is_some()))
                .unwrap_or((false, false));
            if challenger_missing && host_present {
                self.finalize_table_closing(table_id);
            }
        }
        // 额外检查：如果球台没有挑战者且被标记为需要关闭，无论何时都关闭球台
        if self.tables_to_close.contains(&table_id)
            && self
                .get_table_by_id(table_id)
                .map(|table| table.challenger.is_none())
                .unwrap_or(false)
        {
            self.finalize_table_closing(table_id);
        }

        let loser_name = self
            .player(loser)
            .map(|player| player.name.clone())
            .unwrap_or_default();
        let description = format!("{table_id}号台: {loser_name} 判负离场");
        if self.game_state == GameState::Running {
            self.check_finished();
            self.save_state_after_action(&description);
        }
        true
    }

    pub fn adjust_table_positions_after_host_elimination(&mut self, table_id: i32) {
        let Some(table_slot) = self.table_index(table_id) else {
            return;
        };

        if let Some(challenger) = self.tables[table_slot].challenger.take() {
            self.tables[table_slot].host = Some(challenger);
            self.set_position(challenger, format!("{table_id}号台擂主"), Some(table_id));
        } else {
            self.tables[table_slot].host = None;
        }

        if !self.tables[table_slot].waiting.is_empty() {
            let player = self.tables[table_slot].waiting.remove(0);
            self.tables[table_slot].challenger = Some(player);
            self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
        }

        let can_fill = self.tables[table_slot].active
            && !self.tables_to_close.contains(&table_id)
            && !self.closing_tables.contains(&table_id);
        if can_fill
            && self.tables[table_slot].challenger.is_none()
            && !self.outside_waiting.is_empty()
        {
            let player = self.outside_waiting.remove(0);
            self.tables[table_slot].challenger = Some(player);
            self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
        }
    }

    pub fn adjust_table_positions_after_challenger_elimination(&mut self, table_id: i32) {
        let Some(table_slot) = self.table_index(table_id) else {
            return;
        };
        if !self.tables[table_slot].waiting.is_empty() {
            let player = self.tables[table_slot].waiting.remove(0);
            self.tables[table_slot].challenger = Some(player);
            self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
        } else {
            let can_fill = self.tables[table_slot].active
                && !self.tables_to_close.contains(&table_id)
                && !self.closing_tables.contains(&table_id);
            if can_fill && !self.outside_waiting.is_empty() {
                let player = self.outside_waiting.remove(0);
                self.tables[table_slot].challenger = Some(player);
                self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
            } else {
                self.tables[table_slot].challenger = None;
            }
        }
    }

    pub fn move_to_waiting(&mut self, player: PlayerId, table_id: i32) {
        self.remove_player_from_current_position(player, table_id);
        self.outside_waiting.push(player);
        self.set_position(player, "场外候补".to_string(), None);
    }

    pub fn move_to_eliminated(&mut self, player: PlayerId, table_id: i32) {
        self.remove_player_from_current_position(player, table_id);
        self.eliminated.push(player);
        self.set_position(player, "已淘汰".to_string(), None);
    }

    pub fn remove_player_from_current_position(&mut self, player: PlayerId, table_id: i32) {
        if let Some(table_slot) = self.table_index(table_id) {
            if self.tables[table_slot].host == Some(player) {
                self.tables[table_slot].host = None;
            } else if self.tables[table_slot].challenger == Some(player) {
                self.tables[table_slot].challenger = None;
            } else if let Some(waiting_index) = self.tables[table_slot]
                .waiting
                .iter()
                .position(|player_id| *player_id == player)
            {
                self.tables[table_slot].waiting.remove(waiting_index);
            }
        }
        self.outside_waiting
            .retain(|player_id| *player_id != player);
    }

    // ------------------------------------------------------------------
    // 弃赛 / 挑战者加入 / 逆天改命
    // ------------------------------------------------------------------

    /// 选手弃赛：HP 直接扣为 0，按所在位置（赛中/球台候补/场外候补）处理。
    pub fn player_quit(&mut self, player: PlayerId) -> bool {
        let Some(player_index) = self.player_index(player) else {
            return false;
        };
        if self.players[player_index].is_eliminated() {
            return false;
        }

        #[derive(Clone, Copy)]
        enum PlayerPlacement {
            Host(i32),
            Challenger(i32),
            TableWaiting(i32),
            OutsideWaiting,
        }

        let placement = self
            .tables
            .iter()
            .find_map(|table| {
                if table.host == Some(player) {
                    Some(PlayerPlacement::Host(table.table_id))
                } else if table.challenger == Some(player) {
                    Some(PlayerPlacement::Challenger(table.table_id))
                } else if table.waiting.contains(&player) {
                    Some(PlayerPlacement::TableWaiting(table.table_id))
                } else {
                    None
                }
            })
            .or_else(|| {
                self.outside_waiting
                    .contains(&player)
                    .then_some(PlayerPlacement::OutsideWaiting)
            });
        let Some(placement) = placement else {
            // 选手不在任何合法位置，直接拒绝，不清空 HP/战绩。
            return false;
        };
        if let PlayerPlacement::Host(table_id)
        | PlayerPlacement::Challenger(table_id)
        | PlayerPlacement::TableWaiting(table_id) = placement
            && self.table_index(table_id).is_none()
        {
            return false;
        }

        let old_hp = self.players[player_index].current_lives;
        self.players[player_index].current_lives = 0;
        self.players[player_index].lose_match();

        match placement {
            PlayerPlacement::Host(table_id) | PlayerPlacement::Challenger(table_id) => {
                let was_challenger = matches!(placement, PlayerPlacement::Challenger(_));
                let Some(table_slot) = self.table_index(table_id) else {
                    return false;
                };
                let winner = if was_challenger {
                    self.tables[table_slot].host
                } else {
                    self.tables[table_slot].challenger
                };

                if let Some(winner) = winner {
                    if let Some(winner_player) = self.player_mut(winner) {
                        winner_player.win_match();
                    }
                    self.record_match(table_id, winner, player);
                }

                self.move_to_eliminated(player, table_id);

                if was_challenger {
                    self.adjust_table_positions_after_challenger_elimination(table_id);
                } else {
                    self.adjust_table_positions_after_host_elimination(table_id);
                }

                self.check_table_reduction();

                if let Some(table) = self.get_table_by_id(table_id)
                    && table.challenger.is_none()
                    && table.waiting.is_empty()
                    && table.host.is_some()
                    && !self.tables_to_close.contains(&table_id)
                {
                    self.tables_to_close.insert(table_id);
                    self.closing_tables.insert(table_id);
                }

                if self.tables_to_close.contains(&table_id) {
                    self.process_closing_table_after_elimination(table_id);
                }

                self.fill_leftover_tables();

                if self.tables_to_close.contains(&table_id) {
                    let no_challenger = self
                        .get_table_by_id(table_id)
                        .map(|table| table.challenger.is_none())
                        .unwrap_or(false);
                    if no_challenger {
                        self.finalize_table_closing(table_id);
                    }
                }
            }
            PlayerPlacement::TableWaiting(table_id) => {
                self.remove_player_from_current_position(player, table_id);
                self.eliminated.push(player);
                self.set_position(player, "已淘汰".to_string(), None);

                let can_fill = self
                    .get_table_by_id(table_id)
                    .map(|table| {
                        table.active
                            && !self.tables_to_close.contains(&table_id)
                            && !self.closing_tables.contains(&table_id)
                    })
                    .unwrap_or(false);
                if !self.outside_waiting.is_empty() && can_fill {
                    let new_waiting_player = self.outside_waiting.remove(0);
                    if let Some(table_slot) = self.table_index(table_id) {
                        self.tables[table_slot].waiting.push(new_waiting_player);
                    }
                    self.set_position(
                        new_waiting_player,
                        format!("{table_id}号台候补"),
                        Some(table_id),
                    );
                }

                self.check_table_reduction();
                self.fill_leftover_tables();
            }
            PlayerPlacement::OutsideWaiting => {
                self.outside_waiting
                    .retain(|player_id| *player_id != player);
                self.eliminated.push(player);
                self.set_position(player, "已淘汰".to_string(), None);

                self.check_table_reduction();
                self.fill_leftover_tables();
            }
        }

        let name = self.players[player_index].name.clone();
        let description = format!("弃赛: {name} HP {old_hp}→0");
        if self.game_state == GameState::Running {
            self.check_finished();
            self.save_state_after_action(&description);
        }
        true
    }

    /// 新增挑战者，加入场外候补区尾部。
    pub fn add_challenger(&mut self, name: &str, hp: i32) -> Result<PlayerId, String> {
        if self.is_name_duplicate(name) {
            return Err(format!("选手名称\"{name}\"已存在"));
        }
        let player_id = self.next_player_id;
        self.next_player_id += 1;
        let mut new_player = Player::new(player_id, name, hp);
        new_player.position = "场外候补".to_string();
        self.players.push(new_player);
        self.outside_waiting.push(player_id);
        self.save_state(&format!("挑战者加入: {name}(HP:{hp})"));
        Ok(player_id)
    }

    /// 逆天改命：修改未淘汰选手的当前 HP。
    pub fn destiny_change(&mut self, player: PlayerId, new_hp: i32) -> Result<(), String> {
        let Some(existing) = self.player(player) else {
            return Err("未找到该选手！".to_string());
        };
        if existing.is_eliminated() {
            return Err("该选手已被淘汰，无法逆天改命！".to_string());
        }
        if new_hp < 1 || new_hp > existing.initial_lives {
            return Err(format!("生命值必须在 1-{} 之间！", existing.initial_lives));
        }
        if new_hp == existing.current_lives {
            return Err("生命值没有变化！".to_string());
        }
        let old_hp = existing.current_lives;
        let name = existing.name.clone();
        if let Some(target) = self.player_mut(player) {
            target.current_lives = new_hp;
        }
        self.save_state(&format!("逆天改命: {name} HP {old_hp}→{new_hp}"));
        Ok(())
    }

    // ------------------------------------------------------------------
    // 上场 / 轮转
    // ------------------------------------------------------------------

    /// 从已离场桌台队列头部以及所有活跃球台，尽可能安排场外候补选手上桌。
    pub fn fill_leftover_tables(&mut self) {
        while !self.leftover_tables_queue.is_empty() && !self.outside_waiting.is_empty() {
            let table_id = self.leftover_tables_queue[0];
            let Some(table_slot) = self.table_index(table_id) else {
                self.leftover_tables_queue.remove(0);
                continue;
            };
            if !self.tables[table_slot].active {
                self.leftover_tables_queue.remove(0);
                continue;
            }
            if self.tables_to_close.contains(&table_id) {
                self.leftover_tables_queue.remove(0);
                continue;
            }

            let host_needed = self.tables[table_slot].host.is_none();
            let challenger_needed = self.tables[table_slot].challenger.is_none();
            let waiting_needed = self.tables[table_slot].waiting.is_empty();
            if !host_needed && !challenger_needed && !waiting_needed {
                self.leftover_tables_queue.remove(0);
                continue;
            }

            let mut assigned = false;
            if host_needed && !self.outside_waiting.is_empty() {
                let player = self.outside_waiting.remove(0);
                self.tables[table_slot].host = Some(player);
                self.set_position(player, format!("{table_id}号台擂主"), Some(table_id));
                assigned = true;
            }
            if challenger_needed && !self.outside_waiting.is_empty() {
                let player = self.outside_waiting.remove(0);
                self.tables[table_slot].challenger = Some(player);
                self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
                assigned = true;
            }
            if waiting_needed && !self.outside_waiting.is_empty() {
                let player = self.outside_waiting.remove(0);
                self.tables[table_slot].waiting.push(player);
                self.set_position(player, format!("{table_id}号台候补"), Some(table_id));
                assigned = true;
            }

            let is_full = self.tables[table_slot].host.is_some()
                && self.tables[table_slot].challenger.is_some()
                && !self.tables[table_slot].waiting.is_empty();
            if !assigned || is_full {
                self.leftover_tables_queue.remove(0);
            }
        }

        if self.outside_waiting.is_empty() {
            return;
        }

        let table_ids: Vec<i32> = self.tables.iter().map(|table| table.table_id).collect();
        for table_id in table_ids {
            if self.outside_waiting.is_empty() {
                break;
            }
            let Some(table_slot) = self.table_index(table_id) else {
                continue;
            };
            if !self.tables[table_slot].active {
                continue;
            }
            if self.tables_to_close.contains(&table_id) || self.closing_tables.contains(&table_id) {
                continue;
            }
            let host_needed = self.tables[table_slot].host.is_none();
            let challenger_needed = self.tables[table_slot].challenger.is_none();
            let waiting_needed = self.tables[table_slot].waiting.is_empty();
            if !host_needed && !challenger_needed && !waiting_needed {
                continue;
            }
            if host_needed && !self.outside_waiting.is_empty() {
                let player = self.outside_waiting.remove(0);
                self.tables[table_slot].host = Some(player);
                self.set_position(player, format!("{table_id}号台擂主"), Some(table_id));
            }
            if challenger_needed && !self.outside_waiting.is_empty() {
                let player = self.outside_waiting.remove(0);
                self.tables[table_slot].challenger = Some(player);
                self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
            }
            if waiting_needed && !self.outside_waiting.is_empty() {
                let player = self.outside_waiting.remove(0);
                self.tables[table_slot].waiting.push(player);
                self.set_position(player, format!("{table_id}号台候补"), Some(table_id));
            }
        }
    }

    /// 原版自动模拟一场比赛（当前界面不调用，保留以完整移植模型）。
    #[allow(dead_code)]
    pub fn play_match(&mut self, table_id: i32) -> Option<(PlayerId, PlayerId)> {
        let table_slot = self.table_index(table_id)?;
        if !self.tables[table_slot].has_match() {
            return None;
        }
        let host = self.tables[table_slot].host?;
        let challenger = self.tables[table_slot].challenger?;
        let winner = if rand::random::<bool>() {
            host
        } else {
            challenger
        };
        let loser = if winner == host { challenger } else { host };

        if let Some(winner_player) = self.player_mut(winner) {
            winner_player.win_match();
        }
        if let Some(loser_player) = self.player_mut(loser) {
            loser_player.lose_match();
            loser_player.lose_life();
        }

        self.rotate_positions(table_id, winner, loser);

        let winner_name = self
            .player(winner)
            .map(|player| player.name.clone())
            .unwrap_or_default();
        let loser_name = self
            .player(loser)
            .map(|player| player.name.clone())
            .unwrap_or_default();
        self.save_state(&format!(
            "{table_id}号台比赛: {winner_name} 胜 {loser_name}"
        ));
        Some((winner, loser))
    }

    #[allow(dead_code)]
    fn rotate_positions(&mut self, table_id: i32, winner: PlayerId, loser: PlayerId) {
        let is_loser_eliminated = self
            .player(loser)
            .map(|player| player.is_eliminated())
            .unwrap_or(false);
        if is_loser_eliminated {
            self.eliminated.push(loser);
            self.set_position(loser, "已淘汰".to_string(), None);
        } else {
            self.outside_waiting.push(loser);
            self.set_position(loser, "场外候补".to_string(), None);
        }

        let Some(table_slot) = self.table_index(table_id) else {
            return;
        };
        self.tables[table_slot].host = Some(winner);
        self.set_position(winner, format!("{table_id}号台擂主"), Some(table_id));

        if !self.tables[table_slot].waiting.is_empty() {
            let player = self.tables[table_slot].waiting.remove(0);
            self.tables[table_slot].challenger = Some(player);
            self.set_position(player, format!("{table_id}号台挑战者"), Some(table_id));
        } else {
            self.tables[table_slot].challenger = None;
        }

        if !self.leftover_tables_queue.contains(&table_id)
            && !self.tables_to_close.contains(&table_id)
        {
            self.leftover_tables_queue.push(table_id);
        }

        if self.tables_to_close.contains(&table_id) && self.tables[table_slot].waiting.is_empty() {
            let is_winner_eliminated = self
                .player(winner)
                .map(|player| player.is_eliminated())
                .unwrap_or(false);
            if is_winner_eliminated {
                self.eliminated.push(winner);
                self.set_position(winner, "已淘汰".to_string(), None);
            } else {
                self.outside_waiting.push(winner);
                self.set_position(winner, "场外候补".to_string(), None);
            }
            self.tables[table_slot].host = None;
            self.tables[table_slot].challenger = None;
            self.tables[table_slot].active = false;
            self.tables_to_close.remove(&table_id);
            self.closing_tables.remove(&table_id);
            self.leftover_tables_queue
                .retain(|queued_table_id| *queued_table_id != table_id);
        }
    }

    /// 原版 `update`：在所有活跃球台模拟比赛并检查结束。
    #[allow(dead_code)]
    pub fn update(&mut self) {
        if self.game_state != GameState::Running {
            return;
        }
        self.check_table_reduction();
        let table_ids: Vec<i32> = self.tables.iter().map(|table| table.table_id).collect();
        for table_id in table_ids {
            if self
                .get_table_by_id(table_id)
                .map(|table| table.active && table.has_match())
                .unwrap_or(false)
            {
                self.play_match(table_id);
            }
        }
        self.fill_leftover_tables();
        self.check_finished();
    }

    /// 剩余人数 ≤1 时结束比赛并确定冠军。
    pub fn check_finished(&mut self) {
        let remaining = self.get_remaining_players_count();
        if remaining > 1 {
            return;
        }
        if self.game_state == GameState::Running
            || (self.game_state == GameState::Finished && self.winner.is_none() && remaining == 1)
        {
            self.game_state = GameState::Finished;
            self.winner = if remaining == 1 {
                self.players
                    .iter()
                    .find(|player| !player.is_eliminated())
                    .map(|player| player.id)
            } else {
                None
            };
        }
    }

    // ------------------------------------------------------------------
    // 状态历史与快照持久化
    // ------------------------------------------------------------------

    fn make_snapshot(&self, description: &str) -> GameSnapshot {
        let mut player_snapshots = IndexMap::new();
        for player in &self.players {
            player_snapshots.insert(player.name.clone(), PlayerSnapshot::from_player(player));
        }

        let mut table_snapshots = BTreeMap::new();
        for table in &self.tables {
            table_snapshots.insert(
                table.table_id,
                TableSnapshot {
                    table_id: table.table_id,
                    host: table
                        .host
                        .and_then(|player_id| self.player(player_id))
                        .map(|player| player.name.clone()),
                    challenger: table
                        .challenger
                        .and_then(|player_id| self.player(player_id))
                        .map(|player| player.name.clone()),
                    waiting: table
                        .waiting
                        .iter()
                        .filter_map(|player_id| self.player(*player_id))
                        .map(|player| player.name.clone())
                        .collect(),
                    active: table.active,
                },
            );
        }

        GameSnapshot {
            description: description.to_string(),
            timestamp: (self.state_history.len() + 1) as u64,
            players: player_snapshots,
            tables: table_snapshots,
            outside_waiting: self
                .outside_waiting
                .iter()
                .filter_map(|player_id| self.player(*player_id))
                .map(|player| player.name.clone())
                .collect(),
            eliminated: self
                .eliminated
                .iter()
                .filter_map(|player_id| self.player(*player_id))
                .map(|player| player.name.clone())
                .collect(),
            game_state: self.game_state.as_str().to_string(),
            winner: self
                .winner
                .and_then(|player_id| self.player(player_id))
                .map(|player| player.name.clone()),
            tables_to_close: self
                .tables_to_close
                .iter()
                .map(|table_id| (*table_id, true))
                .collect(),
            closing_tables: self
                .closing_tables
                .iter()
                .map(|table_id| (*table_id, true))
                .collect(),
            leftover_tables_queue: self.leftover_tables_queue.clone(),
            match_records: self
                .match_records
                .iter()
                .map(MatchRecordSnapshot::from_record)
                .collect(),
            initial_table_count: self.initial_table_count,
            game_name: self.game_name.clone(),
            table_priority: self.table_priority.clone(),
            table_close_order: self.table_close_order.clone(),
        }
    }

    pub fn save_state(&mut self, description: &str) {
        if self.game_state != GameState::Running {
            return;
        }
        self.push_state_snapshot(description);
    }

    /// 判负/弃赛后的状态保存：即使该操作导致比赛结束，也要记录最终快照（含 finished/winner）。
    fn save_state_after_action(&mut self, description: &str) {
        if self.game_state != GameState::Running && self.game_state != GameState::Finished {
            return;
        }
        self.push_state_snapshot(description);
    }

    fn push_state_snapshot(&mut self, description: &str) {
        let state = self.make_snapshot(description);

        let current_index = self.current_state_index;
        if current_index < self.state_history.len() as i64 - 1 {
            let keep_count = (current_index + 1).max(0) as usize;
            self.state_history.truncate(keep_count);
        }

        self.state_history.push(state);
        self.current_state_index = self.state_history.len() as i64 - 1;

        if self.state_history.len() > self.max_states {
            self.state_history.remove(0);
            self.current_state_index = self
                .current_state_index
                .min(self.state_history.len() as i64 - 1);
        }

        if let Err(error) = self.save_states_to_file() {
            eprintln!("自动保存状态失败: {error}");
        }
    }

    pub fn restore_state(&mut self, state_index: i64) -> bool {
        if state_index < 0 || state_index >= self.state_history.len() as i64 {
            return false;
        }
        let state = self.state_history[state_index as usize].clone();

        let mut name_to_player_id: HashMap<String, PlayerId> = HashMap::new();
        let mut players: Vec<Player> = Vec::new();
        for (index, player_snapshot) in state.players.values().enumerate() {
            let player_id = (index + 1) as PlayerId;
            name_to_player_id.insert(player_snapshot.name.clone(), player_id);
            players.push(player_snapshot.clone().into_player(player_id));
        }
        self.next_player_id = players.len() as PlayerId + 1;

        let mut tables: Vec<Table> = Vec::new();
        for table_snapshot in state.tables.values() {
            let mut table = Table::new(table_snapshot.table_id);
            table.active = table_snapshot.active;
            table.host = table_snapshot
                .host
                .as_ref()
                .and_then(|name| name_to_player_id.get(name).copied());
            table.challenger = table_snapshot
                .challenger
                .as_ref()
                .and_then(|name| name_to_player_id.get(name).copied());
            table.waiting = table_snapshot
                .waiting
                .iter()
                .filter_map(|name| name_to_player_id.get(name).copied())
                .collect();
            tables.push(table);
        }

        self.players = players;
        self.tables = tables;
        self.outside_waiting = state
            .outside_waiting
            .iter()
            .filter_map(|name| name_to_player_id.get(name).copied())
            .collect();
        self.eliminated = state
            .eliminated
            .iter()
            .filter_map(|name| name_to_player_id.get(name).copied())
            .collect();
        self.game_state = GameState::from_str(&state.game_state);
        self.winner = state
            .winner
            .as_ref()
            .and_then(|name| name_to_player_id.get(name).copied());
        self.tables_to_close = state.tables_to_close.keys().copied().collect();
        self.closing_tables = state.closing_tables.keys().copied().collect();
        self.leftover_tables_queue = state.leftover_tables_queue.clone();
        self.match_records = state
            .match_records
            .iter()
            .filter_map(|record| record.clone().into_record())
            .collect();
        self.initial_table_count = state.initial_table_count;
        self.game_name = state.game_name.clone();
        self.table_priority = state.table_priority.clone();
        self.table_close_order = state.table_close_order.clone();
        self.current_state_index = state_index;
        self.pending_table_closures.clear();

        self.check_table_reduction();
        self.check_finished();
        true
    }

    pub fn delete_future_states(&mut self) {
        if self.current_state_index < self.state_history.len() as i64 - 1 {
            let keep_count = (self.current_state_index + 1).max(0) as usize;
            self.state_history.truncate(keep_count);
        }
    }

    pub fn get_state_count(&self) -> usize {
        self.state_history.len()
    }

    pub fn get_current_state_index(&self) -> i64 {
        self.current_state_index
    }

    pub fn get_state_description(&self, state_index: i64) -> String {
        self.state_history
            .get(state_index as usize)
            .map(|state| state.description.clone())
            .unwrap_or_default()
    }

    pub fn save_states_to_file(&self) -> std::io::Result<()> {
        let file = GameStatesFile::from_state(
            &self.state_history,
            self.current_state_index,
            self.max_states,
        );
        file.save(&self.state_file)
    }

    pub fn load_states_from_file(&mut self) -> bool {
        let Some(file) = GameStatesFile::load(&self.state_file) else {
            return false;
        };
        if file.state_history.is_empty() {
            return false;
        }
        let last_index = file.state_history.len() as i64 - 1;
        let saved_index = if file.current_state_index >= 0 && file.current_state_index <= last_index
        {
            file.current_state_index
        } else {
            last_index
        };
        let previous_history = std::mem::replace(&mut self.state_history, file.state_history);
        let previous_max_states = std::mem::replace(&mut self.max_states, file.max_states);
        if self.restore_state(saved_index) {
            true
        } else {
            self.state_history = previous_history;
            self.max_states = previous_max_states;
            false
        }
    }

    /// 按当前排序字段返回排序后的选手 ID。
    pub fn sorted_player_ids(&self, field: StatsSortField, reverse: bool) -> Vec<PlayerId> {
        sorted_player_ids(&self.players, field, reverse)
    }

    /// 结算页「选手统计排行」：按胜场数降序、负场数升序、最长连胜降序排列。
    pub fn finished_stats_ranked_ids(&self) -> Vec<PlayerId> {
        let mut ranked_players: Vec<&Player> = self.players.iter().collect();
        ranked_players.sort_by(|left, right| {
            right
                .wins
                .cmp(&left.wins)
                .then_with(|| left.losses.cmp(&right.losses))
                .then_with(|| right.max_streak.cmp(&left.max_streak))
                .then_with(|| left.id.cmp(&right.id))
        });
        ranked_players.into_iter().map(|player| player.id).collect()
    }

    /// 结算页「淘汰顺序排行」：冠军第一，其后按淘汰时间倒序（越晚淘汰名次越高），
    /// 最后补充未出现在淘汰列表中的剩余选手。
    pub fn elimination_ranked_ids(&self) -> Vec<PlayerId> {
        let mut ranked = Vec::new();
        let mut seen_ids = HashSet::new();
        if let Some(winner_id) = self.winner
            && self.player(winner_id).is_some()
            && seen_ids.insert(winner_id)
        {
            ranked.push(winner_id);
        }
        for player_id in self.eliminated.iter().rev() {
            if self.player(*player_id).is_some() && seen_ids.insert(*player_id) {
                ranked.push(*player_id);
            }
        }
        for player in &self.players {
            if seen_ids.insert(player.id) {
                ranked.push(player.id);
            }
        }
        ranked
    }
}

#[cfg(test)]
mod tests;
