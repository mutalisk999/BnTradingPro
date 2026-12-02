//! 主题与字体：明暗双主题 + Windows 系统字体（微软雅黑正文 / Cascadia 等宽数字）
//!
//! 颜色状态承载在静态原子（MODE / PRICE_DIR / FONT_STEP），`theme::c()` /
//! `cur()` 每次调用现算返回 Copy 值——单一事实源，主题/字号/涨跌方向变更
//! 下一帧自动生效，无需快照或刷新机制。
//! 色板经 WCAG 审计精修：正文/表格文字对底色 ≥4.5:1；图表注释类（均线/
//! 图例）按图形阈值 ≥3:1。每个非常规取值在字段注释里写明对比度依据。

use gpui::{px, App, Hsla, Pixels, Rgba};
use std::sync::atomic::{AtomicU8, Ordering};

/// 常量版 RGB 转换：gpui 的 `rgb()` 是普通函数不能在 `const` 里调用，
/// 而色板 DARK/LIGHT 是 const 项。语义与 gpui::rgb 一致（u32 hex → Rgba）
const fn rgb_const(hex: u32) -> Rgba {
    Rgba {
        r: (((hex >> 16) & 0xff) as f32) / 255.0,
        g: (((hex >> 8) & 0xff) as f32) / 255.0,
        b: ((hex & 0xff) as f32) / 255.0,
        a: 1.0,
    }
}

// ---------- 字号 / 控件高度 token ----------
/// 全应用仅 5 档字号：小字（辅助小字）→ 次要（表格/说明）→ 正文 → 页面标题 → 大数字。
/// 字号按"字体大小"设置整体缩放：全部取值为函数而非 const，读取时
/// 乘当前档位系数，设置变更后下一帧即生效（无需重装字体）
///
/// **缩放取舍**：行高/按钮高/面板宽等布局常量（BTN_H/ROW_H 等）不随字号
/// 档位变化，故档位幅度刻意保守（中 ×1.15、大 ×1.3），避免大字号顶死
/// 固定行高的纵向留白
static FONT_STEP: AtomicU8 = AtomicU8::new(0); // 0=小 1=中 2=大

/// 按配置字符串设档位（"small"/"medium"/"large"，其余按小处理——
/// 老配置反序列化的空串也落入"小"）
pub fn set_font_size_str(s: &str) {
    let step = match s {
        "medium" => 1,
        "large" => 2,
        _ => 0,
    };
    FONT_STEP.store(step, Ordering::Relaxed);
}

#[cfg(test)]
mod test_util {
    use super::set_font_size_str;
    use std::sync::Mutex;

    /// MODE/PRICE_DIR/FONT_STEP 三把静态原子共用同一把测试互斥锁：
    /// 任何写这些全局量的用例都先拿锁，guard 释放时恢复默认
    /// （dark + green_up + small），并行用例看到干净基线
    pub fn theme_lock() -> ThemeGuard {
        static LOCK: Mutex<()> = Mutex::new(());
        ThemeGuard(LOCK.lock().unwrap())
    }

    /// theme_lock 的句柄：释放时把三个静态原子全部恢复默认基线
    pub struct ThemeGuard(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

    impl Drop for ThemeGuard {
        fn drop(&mut self) {
            super::set_mode_str("dark");
            super::set_price_dir_str("green_up");
            set_font_size_str("small");
        }
    }
}

#[cfg(test)]
pub use test_util::theme_lock;

/// 档位系数：小 ×1.0（当前基准）、中 ×1.15、大 ×1.3
fn font_scale() -> f32 {
    match FONT_STEP.load(Ordering::Relaxed) {
        1 => 1.15,
        2 => 1.3,
        _ => 1.0,
    }
}
/// 字号档位系数的公开入口：个别随字号缩放的布局量（如标签列宽）取值用
pub fn font_scale_pub() -> f32 {
    font_scale()
}

pub fn font_sm() -> Pixels {
    px(12.0 * font_scale())
}
pub fn font_md() -> Pixels {
    px(FONT_MD_BASE * font_scale())
}
pub fn font_body() -> Pixels {
    px(FONT_BODY_BASE * font_scale())
}
/// 基准字号常量（未乘档位系数）：TextField 等保留实体存基准值、
/// 渲染时乘 font_scale_pub() 现算——字号设置变更作用于已存在的输入框
pub const FONT_MD_BASE: f32 = 13.5;
pub const FONT_BODY_BASE: f32 = 14.0;
/// 品牌名等需要强调的展示型文字
pub fn font_xl() -> Pixels {
    px(20.0 * font_scale())
}
pub fn font_lg() -> Pixels {
    px(16.5 * font_scale())
}
/// 控件内微字形（checkbox ✓、极小标注）：10px 离档提到 11
pub fn font_caption() -> Pixels {
    px(11.0 * font_scale())
}
/// 解锁/配钥页的品牌标题（页面级展示字，不属于常规字号阶梯）
pub fn font_brand() -> Pixels {
    px(34.0 * font_scale())
}
/// 图表水位印（装饰性大字，同样不属于常规字号阶梯，但纳入 token 体系
/// 统一管理，避免裸字面量散落在绘制代码里）
pub fn font_watermark() -> Pixels {
    px(58.0 * font_scale())
}

/// 常规按钮/页签高度
pub const BTN_H: f32 = 28.0;
/// 主操作按钮高度（买卖切换、下单提交）
pub const BTN_LG: f32 = 36.0;
/// 表单行内输入控件统一最小高
pub const CONTROL_H: f32 = 26.0;
/// 表单行标准高度（≥ 控件高，留少量呼吸空间）
pub const ROW_H: f32 = 30.0;
/// 表格表头行高（orders/assets 表头统一）
pub const TH_H: f32 = 22.0;
/// 表格数据行高（orders/assets 数据行统一）
pub const TABLE_ROW_H: f32 = 28.0;
/// 顶部导航栏总高（弹层锚、盘口高度预算共同引用）
pub const TOPBAR_H: f32 = 36.0;

// ---------- 间距 token ----------
/// 全应用间距只走 6 档（2/4/6/8/12/16）；离档值（3/10/14）一律就近归档。
/// 仅用于 padding/gap/margin 等布局间隙；图标尺寸、绘制坐标等几何量不适用
pub const SPACE_XS: f32 = 2.0;
/// 小间隙：徽标内边距、微分隔
pub const SPACE_SM: f32 = 4.0;
/// 行内间隙：表单行、紧凑列表
pub const SPACE_MD: f32 = 6.0;
/// 面板标准内边距 / 组件标准间隙
pub const SPACE_LG: f32 = 8.0;
/// 卡片/弹窗内边距、区块间隙
pub const SPACE_XL: f32 = 12.0;
/// 页面级留白 / 浮层与窗口边缘距离
pub const SPACE_XXL: f32 = 16.0;

// ---------- faded() 透明度档 ----------
/// 边框/分隔线统一淡化档（0.6 的零散用法并入此档）
pub const FADE_BORDER: f32 = 0.7;
/// accent 选中态填充叠加率：pill 页签选中底色。0.16 时 LIGHT 上 accent
/// 文字对叠加底只有 4.31:1，降到 0.10 后 4.68:1（DARK 同步 6.57:1）
pub const TINT_FILL: f32 = 0.10;
/// 柔和填充档：徽标底、输入焦点环
pub const TINT_SOFT: f32 = 0.22;
/// 表格斑马纹档（叠 text 色）
pub const TINT_ZEBRA: f32 = 0.035;
/// 模态遮罩透明度：浅色主题（纸面底、遮罩轻）
pub const BACKDROP_A_LIGHT: f32 = 0.27;
/// 模态遮罩透明度：深色主题
pub const BACKDROP_A_DARK: f32 = 0.47;

/// 表格斑马纹取色（orders/assets 奇数行底色）
pub fn zebra() -> Hsla {
    faded(cur().text, TINT_ZEBRA)
}

/// 模态遮罩取色（纯黑，透明度按明暗主题分档；签名带 cx 与其它取色入口一致）
pub fn backdrop(_cx: &App) -> Hsla {
    let a = if is_light() {
        BACKDROP_A_LIGHT
    } else {
        BACKDROP_A_DARK
    };
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a,
    }
}

// ---------- 圆角半径 token ----------
/// 小徽标 / 行内幽灵按钮
pub const R_SM: f32 = 4.0;
/// 常规按钮 / 胶囊页签
pub const R_MD: f32 = 6.0;
/// 卡片 / 弹窗 / Toast
pub const R_LG: f32 = 8.0;

// ---------- 价格变动高亮（flash）token ----------
/// flash 高亮持续时长：价格变化后行底色在此时间内渐变回原色
pub const FLASH_SECS: f32 = 0.5;
/// flash 行底色不透明度（0-1）：叠在行背景之上的涨/跌色强度
pub const FLASH_ALPHA: f32 = 0.28;
/// flash 文字提亮幅度（0-1）：无法铺行底色的区域用文字向主题文字色插值代替
pub const FLASH_BRIGHTEN: f32 = 0.5;
/// 盘口消失档位残影的淡出时长（秒）：吃单后旧档位底色在此时间内渐隐
pub const GHOST_SECS: f64 = 0.4;

// ---------- 心跳重绘调度（UI 侧自适应心跳间隔，毫秒）----------
/// 图表/动画档：≈30fps，K 线最新价与闪烁衰减都在此刷新
pub const REPAINT_CHART: u64 = 33;
/// 行情档：盘口深度 20 档 @100ms 推送，盘口/页头/成交随之刷新
pub const REPAINT_QUOTE: u64 = 100;
/// 空闲档：无行情变动的页面（资产/设置/帮助）保持低频重绘
pub const REPAINT_IDLE: u64 = 400;

/// 窗口初始逻辑尺寸
pub const START_W: f64 = 1240.0;
pub const START_H: f64 = 700.0;
/// 窗口最小逻辑尺寸（初始即最小：默认打开就是最大信息密度布局）。
/// 1240 = 侧栏 190 + 盘口 240 + 下单 330 + K 线区 480（周期芯片行全宽）；
/// 高 700 在 768 高的屏（1366×768）上扣除任务栏后仍放得下
pub const MIN_W: f64 = 1240.0;
pub const MIN_H: f64 = 700.0;

// ---------- 主题定义 ----------

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub up: Rgba,
    pub down: Rgba,
    pub bg: Rgba,
    pub panel: Rgba,
    pub panel2: Rgba,
    pub card: Rgba,
    pub border: Rgba,
    pub text: Rgba,
    pub text_dim: Rgba,
    pub accent: Rgba,
    pub warn: Rgba,
    pub err: Rgba,
    /// 图表横向网格线
    pub grid: Rgba,
    /// 图表纵向时间网格线
    pub grid_time: Rgba,
    /// 十字光标
    pub crosshair: Rgba,
    /// 图表悬浮信息框背景
    pub tooltip_bg: Rgba,
    /// 轴标签/时间标签底色
    pub tag_bg: Rgba,
    /// 列表行悬停高亮
    pub row_hover: Rgba,
    /// 大按钮未选中态底色（页签等）：明暗两套均已校准，保留备用——
    /// 买/卖切换改走语义淡底后暂无读取点，作为完整主题 token 留存
    #[allow(dead_code)]
    pub btn_idle: Rgba,
    /// 徽标前景专用变体：badge 的底色是同色 0.22 叠加半透明层，基础色板
    /// 值直接当文字用对比度只有 3.6~4.5:1；这组值按"自身 0.22 叠加到
    /// 全部上下文底色（bg/panel/panel2/card）的最差情况 ≥4.5:1"校准，
    /// 与基础色的色相一致，仅明度偏差——徽标内文字请一律取这里
    pub badge_up: Rgba,
    pub badge_down: Rgba,
    pub badge_accent: Rgba,
    pub badge_warn: Rgba,
    /// 涨/跌等彩色填充（买卖按钮、最新价标签）上的前景文字
    pub on_fill: Rgba,
    /// 金色 accent 填充（主按钮）上的前景文字
    pub on_accent: Rgba,
}

pub const DARK: Theme = Theme {
    // 红提亮半档：原值在 card 底上对比度仅 4.11:1（白色文字/红底的短板），
    // 提到 4.80:1；bg/panel 上同步升到 6.4+/6.6+
    up: rgb_const(0x0ecb81),
    down: rgb_const(0xfb5e73),
    bg: rgb_const(0x0a0d12),
    // 工作面（侧栏/盘口/下单栏）下沉半档：bg↔panel 层次差拉开，
    // 中央内容区自然前凸（现代终端的分层手法）
    panel: rgb_const(0x10151d),
    panel2: rgb_const(0x191f2a),
    // 卡片上提半档：与 panel2/panel 的落差更清晰，"浮起"更明确
    // （text_dim 对比度 ≈4.7:1 仍达标）
    card: rgb_const(0x212a36),
    // 描边含蓄一档：层次由填充阶梯承担，轮廓线退后
    border: rgb_const(0x263140),
    text: rgb_const(0xe8eaed),
    text_dim: rgb_const(0x8b95a5),
    accent: rgb_const(0xf0b90b),
    warn: rgb_const(0xf0a030),
    err: rgb_const(0xfb5e73),
    grid: rgb_const(0x1c222c),
    grid_time: rgb_const(0x1a202a),
    crosshair: rgb_const(0x788294),
    tooltip_bg: rgb_const(0x181e29),
    tag_bg: rgb_const(0x29323f),
    row_hover: rgb_const(0x252d3b),
    btn_idle: rgb_const(0x1e2530),
    // 涨/跌填充上的文字用深色：白色在 up=rgb_const(14,203,129) 上对比度仅 2.1:1。
    // down 提亮后深字同步加深补偿：对 up 9.3:1、对 down 6.6:1
    on_fill: rgb_const(0x030c08),
    on_accent: rgb_const(0x1c1602),
    // 徽标变体：基础值在 0.22 自色叠加底上最差 3.57:1（down）；
    // up/warn 提亮 12%、down 提亮 40% 后全上下文最差 ≥4.66:1（accent 原值已达标）
    badge_up: rgb_const(0x2bd190),
    badge_down: rgb_const(0xfd9eab),
    badge_accent: rgb_const(0xf0b90b),
    badge_warn: rgb_const(0xf2ab49),
};

pub const LIGHT: Theme = Theme {
    // 涨跌色加深：暖纸底上原值偏弱（up 对 bg 仅 2.88:1、down 3.82:1），
    // 加深后 up 5.06:1、down 4.91:1（对 card 分别 5.7/5.5）；色相不变仅降明度
    up: rgb_const(0x037146),
    down: rgb_const(0xba2e42),
    // 纸面暖底：冷蓝灰换成米黄"报纸"色——大面积纯白/冷灰的眩光降一档（护眼），
    // 层次仍是 bg 最暗 → panel/card 最亮，卡片浮在纸面上。
    // 画布加深半档：近白面板/卡片的"浮起"落差更明确
    bg: rgb_const(0xeeeae0),
    panel: rgb_const(0xfcfaf3),
    panel2: rgb_const(0xf5f2e9),
    // 卡片近白（暖）：与纸面 bg 拉开层次，卡片"浮"在页面上
    card: rgb_const(0xfaf8f0),
    // 边框软化一档：bg 加深后面板↔bg 对比已经抬高，描边可以退后
    // （原深边框是在补偿纸面太平）
    border: rgb_const(0xd5cdbb),
    // 暖墨色：报纸式深墨偏黄，在暖纸底上更融洽
    text: rgb_const(0x1c1b17),
    // 暖灰并加深：在 (250,248,240) 卡片底上对比度从 5.3:1 提到 6.1:1
    text_dim: rgb_const(0x615d52),
    // accent/warn 加深：原色在暖纸底上对比度不足（accent 对 bg 4.35、warn 4.48），
    // 再加深一档到 4.74 / 4.95（panel/card 上均 >4.9）
    accent: rgb_const(0x846100),
    warn: rgb_const(0x895a08),
    err: rgb_const(0xba2e42),
    grid: rgb_const(0xddd8cb),
    grid_time: rgb_const(0xe2ddd1),
    crosshair: rgb_const(0x747062),
    // 近白暖底：比 panel 再亮半档，浮层与工作面拉开（对 bg 1.20）
    tooltip_bg: rgb_const(0xfffdf8),
    tag_bg: rgb_const(0xdcd6c7),
    // 随 bg 加深同步微调：悬停行在新画布上仍清晰可辨
    row_hover: rgb_const(0xebe6d8),
    btn_idle: rgb_const(0xe5dfd0),
    // 彩色填充（up/down）上的文字用白色：up/down 加深后黑字对比度反而
    // 跌至 3.5/4.0，白字升到 6.1/5.9
    on_fill: rgb_const(0xffffff),
    // accent 加深后深色字对比度跌至 3.1:1，改白色（accent #846100 上 5.7:1）
    on_accent: rgb_const(0xffffff),
    // 徽标变体：基础值在 0.22 自色叠加底上最差 3.92:1（accent）；
    // 全部加深 18~20% 后全上下文（bg/panel/card）最差 ≥4.65:1
    badge_up: rgb_const(0x025d39),
    badge_down: rgb_const(0x952535),
    badge_accent: rgb_const(0x6a4e00),
    badge_warn: rgb_const(0x704a07),
};

// ---------- 主题状态与取色入口 ----------

/// 组件取色入口：当前主题色板（up/down 已按方向翻转）。
/// Theme 是 Copy 值，直接由静态 MODE/PRICE_DIR 现算——单一事实源，
/// 任何配置变更下一帧自动生效，无需快照/刷新机制
pub fn c(_cx: &App) -> Theme {
    cur()
}

// ---------- 静态模式/方向存储 ----------

static MODE: AtomicU8 = AtomicU8::new(0);
pub const DARK_MODE: u8 = 0;
pub const LIGHT_MODE: u8 = 1;

pub fn set_mode(mode: u8) {
    MODE.store(mode, Ordering::Relaxed);
}

pub fn mode() -> u8 {
    MODE.load(Ordering::Relaxed)
}

pub fn is_light() -> bool {
    mode() == LIGHT_MODE
}

/// 当前主题配色（up/down 字段已按涨跌方向翻转：
/// 红涨绿跌模式下全应用所有 up/down 取色点统一生效，含K线/盘口/统计）
pub fn cur() -> Theme {
    let base = if is_light() { LIGHT } else { DARK };
    if PRICE_DIR.load(Ordering::Relaxed) == DIR_RED_UP {
        Theme {
            up: base.down,
            down: base.up,
            ..base
        }
    } else {
        base
    }
}

/// 涨跌颜色方向：红涨绿跌（A 股/币安默认）或绿涨红跌（美股习惯）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceDir {
    /// 绿涨红跌（币安默认：up=#0ECB81 涨，down=#F6465D 跌）
    GreenUp,
    /// 红涨绿跌
    RedUp,
}

impl PriceDir {
    pub fn from_cfg(s: &str) -> Self {
        if s == "red_up" {
            PriceDir::RedUp
        } else {
            PriceDir::GreenUp
        }
    }

    pub fn as_cfg(self) -> &'static str {
        match self {
            PriceDir::GreenUp => "green_up",
            PriceDir::RedUp => "red_up",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PriceDir::GreenUp => crate::i18n::tr("绿涨红跌"),
            PriceDir::RedUp => crate::i18n::tr("红涨绿跌"),
        }
    }
}

static PRICE_DIR: AtomicU8 = AtomicU8::new(0);
pub const DIR_GREEN_UP: u8 = 0;
pub const DIR_RED_UP: u8 = 1;

/// 由配置字符串设置涨跌方向
pub fn set_price_dir_str(s: &str) {
    let v = if s == "red_up" {
        DIR_RED_UP
    } else {
        DIR_GREEN_UP
    };
    PRICE_DIR.store(v, Ordering::Relaxed);
}

/// 由配置字符串设置主题模式
pub fn set_mode_str(s: &str) {
    set_mode(if s == "light" { LIGHT_MODE } else { DARK_MODE });
}

/// 上涨色（cur() 已按 price_dir 翻转字段，直读即可）
pub fn up_color() -> Rgba {
    cur().up
}

/// 下跌色（cur() 已按 price_dir 翻转字段，直读即可）
pub fn down_color() -> Rgba {
    cur().down
}

/// 由涨跌幅取颜色：>0 上涨色，<0 下跌色，0 中性。
pub fn signed_color(d: f64) -> Rgba {
    if d > 0.0 {
        up_color()
    } else if d < 0.0 {
        down_color()
    } else {
        cur().text_dim
    }
}

/// 逐笔成交主动方向着色：`buyer_maker=true` 记为跌（红），
/// `false` 记为涨（绿），同样随 price_dir 翻转
pub fn trade_color(buyer_maker: bool) -> Rgba {
    if buyer_maker {
        down_color()
    } else {
        up_color()
    }
}

/// MA 均线配色：浅色主题用加深变体（原色在近白图表背景上对比度不足 3:1）。
/// 色域约束：琥珀 / 青 / 蓝 / 灰蓝四轴——不使用粉、紫（设计规范明确禁止），
/// 也不复用涨跌语义色，避免均线与 K 线方向暗示混淆
pub fn ma_colors() -> [Rgba; 4] {
    if is_light() {
        [
            rgb_const(0xb27a00), // 琥珀（加深）
            rgb_const(0x0074ac), // 青（加深）
            rgb_const(0x1a5fd6), // 蓝（加深）
            rgb_const(0x5a6982), // 灰蓝（加深）
        ]
    } else {
        [
            rgb_const(0xffc13d),
            rgb_const(0x50c8ff),
            rgb_const(0x6096ff),
            rgb_const(0x94a3b8),
        ]
    }
}

// ---------- 颜色工具 ----------

/// 同色减透明度：对应 egui gamma_multiply(α) 在本应用的用法
/// （半透明叠加层/淡填充）。GPUI 中 Hsla/Rgba 的 opacity() 同义
pub fn faded(c: Rgba, a: f32) -> Hsla {
    Hsla::from(c).opacity(a.clamp(0.0, 1.0))
}

/// 线性插值两色（flash 衰减/残影淡出用）：t=0 返回 from，t=1 返回 to
pub fn lerp_color(from: Rgba, to: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    Rgba {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

// ---------- 字体加载 ----------

/// 从 Windows 字体目录按优先级加载第一个存在的字体文件字节
fn load_font_bytes(candidates: &[&str]) -> Option<Vec<u8>> {
    for name in candidates {
        let path = std::path::PathBuf::from("C:\\Windows\\Fonts").join(name);
        if let Ok(bytes) = std::fs::read(&path) {
            tracing::info!("load font: {}", path.display());
            return Some(bytes);
        }
    }
    None
}

/// 注入 Windows 系统字体到 GPUI 文本系统。
/// GPUI 无字体族栈机制，文字渲染时的中英混排回退由其内部按字形覆盖自动处理
/// （cosmic-text 后端按 fallback 链找字形）；这里把两套字体都注册进系统，
/// 组件侧正文用 "Microsoft YaHei"、代码/数字列用 "Cascadia Code" 显式指定族名。
/// 失败（如非 Windows 环境）仅记日志，GPUI 会退回内置字体
pub fn apply_fonts(cx: &App) {
    let ts = cx.text_system();
    let mut fonts = Vec::new();
    if let Some(b) = load_font_bytes(&[
        "CascadiaCode.ttf",
        "CascadiaMono.ttf",
        "consola.ttf",
        "lucon.ttf",
    ]) {
        fonts.push(std::borrow::Cow::Owned(b));
    }
    if let Some(b) = load_font_bytes(&[
        "msyh.ttc",
        "msyh.ttf",
        "msyhbd.ttc",
        "simhei.ttf",
        "Deng.ttf",
    ]) {
        fonts.push(std::borrow::Cow::Owned(b));
    }
    if fonts.is_empty() {
        tracing::warn!("未找到系统字体，回退 GPUI 内置字体");
        return;
    }
    if let Err(e) = ts.add_fonts(fonts) {
        tracing::error!("字体注册失败: {e}");
    }
}

/// 正文（中英混排）字体族名
pub const FONT_UI: &str = "Microsoft YaHei";
/// 等宽数字/代码字体族名（表格价格列、交易对代码等）
pub const FONT_MONO: &str = "Cascadia Code";

// ---------- 测试 ----------

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_util::theme_lock;

    #[test]
    fn font_scale_tokens_track_font_step() {
        let _g = theme_lock();
        set_font_size_str("small");
        assert_eq!(font_body(), px(14.0));
        set_font_size_str("large");
        assert_eq!(font_body(), px(14.0 * 1.3));
    }

    #[test]
    fn cur_flips_up_down_on_red_up() {
        let _lock = theme_lock();
        let green = cur();
        set_price_dir_str("red_up");
        let red = cur();
        assert_eq!(green.up, red.down);
        assert_eq!(green.down, red.up);
        set_price_dir_str("green_up");
    }

    #[test]
    fn theme_statics_default_and_restore() {
        // 默认基线：dark + green_up。写过后由 theme_lock 恢复，
        // 保证并行用例不被污染
        let _lock = theme_lock();
        set_mode_str("light");
        set_price_dir_str("red_up");
        assert!(is_light());
        assert_eq!(mode(), LIGHT_MODE);
        assert_eq!(PRICE_DIR.load(Ordering::Relaxed), DIR_RED_UP);
        drop(_lock);
        assert_eq!(mode(), DARK_MODE);
        assert_eq!(PRICE_DIR.load(Ordering::Relaxed), DIR_GREEN_UP);
    }

    #[test]
    fn setter_str_falls_back_to_default_on_unknown() {
        // 未知字符串回落默认（配置文件手改损坏时不会 panic）
        let _lock = theme_lock();
        set_mode_str("bogus");
        set_price_dir_str("bogus");
        assert_eq!(mode(), DARK_MODE);
        assert_eq!(PRICE_DIR.load(Ordering::Relaxed), DIR_GREEN_UP);
    }

    #[test]
    fn lerp_color_endpoints() {
        let a = rgb_const(0x000000);
        let b = rgb_const(0xffffff);
        assert_eq!(lerp_color(a, b, 0.0), a);
        assert_eq!(lerp_color(a, b, 1.0), b);
    }

    #[test]
    fn hsla_defaults_valid() {
        // faded() 经 Hsla 做透明度换算，保证该路径的构造可用（编译期 import 卫生）
        let _ = Hsla::from(rgb_const(0x808080));
        let f = faded(rgb_const(0x000000), 0.5);
        assert!((f.a - 0.5).abs() < 1e-3);
    }

    #[gpui::test]
    fn backdrop_alpha_per_theme_mode(cx: &mut App) {
        // 遮罩透明度按明暗主题分档：浅色轻遮罩、深色重遮罩。
        // 直接走真实 backdrop()（签名带 cx），不重写内部逻辑——
        // 否则实现漂移时测试仍然全绿
        let _lock = theme_lock();
        set_mode_str("light");
        let light = backdrop(cx);
        set_mode_str("dark");
        let dark = backdrop(cx);
        assert!((light.a - BACKDROP_A_LIGHT).abs() < 1e-3);
        assert!((dark.a - BACKDROP_A_DARK).abs() < 1e-3);
        assert!(dark.a > light.a);
        // 纯黑遮罩
        assert_eq!((light.l, light.s), (0.0, 0.0));
        set_mode_str("dark");
    }

    #[test]
    fn fade_tier_values_in_range() {
        // 档位 alpha 必须落在 (0,1)：越界会让 faded() 的 clamp 静默吞配置错误
        for a in [FADE_BORDER, TINT_FILL, TINT_SOFT, TINT_ZEBRA, BACKDROP_A_LIGHT, BACKDROP_A_DARK] {
            assert!(a > 0.0 && a < 1.0, "alpha tier {a} out of range");
        }
    }

    #[test]
    fn spacing_tokens_are_the_six_step_scale() {
        // 6 档间距 + 行高 token 的基准值：防手滑改档位破坏全应用节奏
        assert_eq!(SPACE_XS, 2.0);
        assert_eq!(SPACE_SM, 4.0);
        assert_eq!(SPACE_MD, 6.0);
        assert_eq!(SPACE_LG, 8.0);
        assert_eq!(SPACE_XL, 12.0);
        assert_eq!(SPACE_XXL, 16.0);
        assert_eq!(TH_H, 22.0);
        assert_eq!(TABLE_ROW_H, 28.0);
        assert_eq!(TOPBAR_H, 36.0);
    }

    #[test]
    fn font_caption_scales_with_step() {
        let _g = theme_lock();
        set_font_size_str("small");
        assert_eq!(font_caption(), px(11.0));
        set_font_size_str("medium");
        assert_eq!(font_caption(), px(11.0 * 1.15));
    }
}
