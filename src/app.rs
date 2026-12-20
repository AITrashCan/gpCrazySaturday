use std::collections::HashSet;
use std::path::Path;

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;

use crate::export;
use crate::fixed_participants::{FixedParticipant, FixedParticipantManager};
use crate::game::GameState;
use crate::game::player::{PlayerId, StatsSortField};
use crate::game::{DEFAULT_STATE_FILE, Game};

pub const HP_MIN: i32 = 2;
pub const HP_MAX: i32 = 12;
pub const MIN_TABLES: i32 = 1;
pub const MAX_TABLES: i32 = 20;

/// 原版 gui.py 中的示例选手列表（测试模式 / 无选手时重新开始使用）。
pub const EXAMPLE_PLAYERS: [(&str, i32); 34] = [
    ("张三", 2),
    ("李四", 3),
    ("王五", 2),
    ("赵六", 3),
    ("钱七", 2),
    ("孙八", 3),
    ("周九", 2),
    ("吴十", 3),
    ("郑十一", 2),
    ("王十二", 3),
    ("李十三", 2),
    ("赵十四", 3),
    ("钱十五", 2),
    ("孙十六", 3),
    ("周十七", 2),
    ("吴十八", 3),
    ("郑十九", 2),
    ("王二十", 3),
    ("李二十一", 2),
    ("赵二十二", 3),
    ("钱二十三", 2),
    ("孙二十四", 3),
    ("周二十五", 2),
    ("吴二十六", 3),
    ("郑二十七", 2),
    ("王二十八", 3),
    ("李二十九", 2),
    ("赵三十", 3),
    ("钱三十一", 2),
    ("孙三十二", 3),
    ("周三十三", 2),
    ("吴三十四", 3),
    ("郑三十五", 2),
    ("王三十六", 3),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Setup,
    Game,
    Finished,
    FixedParticipants,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarTab {
    #[default]
    OutsideWaiting,
    Eliminated,
    MatchRecords,
    Stats,
}

impl SidebarTab {
    pub const ALL: [SidebarTab; 4] = [
        Self::OutsideWaiting,
        Self::Eliminated,
        Self::MatchRecords,
        Self::Stats,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::OutsideWaiting => 0,
            Self::Eliminated => 1,
            Self::MatchRecords => 2,
            Self::Stats => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OutsideWaiting => "场外候补区",
            Self::Eliminated => "已淘汰选手区",
            Self::MatchRecords => "对局详情",
            Self::Stats => "核心数据",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FinishedLeaderboard {
    #[default]
    Stats,
    EliminationOrder,
}

impl FinishedLeaderboard {
    pub fn title(self) -> &'static str {
        match self {
            Self::Stats => "选手统计排行",
            Self::EliminationOrder => "淘汰顺序排行",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Warning,
    Info,
}

#[derive(Clone, Debug)]
pub enum ConfirmAction {
    Eliminate { player: PlayerId, table_id: i32 },
    CloseTable { table_id: i32 },
    DeleteFixed { name: String },
}

pub enum DialogState {
    Start {
        name: Entity<InputState>,
        order: Entity<InputState>,
        count: i32,
        error: SharedString,
    },
    EditPlayer {
        player: PlayerId,
        name: Entity<InputState>,
        hp: i32,
        error: SharedString,
    },
    Confirm {
        title: &'static str,
        message: SharedString,
        action: ConfirmAction,
        error: SharedString,
    },
    Destiny {
        player: Option<PlayerId>,
        hp: i32,
        error: SharedString,
    },
    Quit {
        player: Option<PlayerId>,
        error: SharedString,
    },
    Join {
        name: Entity<InputState>,
        hp: i32,
        error: SharedString,
    },
}

/// 姓名首字符必须是中文或 ASCII 大小写字母。
pub fn valid_name_start(name: &str) -> bool {
    let Some(first) = name.chars().next() else {
        return false;
    };
    matches!(first, '\u{4e00}'..='\u{9fff}' | 'A'..='Z' | 'a'..='z')
}

pub fn parse_table_ids(order: &str) -> Result<Vec<i32>, &'static str> {
    let parts: Vec<&str> = order
        .split(',')
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        return Err("请输入桌号");
    }
    parts
        .iter()
        .map(|part| part.parse::<i32>().map_err(|_| "桌号顺序只能包含数字"))
        .collect()
}

pub fn default_order_for_count(count: i32) -> Vec<i32> {
    let count = count.clamp(MIN_TABLES, MAX_TABLES) as usize;
    let mut table_ids = vec![2, 3, 4, 5, 6, 7, 8, 9, 1];
    if count > table_ids.len() {
        table_ids.extend(10..10 + (count - table_ids.len()) as i32);
    }
    table_ids.truncate(count);
    table_ids
}

pub fn make_input(
    window: &mut Window,
    cx: &mut App,
    placeholder: &str,
    value: Option<&str>,
) -> Entity<InputState> {
    let placeholder = placeholder.to_string();
    let value = value.map(|v| v.to_string());
    cx.new(|cx| {
        let mut state = InputState::new(window, cx).placeholder(placeholder);
        if let Some(value) = value {
            state = state.default_value(value);
        }
        state
    })
}

fn input_value(input: &Entity<InputState>, cx: &App) -> String {
    input.read_with(cx, |state, _cx| state.value().trim().to_string())
}

fn focus_input(input: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    input.update(cx, |state, cx| state.focus(window, cx));
}

pub struct CrazySaturdayApp {
    pub game: Game,
    pub fixed: FixedParticipantManager,
    pub screen: Screen,
    pub active_tab: SidebarTab,
    pub stats_sort: StatsSortField,
    pub stats_reverse: bool,
    pub finished_leaderboard: FinishedLeaderboard,
    pub selected_player: Option<PlayerId>,
    pub selected_fixed: Option<SharedString>,
    pub dialog: Option<DialogState>,

    pub setup_name: Entity<InputState>,
    pub setup_hp: i32,
    pub test_mode: bool,

    pub fixed_name: Entity<InputState>,
    pub fixed_contact: Entity<InputState>,
    pub fixed_email: Entity<InputState>,
    pub fixed_address: Entity<InputState>,
    pub fixed_hp: i32,

    _subscriptions: Vec<Subscription>,
    dialog_subs: Vec<Subscription>,
}

impl CrazySaturdayApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let setup_name = make_input(window, cx, "输入选手姓名", None);
        let fixed_name = make_input(window, cx, "姓名（必填，1-20字）", None);
        let fixed_contact = make_input(window, cx, "联系方式（必填）", None);
        let fixed_email = make_input(window, cx, "邮箱", None);
        let fixed_address = make_input(window, cx, "家庭住址", None);

        let setup_sub = cx.subscribe_in(
            &setup_name,
            window,
            |this, _input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_setup_player(window, cx);
                }
            },
        );
        let fixed_inputs = [&fixed_name, &fixed_contact, &fixed_email, &fixed_address];
        let mut subscriptions = vec![setup_sub];
        for input in fixed_inputs {
            let fixed_sub = cx.subscribe_in(
                input,
                window,
                |this, _input, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.add_or_update_fixed(window, cx);
                    }
                },
            );
            subscriptions.push(fixed_sub);
        }

        Self {
            game: Game::new(),
            fixed: FixedParticipantManager::default_file(),
            screen: Screen::Setup,
            active_tab: SidebarTab::OutsideWaiting,
            stats_sort: StatsSortField::MaxStreak,
            stats_reverse: true,
            finished_leaderboard: FinishedLeaderboard::default(),
            selected_player: None,
            selected_fixed: None,
            dialog: None,
            setup_name,
            setup_hp: 4,
            test_mode: false,
            fixed_name,
            fixed_contact,
            fixed_email,
            fixed_address,
            fixed_hp: 2,
            _subscriptions: subscriptions,
            dialog_subs: Vec::new(),
        }
    }

    // ------------------------------------------------------------------
    // 通用辅助
    // ------------------------------------------------------------------

    pub fn toast(
        &self,
        window: &mut Window,
        cx: &mut App,
        kind: ToastKind,
        message: impl Into<SharedString>,
    ) {
        let message = message.into();
        let note = match kind {
            ToastKind::Success => Notification::success(message),
            ToastKind::Error => Notification::error(message),
            ToastKind::Warning => Notification::warning(message),
            ToastKind::Info => Notification::info(message),
        };
        window.push_notification(note, cx);
    }

    pub fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.dialog_subs.clear();
        cx.notify();
    }

    fn set_dialog_error(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        let message = message.into();
        if let Some(dialog) = self.dialog.as_mut() {
            match dialog {
                DialogState::Start { error, .. }
                | DialogState::EditPlayer { error, .. }
                | DialogState::Confirm { error, .. }
                | DialogState::Destiny { error, .. }
                | DialogState::Quit { error, .. }
                | DialogState::Join { error, .. } => *error = message,
            }
        }
        cx.notify();
    }

    fn subscribe_dialog_enter(
        &mut self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
        kind: DialogSubmitKind,
    ) {
        let subscription = cx.subscribe_in(
            input,
            window,
            move |this, _input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit_dialog(kind, window, cx);
                }
            },
        );
        self.dialog_subs.push(subscription);
    }

    fn subscribe_dialog_change(
        &mut self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let subscription = cx.subscribe_in(
            input,
            window,
            |this, _input, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    if let Some(dialog) = this.dialog.as_mut() {
                        match dialog {
                            DialogState::Start { error, .. }
                            | DialogState::EditPlayer { error, .. }
                            | DialogState::Join { error, .. } => {
                                *error = SharedString::default();
                            }
                            DialogState::Confirm { .. }
                            | DialogState::Destiny { .. }
                            | DialogState::Quit { .. } => {}
                        }
                    }
                    cx.notify();
                }
            },
        );
        self.dialog_subs.push(subscription);
    }

    pub fn submit_dialog(
        &mut self,
        kind: DialogSubmitKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match kind {
            DialogSubmitKind::Start => self.submit_start_dialog(window, cx),
            DialogSubmitKind::EditPlayer => self.submit_edit_player(window, cx),
            DialogSubmitKind::Confirm => self.submit_confirm(window, cx),
            DialogSubmitKind::Destiny => self.submit_destiny(window, cx),
            DialogSubmitKind::Quit => self.submit_quit(window, cx),
            DialogSubmitKind::Join => self.submit_join(window, cx),
        }
    }

    // ------------------------------------------------------------------
    // 选手设置页
    // ------------------------------------------------------------------

    pub fn add_setup_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = input_value(&self.setup_name, cx);
        if name.is_empty() {
            self.toast(window, cx, ToastKind::Warning, "请输入选手姓名！");
            cx.notify();
            return;
        }
        if self.game.is_name_duplicate(&name) {
            self.toast(
                window,
                cx,
                ToastKind::Error,
                format!("选手'{name}'已存在，请使用不同的姓名！"),
            );
            cx.notify();
            return;
        }
        if !valid_name_start(&name) {
            self.toast(
                window,
                cx,
                ToastKind::Error,
                "姓名首字符必须是中文或大小写字母！",
            );
            cx.notify();
            return;
        }
        if self.game.add_player(&name, self.setup_hp) {
            let input = self.setup_name.clone();
            input.update(cx, |state, cx| {
                state.set_value("", window, cx);
                state.focus(window, cx);
            });
        }
        cx.notify();
    }

    pub fn delete_selected_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(player_id) = self.selected_player else {
            self.toast(window, cx, ToastKind::Warning, "请先选中要删除的选手！");
            cx.notify();
            return;
        };
        if let Some(index) = self
            .game
            .players
            .iter()
            .position(|player| player.id == player_id)
        {
            self.game.remove_player(index);
            self.selected_player = None;
        }
        cx.notify();
    }

    pub fn edit_selected_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(player_id) = self.selected_player else {
            self.toast(window, cx, ToastKind::Warning, "请先选中要编辑的选手！");
            cx.notify();
            return;
        };
        if self.game.player(player_id).is_none() {
            self.selected_player = None;
            cx.notify();
            return;
        }
        self.open_edit_player(player_id, window, cx);
    }

    pub fn set_test_mode(&mut self, checked: bool, cx: &mut Context<Self>) {
        self.test_mode = checked;
        self.game.players.clear();
        self.selected_player = None;
        if checked {
            for (name, hp) in EXAMPLE_PLAYERS {
                self.game.add_player(name, hp);
            }
        }
        cx.notify();
    }

    pub fn apply_fixed_to_setup(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(participant) = self.fixed.get_participant(name).cloned() else {
            return;
        };
        self.setup_hp = participant.initial_hp;
        let input = self.setup_name.clone();
        input.update(cx, |state, cx| {
            state.set_value(participant.name.clone(), window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    pub fn open_edit_player(
        &mut self,
        player_id: PlayerId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(player) = self.game.player(player_id) else {
            return;
        };
        let name = player.name.clone();
        let initial_lives = player.initial_lives;
        let input = make_input(window, cx, "选手姓名", Some(&name));
        self.dialog_subs.clear();
        self.subscribe_dialog_enter(&input, window, cx, DialogSubmitKind::EditPlayer);
        self.subscribe_dialog_change(&input, window, cx);
        focus_input(&input, window, cx);
        self.dialog = Some(DialogState::EditPlayer {
            player: player_id,
            name: input,
            hp: initial_lives,
            error: SharedString::default(),
        });
        cx.notify();
    }

    pub fn submit_edit_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let extracted = match self.dialog.as_ref() {
            Some(DialogState::EditPlayer {
                player, name, hp, ..
            }) => Some((*player, input_value(name, cx), *hp)),
            _ => None,
        };
        let Some((player_id, name, hp)) = extracted else {
            return;
        };
        if name.is_empty() {
            self.set_dialog_error("姓名不能为空！", cx);
            return;
        }
        if !valid_name_start(&name) {
            self.set_dialog_error("姓名首字符必须是中文或大小写字母！", cx);
            return;
        }
        if self
            .game
            .players
            .iter()
            .any(|player| player.id != player_id && player.name == name)
        {
            self.set_dialog_error(format!("选手'{name}'已存在！"), cx);
            return;
        }
        if !(HP_MIN..=HP_MAX).contains(&hp) {
            self.set_dialog_error(format!("HP值必须在{HP_MIN}-{HP_MAX}之间！"), cx);
            return;
        }
        let Some(player) = self.game.player_mut(player_id) else {
            self.set_dialog_error("未找到该选手！", cx);
            return;
        };
        player.name = name;
        player.initial_lives = hp;
        player.current_lives = hp;
        self.close_dialog(cx);
        self.toast(window, cx, ToastKind::Success, "选手信息已更新！");
    }

    // ------------------------------------------------------------------
    // 重新开始 / 开始比赛弹窗
    // ------------------------------------------------------------------

    pub fn open_start_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.game.players.len() < 2 {
            self.toast(window, cx, ToastKind::Warning, "至少需要2名选手！");
            cx.notify();
            return;
        }
        let name_input = make_input(window, cx, "请输入比赛名称", None);
        let order_input = make_input(
            window,
            cx,
            "用逗号分隔，如：2,3,4,5,6",
            Some("2,3,4,5,6,7,8,9,1"),
        );
        self.dialog_subs.clear();
        self.subscribe_dialog_enter(&name_input, window, cx, DialogSubmitKind::Start);
        self.subscribe_dialog_enter(&order_input, window, cx, DialogSubmitKind::Start);
        self.subscribe_dialog_change(&name_input, window, cx);
        self.subscribe_dialog_change(&order_input, window, cx);
        focus_input(&name_input, window, cx);
        self.dialog = Some(DialogState::Start {
            name: name_input,
            order: order_input,
            count: 9,
            error: SharedString::default(),
        });
        cx.notify();
    }

    pub fn adjust_start_count(&mut self, delta: i32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(DialogState::Start {
            order,
            count,
            error,
            ..
        }) = self.dialog.as_mut()
        else {
            return;
        };
        *count = (*count + delta).clamp(MIN_TABLES, MAX_TABLES);
        let new_count = *count;
        *error = SharedString::default();
        let order_input = order.clone();
        let text = default_order_for_count(new_count)
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        order_input.update(cx, |state, cx| state.set_value(text, window, cx));
        cx.notify();
    }

    pub fn submit_start_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let extracted = match self.dialog.as_ref() {
            Some(DialogState::Start {
                name, order, count, ..
            }) => Some((input_value(name, cx), input_value(order, cx), *count)),
            _ => None,
        };
        let Some((game_name, order_text, count)) = extracted else {
            return;
        };
        if game_name.is_empty() {
            self.set_dialog_error("比赛名称不能为空！", cx);
            return;
        }
        if order_text.is_empty() {
            self.set_dialog_error("请输入桌号顺序！", cx);
            return;
        }
        let table_ids = match parse_table_ids(&order_text) {
            Ok(table_ids) => table_ids,
            Err(error) => {
                self.set_dialog_error(format!("{error}！"), cx);
                return;
            }
        };
        if table_ids.len() != count as usize {
            self.set_dialog_error(
                format!("桌号数量({})与球桌数量({})不一致！", table_ids.len(), count),
                cx,
            );
            return;
        }
        let mut seen_table_ids = HashSet::new();
        if table_ids
            .iter()
            .any(|table_id| !seen_table_ids.insert(*table_id))
        {
            self.set_dialog_error("桌号顺序中存在重复的桌号！", cx);
            return;
        }
        if table_ids
            .iter()
            .any(|table_id| !(0..=99).contains(table_id))
        {
            self.set_dialog_error("桌号必须在0-99之间！", cx);
            return;
        }
        self.restart_game(game_name, table_ids, window, cx);
    }

    fn restart_game(
        &mut self,
        game_name: String,
        table_ids: Vec<i32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current_players: Vec<(String, i32)> = self
            .game
            .players
            .iter()
            .map(|player| (player.name.clone(), player.initial_lives))
            .collect();

        if Path::new(DEFAULT_STATE_FILE).exists() {
            match std::fs::remove_file(DEFAULT_STATE_FILE) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    eprintln!("删除旧状态文件失败: {error}");
                    self.toast(
                        window,
                        cx,
                        ToastKind::Warning,
                        format!("删除旧状态文件失败：{error}"),
                    );
                }
            }
        }

        let mut game = Game::new();
        if current_players.is_empty() {
            for (name, hp) in EXAMPLE_PLAYERS {
                game.add_player(name, hp);
            }
        } else {
            for (name, hp) in current_players {
                game.add_player(&name, hp);
            }
        }

        // start_game 内部的 save_state("初始状态") 已负责落盘
        let started = game.start_game(Some(table_ids), &game_name);

        self.game = game;
        self.selected_player = None;
        self.active_tab = SidebarTab::OutsideWaiting;
        self.stats_sort = StatsSortField::MaxStreak;
        self.stats_reverse = true;
        self.finished_leaderboard = FinishedLeaderboard::default();
        self.close_dialog(cx);
        if started {
            self.screen = if self.game.game_state == GameState::Finished {
                Screen::Finished
            } else {
                Screen::Game
            };
            self.toast(
                window,
                cx,
                ToastKind::Success,
                format!("比赛「{game_name}」已开始！"),
            );
        }
        cx.notify();
    }

    // ------------------------------------------------------------------
    // 历史状态 / 导出 / 页面切换
    // ------------------------------------------------------------------

    pub fn back_to_setup(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.dialog_subs.clear();
        self.selected_player = None;
        self.screen = Screen::Setup;
        cx.notify();
    }

    pub fn load_history_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.game.load_states_from_file() {
            self.selected_player = None;
            self.dialog = None;
            self.dialog_subs.clear();
            self.active_tab = SidebarTab::OutsideWaiting;
            self.finished_leaderboard = FinishedLeaderboard::default();
            self.screen = if self.game.game_state == GameState::Finished {
                Screen::Finished
            } else {
                Screen::Game
            };
            self.toast(window, cx, ToastKind::Success, "已加载历史状态！");
        } else {
            self.toast(
                window,
                cx,
                ToastKind::Warning,
                "没有找到历史状态文件，无法加载历史状态",
            );
        }
        cx.notify();
    }

    fn after_restore(&mut self, cx: &mut Context<Self>) {
        self.selected_player = None;
        self.dialog = None;
        self.dialog_subs.clear();
        self.finished_leaderboard = FinishedLeaderboard::default();
        self.screen = if self.game.game_state == GameState::Finished {
            Screen::Finished
        } else {
            Screen::Game
        };
        cx.notify();
    }

    pub fn history_prev(&mut self, cx: &mut Context<Self>) {
        let current = self.game.get_current_state_index();
        if current > 0 && self.game.restore_state(current - 1) {
            self.after_restore(cx);
        }
    }

    pub fn history_next(&mut self, cx: &mut Context<Self>) {
        let current = self.game.get_current_state_index();
        let count = self.game.get_state_count();
        if current < count as i64 - 1 && self.game.restore_state(current + 1) {
            self.after_restore(cx);
        }
    }

    pub fn enter_current_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.game.delete_future_states();
        match self.game.save_states_to_file() {
            Ok(()) => self.toast(
                window,
                cx,
                ToastKind::Success,
                "已进入当前状态，之后的状态已删除！",
            ),
            Err(error) => self.toast(
                window,
                cx,
                ToastKind::Error,
                format!("保存状态失败：{error}"),
            ),
        }
        self.selected_player = None;
        self.screen = if self.game.game_state == GameState::Finished {
            Screen::Finished
        } else {
            Screen::Game
        };
        cx.notify();
    }

    fn finish_export(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        result: Result<String, String>,
    ) {
        match result {
            Ok(filename) => self.toast(
                window,
                cx,
                ToastKind::Success,
                format!("成功导出到：{filename}"),
            ),
            Err(error) => self.toast(window, cx, ToastKind::Error, format!("导出失败：{error}")),
        }
        cx.notify();
    }

    pub fn export_match_records(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = chrono::Local::now().naive_local();
        let result = export::export_match_records(&self.game, &now, &export::current_dir());
        self.finish_export(window, cx, result);
    }

    pub fn export_streak_stats(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = chrono::Local::now().naive_local();
        let result = export::export_streak_stats(
            &self.game,
            self.stats_sort,
            self.stats_reverse,
            &now,
            &export::current_dir(),
        );
        self.finish_export(window, cx, result);
    }

    pub fn export_finished_streak_stats(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = chrono::Local::now().naive_local();
        let sorted_ids = self.game.finished_stats_ranked_ids();
        let result = export::export_streak_stats_with_ids(
            &self.game,
            &sorted_ids,
            &now,
            &export::current_dir(),
        );
        self.finish_export(window, cx, result);
    }

    pub fn toggle_stats_sort(&mut self, field: StatsSortField, cx: &mut Context<Self>) {
        if self.stats_sort == field {
            self.stats_reverse = !self.stats_reverse;
        } else {
            self.stats_sort = field;
            self.stats_reverse = true;
        }
        cx.notify();
    }

    pub fn set_finished_leaderboard(
        &mut self,
        leaderboard: FinishedLeaderboard,
        cx: &mut Context<Self>,
    ) {
        self.finished_leaderboard = leaderboard;
        cx.notify();
    }

    // ------------------------------------------------------------------
    // 判负 / 撤台 / 结束检查
    // ------------------------------------------------------------------

    pub fn request_eliminate(
        &mut self,
        player_id: PlayerId,
        table_id: i32,
        cx: &mut Context<Self>,
    ) {
        let Some(player) = self.game.player(player_id) else {
            return;
        };
        let message = format!(
            "确定要让 {table_id} 号台的 {} 判负离场吗？\n\n当前HP: {}/{}",
            player.name, player.current_lives, player.initial_lives
        );
        self.dialog_subs.clear();
        self.dialog = Some(DialogState::Confirm {
            title: "确认判负离场",
            message: message.into(),
            action: ConfirmAction::Eliminate {
                player: player_id,
                table_id,
            },
            error: SharedString::default(),
        });
        cx.notify();
    }

    pub fn request_close_table(
        &mut self,
        table_id: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.game.get_active_tables_count() <= 1 {
            self.toast(
                window,
                cx,
                ToastKind::Warning,
                "只剩最后一张活跃球台，不能撤台！",
            );
            cx.notify();
            return;
        }
        let Some(table) = self.game.get_table_by_id(table_id) else {
            self.toast(
                window,
                cx,
                ToastKind::Error,
                format!("球台 {table_id} 不存在！"),
            );
            cx.notify();
            return;
        };
        if self.game.tables_to_close.contains(&table_id) {
            return;
        }
        let players_info = self.game.get_table_players_info(table);
        let message = format!(
            "确定要撤掉 {table_id} 号球台吗？\n\n该球台当前状态：\n{players_info}\n\n撤台后，该球台的选手将移至场外候补区。"
        );
        self.dialog_subs.clear();
        self.dialog = Some(DialogState::Confirm {
            title: "确认撤台",
            message: message.into(),
            action: ConfirmAction::CloseTable { table_id },
            error: SharedString::default(),
        });
        cx.notify();
    }

    pub fn submit_confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let action = match self.dialog.as_ref() {
            Some(DialogState::Confirm { action, .. }) => action.clone(),
            _ => return,
        };
        match action {
            ConfirmAction::Eliminate { player, table_id } => {
                self.perform_eliminate(player, table_id, window, cx)
            }
            ConfirmAction::CloseTable { table_id } => {
                self.perform_close_table(table_id, window, cx)
            }
            ConfirmAction::DeleteFixed { name } => self.perform_delete_fixed(&name, window, cx),
        }
    }

    fn perform_eliminate(
        &mut self,
        player_id: PlayerId,
        table_id: i32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .game
            .player(player_id)
            .map(|player| player.name.clone())
            .unwrap_or_default();
        if self.game.eliminate_player(player_id, table_id) {
            self.game.fill_leftover_tables();
            self.close_dialog(cx);
            self.after_game_change(window, cx);
            self.toast(
                window,
                cx,
                ToastKind::Success,
                format!("选手 {name} 已判负离场"),
            );
        } else {
            self.set_dialog_error("判负离场操作失败，请重试", cx);
        }
    }

    fn perform_close_table(&mut self, table_id: i32, window: &mut Window, cx: &mut Context<Self>) {
        if self.game.manual_close_table(table_id) {
            self.game.save_state(&format!("{table_id}号台手动撤台"));
            self.close_dialog(cx);
            self.after_game_change(window, cx);
            self.toast(
                window,
                cx,
                ToastKind::Success,
                format!("{table_id} 号球台已标记为撤台！"),
            );
        } else {
            self.set_dialog_error("撤台操作失败，请重试！", cx);
        }
    }

    fn after_game_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let closures = self.game.take_table_closures();
        for (table_id, players_info) in closures {
            self.toast(
                window,
                cx,
                ToastKind::Info,
                format!(
                    "{table_id}号球台需要撤桌！\n\n该球台的选手需要移步到场外候补区等待：\n{players_info}"
                ),
            );
        }
        self.selected_player = None;
        self.screen = if self.game.game_state == GameState::Finished {
            Screen::Finished
        } else {
            Screen::Game
        };
        cx.notify();
    }

    // ------------------------------------------------------------------
    // 逆天改命 / 弃赛 / 挑战者加入
    // ------------------------------------------------------------------

    pub fn open_destiny(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active: Vec<PlayerId> = self
            .game
            .players
            .iter()
            .filter(|player| !player.is_eliminated())
            .map(|player| player.id)
            .collect();
        if active.is_empty() {
            self.toast(window, cx, ToastKind::Warning, "没有可逆天改命的选手！");
            cx.notify();
            return;
        }
        let chosen = self
            .selected_player
            .filter(|id| active.contains(id))
            .unwrap_or(active[0]);
        let current_lives = self
            .game
            .player(chosen)
            .map(|player| player.current_lives)
            .unwrap_or(1);
        self.dialog_subs.clear();
        self.dialog = Some(DialogState::Destiny {
            player: Some(chosen),
            hp: current_lives,
            error: SharedString::default(),
        });
        cx.notify();
    }

    pub fn select_destiny_player(&mut self, player_id: PlayerId, cx: &mut Context<Self>) {
        let Some(hp) = self
            .game
            .player(player_id)
            .map(|player| player.current_lives)
        else {
            return;
        };
        if let Some(DialogState::Destiny {
            player,
            hp: current_hp,
            error,
            ..
        }) = self.dialog.as_mut()
        {
            *player = Some(player_id);
            *current_hp = hp;
            *error = SharedString::default();
        }
        cx.notify();
    }

    pub fn set_destiny_hp(&mut self, hp: i32, cx: &mut Context<Self>) {
        if let Some(DialogState::Destiny {
            hp: current_hp,
            error,
            ..
        }) = self.dialog.as_mut()
        {
            *current_hp = hp;
            *error = SharedString::default();
        }
        cx.notify();
    }

    pub fn submit_destiny(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let extracted = match self.dialog.as_ref() {
            Some(DialogState::Destiny { player, hp, .. }) => Some((*player, *hp)),
            _ => None,
        };
        let Some((player_opt, new_hp)) = extracted else {
            return;
        };
        let Some(player_id) = player_opt else {
            self.set_dialog_error("请选择一个选手！", cx);
            return;
        };
        let Some(player) = self.game.player(player_id) else {
            self.set_dialog_error("未找到该选手！", cx);
            return;
        };
        let name = player.name.clone();
        let old_hp = player.current_lives;
        match self.game.destiny_change(player_id, new_hp) {
            Ok(()) => {
                self.close_dialog(cx);
                self.after_game_change(window, cx);
                self.toast(
                    window,
                    cx,
                    ToastKind::Success,
                    format!("{name} 的生命值已从 {old_hp} 改为 {new_hp}！"),
                );
            }
            Err(error) => self.set_dialog_error(error, cx),
        }
    }

    pub fn quit_candidates(&self) -> Vec<(PlayerId, String, String)> {
        let mut candidates = Vec::new();
        for table in &self.game.tables {
            if let Some(player_id) = table.host
                && let Some(player) = self.game.player(player_id)
                && !player.is_eliminated()
            {
                candidates.push((
                    player_id,
                    player.name.clone(),
                    format!("{}号台擂主", table.table_id),
                ));
            }
            if let Some(player_id) = table.challenger
                && let Some(player) = self.game.player(player_id)
                && !player.is_eliminated()
            {
                candidates.push((
                    player_id,
                    player.name.clone(),
                    format!("{}号台挑战者", table.table_id),
                ));
            }
            for &player_id in &table.waiting {
                if let Some(player) = self.game.player(player_id)
                    && !player.is_eliminated()
                {
                    candidates.push((
                        player_id,
                        player.name.clone(),
                        format!("{}号台候补", table.table_id),
                    ));
                }
            }
        }
        for &player_id in &self.game.outside_waiting {
            if let Some(player) = self.game.player(player_id)
                && !player.is_eliminated()
            {
                candidates.push((player_id, player.name.clone(), "场外候补".to_string()));
            }
        }
        candidates
    }

    pub fn open_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let candidates = self.quit_candidates();
        if candidates.is_empty() {
            self.toast(window, cx, ToastKind::Warning, "没有可弃赛的选手！");
            cx.notify();
            return;
        }
        let chosen = self
            .selected_player
            .filter(|id| candidates.iter().any(|c| c.0 == *id))
            .unwrap_or(candidates[0].0);
        self.dialog_subs.clear();
        self.dialog = Some(DialogState::Quit {
            player: Some(chosen),
            error: SharedString::default(),
        });
        cx.notify();
    }

    pub fn select_quit_player(&mut self, player_id: PlayerId, cx: &mut Context<Self>) {
        if let Some(DialogState::Quit { player, error }) = self.dialog.as_mut() {
            *player = Some(player_id);
            *error = SharedString::default();
        }
        cx.notify();
    }

    pub fn submit_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let extracted = match self.dialog.as_ref() {
            Some(DialogState::Quit { player, .. }) => Some(*player),
            _ => None,
        };
        let Some(player_opt) = extracted else {
            return;
        };
        let Some(player_id) = player_opt else {
            self.set_dialog_error("请选择要弃赛的选手！", cx);
            return;
        };
        let name = self
            .game
            .player(player_id)
            .map(|player| player.name.clone())
            .unwrap_or_default();
        if self.game.player_quit(player_id) {
            self.close_dialog(cx);
            self.after_game_change(window, cx);
            self.toast(
                window,
                cx,
                ToastKind::Success,
                format!("{name} 已弃赛，移至淘汰区！"),
            );
        } else {
            self.set_dialog_error("弃赛操作失败，请重试！", cx);
        }
    }

    pub fn open_join(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = make_input(window, cx, "请输入选手姓名", None);
        self.dialog_subs.clear();
        self.subscribe_dialog_enter(&input, window, cx, DialogSubmitKind::Join);
        self.subscribe_dialog_change(&input, window, cx);
        focus_input(&input, window, cx);
        self.dialog = Some(DialogState::Join {
            name: input,
            hp: 3,
            error: SharedString::default(),
        });
        cx.notify();
    }

    pub fn set_join_hp(&mut self, hp: i32, cx: &mut Context<Self>) {
        if let Some(DialogState::Join {
            hp: current_hp,
            error,
            ..
        }) = self.dialog.as_mut()
        {
            *current_hp = hp;
            *error = SharedString::default();
        }
        cx.notify();
    }

    pub fn submit_join(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let extracted = match self.dialog.as_ref() {
            Some(DialogState::Join { name, hp, .. }) => Some((input_value(name, cx), *hp)),
            _ => None,
        };
        let Some((name, hp)) = extracted else {
            return;
        };
        if name.is_empty() {
            self.set_dialog_error("选手姓名不能为空！", cx);
            return;
        }
        if !valid_name_start(&name) {
            self.set_dialog_error("姓名首字符必须是中文或大小写字母！", cx);
            return;
        }
        if !(HP_MIN..=HP_MAX).contains(&hp) {
            self.set_dialog_error(format!("生命值必须在{HP_MIN}-{HP_MAX}之间！"), cx);
            return;
        }
        match self.game.add_challenger(&name, hp) {
            Ok(_) => {
                self.close_dialog(cx);
                self.after_game_change(window, cx);
                self.toast(
                    window,
                    cx,
                    ToastKind::Success,
                    format!("{name}(HP:{hp}) 已加入场外候补区！"),
                );
            }
            Err(error) => self.set_dialog_error(error, cx),
        }
    }

    // ------------------------------------------------------------------
    // 固定参赛选手管理
    // ------------------------------------------------------------------

    pub fn open_fixed_participants(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = Screen::FixedParticipants;
        self.dialog = None;
        self.dialog_subs.clear();
        self.clear_fixed_form(window, cx);
    }

    pub fn back_from_fixed(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Setup;
        self.selected_player = None;
        self.dialog = None;
        self.dialog_subs.clear();
        cx.notify();
    }

    pub fn clear_fixed_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_fixed = None;
        self.fixed_hp = 2;
        let inputs = [
            self.fixed_name.clone(),
            self.fixed_contact.clone(),
            self.fixed_email.clone(),
            self.fixed_address.clone(),
        ];
        for input in inputs {
            input.update(cx, |state, cx| state.set_value("", window, cx));
        }
        cx.notify();
    }

    pub fn select_fixed_participant(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(participant) = self.fixed.get_participant(name).cloned() else {
            return;
        };
        self.selected_fixed = Some(name.into());
        self.fixed_hp = participant.initial_hp;
        let entries = [
            (self.fixed_name.clone(), participant.name.clone()),
            (self.fixed_contact.clone(), participant.contact.clone()),
            (self.fixed_email.clone(), participant.email.clone()),
            (self.fixed_address.clone(), participant.address.clone()),
        ];
        for (input, value) in entries {
            input.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        cx.notify();
    }

    pub fn add_or_update_fixed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = input_value(&self.fixed_name, cx);
        let contact = input_value(&self.fixed_contact, cx);
        let email = input_value(&self.fixed_email, cx);
        let address = input_value(&self.fixed_address, cx);
        let initial_hp = self.fixed_hp;
        if name.is_empty() {
            self.toast(window, cx, ToastKind::Error, "姓名不能为空！");
            cx.notify();
            return;
        }
        if name.chars().count() > 20 {
            self.toast(window, cx, ToastKind::Error, "姓名长度不能超过20个字符！");
            cx.notify();
            return;
        }
        if contact.is_empty() {
            self.toast(window, cx, ToastKind::Error, "联系方式不能为空！");
            cx.notify();
            return;
        }
        if !(HP_MIN..=HP_MAX).contains(&initial_hp) {
            self.toast(
                window,
                cx,
                ToastKind::Error,
                format!("HP值必须在{HP_MIN}-{HP_MAX}之间！"),
            );
            cx.notify();
            return;
        }
        let participant = FixedParticipant::new(name.clone(), contact, email, address, initial_hp);
        if let Some(old_name) = self.selected_fixed.clone() {
            if let Err(error) = self.fixed.update_participant(&old_name, participant) {
                self.toast(window, cx, ToastKind::Error, format!("更新失败：{error}"));
                cx.notify();
                return;
            }
            self.selected_fixed = Some(name.clone().into());
            self.toast(
                window,
                cx,
                ToastKind::Success,
                format!("已更新固定参赛选手：{name}"),
            );
        } else {
            if let Err(error) = self.fixed.add_participant(participant) {
                self.toast(window, cx, ToastKind::Error, error);
                cx.notify();
                return;
            }
            self.selected_fixed = Some(name.clone().into());
            self.toast(
                window,
                cx,
                ToastKind::Success,
                format!("已添加固定参赛选手：{name}"),
            );
        }
        cx.notify();
    }

    pub fn request_delete_fixed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.selected_fixed.clone() else {
            self.toast(
                window,
                cx,
                ToastKind::Warning,
                "请先选中要删除的固定参赛选手！",
            );
            cx.notify();
            return;
        };
        self.dialog_subs.clear();
        self.dialog = Some(DialogState::Confirm {
            title: "确认删除",
            message: format!("确定要删除固定参赛选手「{name}」吗？").into(),
            action: ConfirmAction::DeleteFixed {
                name: name.to_string(),
            },
            error: SharedString::default(),
        });
        cx.notify();
    }

    fn perform_delete_fixed(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.fixed.delete_participant(name) {
            Ok(()) => {
                self.close_dialog(cx);
                if self.selected_fixed.as_deref() == Some(name) {
                    self.clear_fixed_form(window, cx);
                }
                self.toast(
                    window,
                    cx,
                    ToastKind::Success,
                    format!("已删除固定参赛选手：{name}"),
                );
            }
            Err(error) => self.set_dialog_error(format!("删除失败：{error}"), cx),
        }
    }

    pub fn fixed_set_hp(&mut self, hp: i32, cx: &mut Context<Self>) {
        self.fixed_hp = hp;
        cx.notify();
    }

    pub fn setup_set_hp(&mut self, hp: i32, cx: &mut Context<Self>) {
        self.setup_hp = hp;
        cx.notify();
    }

    pub fn set_edit_hp(&mut self, hp: i32, cx: &mut Context<Self>) {
        if let Some(DialogState::EditPlayer {
            hp: current_hp,
            error,
            ..
        }) = self.dialog.as_mut()
        {
            *current_hp = hp;
            *error = SharedString::default();
        }
        cx.notify();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogSubmitKind {
    Start,
    EditPlayer,
    Confirm,
    Destiny,
    Quit,
    Join,
}
