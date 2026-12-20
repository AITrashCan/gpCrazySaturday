use gpui_kit::Rgba;

const fn from_hex(hex: u32) -> Rgba {
    from_hex_alpha(hex, 1.0)
}

const fn from_hex_alpha(hex: u32, alpha: f32) -> Rgba {
    let [_, r, g, b] = hex.to_be_bytes();
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: alpha,
    }
}

/// 按比例压暗颜色，用于给分区标题生成渐变终点
pub const fn darken(color: Rgba, factor: f32) -> Rgba {
    Rgba {
        r: color.r * (1.0 - factor),
        g: color.g * (1.0 - factor),
        b: color.b * (1.0 - factor),
        a: color.a,
    }
}

// ---------------------------------------------------------------------------
// 排版
// ---------------------------------------------------------------------------

pub const FONT_FAMILY: &str = "Microsoft YaHei";
pub const MONO_FONT_FAMILY: &str = "Consolas";
pub const RADIUS_MD: f32 = 10.0;
pub const RADIUS_LG: f32 = 14.0;

// ---------------------------------------------------------------------------
// 页面与表面
// ---------------------------------------------------------------------------

/// 页面背景渐变（上浅下略深）
pub const BG_TOP: Rgba = from_hex(0xf3f7f9);
pub const BG_BOTTOM: Rgba = from_hex(0xe4edf1);
pub const SURFACE: Rgba = from_hex(0xffffff);
pub const CARD: Rgba = from_hex(0xffffff);
pub const CARD_ALT: Rgba = from_hex(0xf7f9fb);
pub const PANEL_BG: Rgba = from_hex(0xf3f6f8);
pub const BORDER_SOFT: Rgba = from_hex(0xe3e9ee);
pub const ROW_ALT: Rgba = from_hex(0xf7fafb);
pub const ROW_HOVER: Rgba = from_hex(0xeaf4f1);
pub const ROW_SELECTED: Rgba = from_hex(0xd8ecf8);
pub const ROW_DIVIDER: Rgba = from_hex(0xedf1f4);
pub const LIST_HEADER_BG: Rgba = from_hex(0xe6eef2);

// ---------------------------------------------------------------------------
// 文字
// ---------------------------------------------------------------------------

/// 标题栏 / 主文字色
pub const HEADER: Rgba = from_hex(0x16324a);
pub const TEXT: Rgba = from_hex(0x22313f);
pub const TEXT_MUTED: Rgba = from_hex(0x6b7c8c);
pub const WHITE: Rgba = from_hex(0xffffff);

// ---------------------------------------------------------------------------
// 顶栏（深蓝 → 墨绿渐变 + 暖金细线）
// ---------------------------------------------------------------------------

pub const HEADER_START: Rgba = from_hex(0x16324a);
pub const HEADER_END: Rgba = from_hex(0x0f4c46);
pub const HEADER_ACCENT: Rgba = from_hex(0xf1c40f);

// ---------------------------------------------------------------------------
// 主色
// ---------------------------------------------------------------------------

pub const BLUE: Rgba = from_hex(0x2f80ed);
pub const BLUE_HOVER: Rgba = from_hex(0x4a93f0);
pub const BLUE_ACTIVE: Rgba = from_hex(0x2470d4);
pub const GREEN: Rgba = from_hex(0x1e9e6a);
pub const GREEN_HOVER: Rgba = from_hex(0x25b078);
pub const GREEN_ACTIVE: Rgba = from_hex(0x19865a);
pub const RED: Rgba = from_hex(0xe5484d);
pub const RED_HOVER: Rgba = from_hex(0xec5b60);
pub const RED_ACTIVE: Rgba = from_hex(0xd03c41);
pub const ORANGE: Rgba = from_hex(0xf39c12);
pub const ORANGE_HOVER: Rgba = from_hex(0xf6aa2e);
pub const ORANGE_ACTIVE: Rgba = from_hex(0xdd8a0b);
pub const ORANGE_DARK: Rgba = from_hex(0xd97706);
pub const PURPLE: Rgba = from_hex(0x7c5cbf);
pub const RED_DARK: Rgba = from_hex(0xb42318);

// ---------------------------------------------------------------------------
// gpui-component 全局主题映射
// ---------------------------------------------------------------------------

/// 主按钮（深海军蓝）在悬停 / 按下时的颜色
pub const PRIMARY_HOVER: Rgba = from_hex(0x1e4663);
pub const PRIMARY_ACTIVE: Rgba = from_hex(0x0e2438);
/// 次级按钮（浅灰蓝面板）的悬停 / 按下颜色
pub const SECONDARY_HOVER: Rgba = from_hex(0xe9eff3);
pub const SECONDARY_ACTIVE: Rgba = from_hex(0xdde6ec);
/// 默认按钮的按下颜色
pub const BUTTON_ACTIVE: Rgba = from_hex(0xddeae4);
/// 输入框 / 表单控件描边（比卡片边框略深，提升可识别性）
pub const INPUT_BORDER: Rgba = from_hex(0xcbd7e0);
/// 输入框文本选区
pub const SELECTION: Rgba = from_hex_alpha(0x2f80ed, 0.22);
/// 滚动条滑块
pub const SCROLLBAR_THUMB: Rgba = from_hex_alpha(0x8ea0ae, 0.55);
pub const SCROLLBAR_THUMB_HOVER: Rgba = from_hex_alpha(0x6b7c8c, 0.75);

// ---------------------------------------------------------------------------
// 球桌
// ---------------------------------------------------------------------------

/// 桌沿（深胡桃木色渐变）
pub const RAIL_LIGHT: Rgba = from_hex(0x8a5a34);
pub const RAIL_DARK: Rgba = from_hex(0x4a2a16);
/// 台呢（墨绿渐变）
pub const FELT_LIGHT: Rgba = from_hex(0x1f8a5e);
pub const FELT_DARK: Rgba = from_hex(0x146a47);
/// 库边浅绿描边
pub const CUSHION: Rgba = from_hex(0x0d5237);
/// 袋口
pub const POCKET: Rgba = from_hex(0x17100b);
/// 台面上的选手座位 / 空位 / 候补胶囊
pub const FELT_SEAT: Rgba = from_hex_alpha(0x082a1c, 0.38);
pub const FELT_SEAT_EMPTY: Rgba = from_hex_alpha(0x082a1c, 0.20);
pub const FELT_CHIP: Rgba = from_hex_alpha(0xffffff, 0.14);
pub const FELT_LINE: Rgba = from_hex_alpha(0xffffff, 0.22);
/// 台面上文字的柔白色
pub const FELT_TEXT_MUTED: Rgba = from_hex_alpha(0xffffff, 0.72);

/// 撤台标记状态（红色系桌台）
pub const CLOSING_BG: Rgba = from_hex(0xfff1f0);
pub const CLOSING_BORDER: Rgba = from_hex(0xe5484d);
pub const CLOSING_RAIL_LIGHT: Rgba = from_hex(0x8f2f2f);
pub const CLOSING_RAIL_DARK: Rgba = from_hex(0x5c1b1b);
pub const CLOSING_FELT_LIGHT: Rgba = from_hex(0x6b2c2c);
pub const CLOSING_FELT_DARK: Rgba = from_hex(0x461d1d);
pub const CLOSING_SEAT: Rgba = from_hex_alpha(0x2a0909, 0.42);

// ---------------------------------------------------------------------------
// 爱心（HP）
// ---------------------------------------------------------------------------

pub const HEART: Rgba = from_hex(0xe5484d);
pub const HEART_LOW: Rgba = from_hex(0xff2d2d);
pub const HEART_EMPTY: Rgba = from_hex_alpha(0xffffff, 0.34);
/// 浅色背景上的空心爱心颜色（设置页 / 列表）
pub const HEART_EMPTY_LIGHT: Rgba = from_hex(0xc3cfd8);

// ---------------------------------------------------------------------------
// 冠军 / 高亮
// ---------------------------------------------------------------------------

pub const GOLD: Rgba = from_hex(0xf1c40f);
pub const GOLD_LIGHT: Rgba = from_hex(0xffe58a);
pub const GOLD_DARK: Rgba = from_hex(0xa86b00);
pub const GOLD_BG: Rgba = from_hex(0xfff8e1);
/// 冠军英雄卡上的半透明白色统计胶囊
pub const CHAMPION_PILL_BG: Rgba = from_hex_alpha(0xffffff, 0.55);
/// 排行前三名：银 / 铜徽章
pub const SILVER: Rgba = from_hex(0xb8c2cc);
pub const BRONZE: Rgba = from_hex(0xcd7f32);

// ---------------------------------------------------------------------------
// 遮罩层
// ---------------------------------------------------------------------------

pub const OVERLAY: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.45,
};
