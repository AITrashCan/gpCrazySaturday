use gpui_kit::Rgba;

const fn c(hex: u32) -> Rgba {
    let [_, r, g, b] = hex.to_be_bytes();
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

/// 页面背景色（原版 #ecf0f1）
pub const BG: Rgba = c(0xecf0f1);
/// 标题栏 / 主文字色（原版 #2c3e50）
pub const HEADER: Rgba = c(0x2c3e50);
pub const TEXT: Rgba = c(0x2c3e50);
pub const TEXT_MUTED: Rgba = c(0x7f8c8d);
pub const CARD: Rgba = c(0xffffff);
pub const BORDER: Rgba = c(0xbdc3c7);
pub const ROW_ALT: Rgba = c(0xf8f9fa);
pub const ROW_HOVER: Rgba = c(0xeaf2f8);
pub const ROW_SELECTED: Rgba = c(0xd6eaf8);

/// 主色
pub const BLUE: Rgba = c(0x3498db);
pub const GREEN: Rgba = c(0x27ae60);
pub const RED: Rgba = c(0xe74c3c);
pub const ORANGE: Rgba = c(0xf39c12);
pub const PURPLE: Rgba = c(0x9b59b6);

/// 球台卡片
pub const TABLE_HEADER: Rgba = c(0x34495e);
pub const CLOSING_BG: Rgba = c(0xffebee);
pub const CLOSING_BORDER: Rgba = c(0xe74c3c);

/// 冠军 / 高亮
pub const GOLD: Rgba = c(0xf1c40f);
pub const GOLD_BG: Rgba = c(0xfff8e1);

/// 遮罩层
pub const OVERLAY: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.45,
};
