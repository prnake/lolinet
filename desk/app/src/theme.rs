//! 猫眼 Catseye：lolinet 的固定美学。取值照抄 `web/src/styles/tokens.css`（那里是唯一的出处）。
//! 纯黑虚空，面板一层比一层亮一点；白胶囊主按钮；猫眼绿只给「在线 / 当前 / 主操作」。
//!
//! 两层：这里的常量给自己画的元素用；[`install`] 把同一套颜色做成 gpui-kit 的主题，
//! 让现成组件（菜单、弹层、输入框、提示、对话框、通知）也是这个样子。

use std::{
    borrow::Cow,
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};

/// macOS 启动时读系统外观。Linux 一直是猫眼深色。
static MAC_DARK: AtomicBool = AtomicBool::new(false);

pub fn boot_appearance() {
    #[cfg(target_os = "macos")]
    {
        let dark = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .ok()
            .is_some_and(|o| String::from_utf8_lossy(&o.stdout).contains("Dark"));
        MAC_DARK.store(dark, Ordering::Relaxed);
    }
}

fn mac_dark() -> bool {
    MAC_DARK.load(Ordering::Relaxed)
}

fn mac_rgb(light: u32, dark: u32, fallback: u32) -> Hsla {
    if cfg!(target_os = "macos") {
        c(rgb(if mac_dark() { dark } else { light }))
    } else {
        c(rgb(fallback))
    }
}

use gpui_kit::component::{Theme, ThemeConfig};
use gpui_kit::{App, Hsla, Pixels, Rgba, px, rgb, rgba};

fn c(v: Rgba) -> Hsla {
    v.into()
}

// 底
pub fn void() -> Hsla {
    mac_rgb(0xf2f2f7, 0x1c1c1e, 0x000000)
}
pub fn ink1() -> Hsla {
    mac_rgb(0xe5e5ea, 0x2c2c2e, 0x0a0a0c)
}
pub fn ink2() -> Hsla {
    mac_rgb(0xffffff, 0x2c2c2e, 0x111114)
}
pub fn ink3() -> Hsla {
    mac_rgb(0xf2f2f7, 0x3a3a3c, 0x18181c)
}
pub fn ink4() -> Hsla {
    mac_rgb(0xe5e5ea, 0x48484a, 0x222228)
}
/// 远程桌面和终端画面后面仍是黑的，不跟设置页的底色走。
pub fn stage() -> Hsla {
    c(rgb(0x000000))
}
/// rgb(255 255 255 / 0.07)
pub fn line1() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0xffffff1f)
        } else {
            rgba(0x3c3c432e)
        })
    } else {
        c(rgba(0xffffff12))
    }
}
/// rgb(255 255 255 / 0.12)
pub fn line2() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0xffffff33)
        } else {
            rgba(0x3c3c434d)
        })
    } else {
        c(rgba(0xffffff1f))
    }
}
/// rgb(255 255 255 / 0.22)
pub fn line3() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0xffffff47)
        } else {
            rgba(0x3c3c4366)
        })
    } else {
        c(rgba(0xffffff38))
    }
}

// 字
pub fn fg() -> Hsla {
    mac_rgb(0x1c1c1e, 0xf5f5f7, 0xf2f2f3)
}
/// 64% 白
pub fn fg2() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0xebebf599)
        } else {
            rgba(0x3c3c43b3)
        })
    } else {
        c(rgba(0xffffffa3))
    }
}
/// 42% 白
pub fn fg3() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0xebebf54d)
        } else {
            rgba(0x3c3c4399)
        })
    } else {
        c(rgba(0xffffff6b))
    }
}
/// 24% 白
pub fn fg4() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0xebebf533)
        } else {
            rgba(0x3c3c434d)
        })
    } else {
        c(rgba(0xffffff3d))
    }
}

// 白胶囊
pub fn solid() -> Hsla {
    mac_rgb(0x007aff, 0x0a84ff, 0xf2f2f3)
}
pub fn solid_hover() -> Hsla {
    mac_rgb(0x0066d6, 0x409cff, 0xffffff)
}
pub fn solid_ink() -> Hsla {
    mac_rgb(0xffffff, 0xffffff, 0x000000)
}

// 猫眼绿
pub fn eye() -> Hsla {
    mac_rgb(0x34c759, 0x30d158, 0xceff1c)
}
pub fn eye_ink() -> Hsla {
    c(rgb(0x0c0f00))
}
pub fn eye_wash() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0x30d15824)
        } else {
            rgba(0x34c7591f)
        })
    } else {
        c(rgba(0xceff1c14))
    }
}
pub fn eye_line() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0x30d15866)
        } else {
            rgba(0x34c75966)
        })
    } else {
        c(rgba(0xceff1c52))
    }
}

// 状态色
pub fn warn() -> Hsla {
    mac_rgb(0xff9500, 0xff9f0a, 0xffb224)
}
pub fn warn_wash() -> Hsla {
    if cfg!(target_os = "macos") {
        c(rgba(0xff950024))
    } else {
        c(rgba(0xffb22414))
    }
}
pub fn warn_line() -> Hsla {
    if cfg!(target_os = "macos") {
        c(rgba(0xff950066))
    } else {
        c(rgba(0xffb2244d))
    }
}
pub fn bad() -> Hsla {
    mac_rgb(0xff3b30, 0xff453a, 0xff5c49)
}
pub fn bad_wash() -> Hsla {
    if cfg!(target_os = "macos") {
        c(rgba(0xff3b3024))
    } else {
        c(rgba(0xff5c491a))
    }
}
pub fn bad_line() -> Hsla {
    if cfg!(target_os = "macos") {
        c(rgba(0xff3b3066))
    } else {
        c(rgba(0xff5c4966))
    }
}

/// 开关和勾选打开时，钮和勾的颜色。macOS 是白的。
pub fn on_ink() -> Hsla {
    if cfg!(target_os = "macos") {
        c(rgb(0xffffff))
    } else {
        eye_ink()
    }
}

/// 侧栏选中行的底。macOS 用系统蓝的淡底。
pub fn select_wash() -> Hsla {
    if cfg!(target_os = "macos") {
        c(if mac_dark() {
            rgba(0x0a84ff38)
        } else {
            rgba(0x007aff24)
        })
    } else {
        ink3()
    }
}

/// 浮在画面上的工具条：近黑、86% 不透明
pub fn glass() -> Hsla {
    c(rgba(0x0a0a0cdb))
}
/// 对话框后面压暗
pub fn scrim() -> Hsla {
    c(rgba(0x0000009e))
}
pub fn shadow() -> Hsla {
    c(rgba(0x00000099))
}

// 字体：Geist 管界面，Geist Mono 管一切机器给的东西（地址、指纹、延迟、尺寸）
pub const SANS: &str = if cfg!(target_os = "macos") {
    "PingFang SC"
} else {
    "Geist"
};
pub const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "Geist Mono"
};

// 字号：操作界面以 13 为正文
pub const T_CAP: Pixels = px(11.);
pub const T_XS: Pixels = px(12.);
pub const T_SM: Pixels = px(13.);
pub const T_MD: Pixels = px(14.);
pub const T_LG: Pixels = px(16.);
pub const T_XL: Pixels = px(22.);
pub const T_2XL: Pixels = px(32.);

// 圆角
pub const R_XS: Pixels = px(6.);
pub const R_SM: Pixels = px(8.);
pub const R_MD: Pixels = px(12.);
pub const R_LG: Pixels = if cfg!(target_os = "macos") {
    px(12.)
} else {
    px(16.)
};
pub const R_PILL: Pixels = px(999.);

/// 侧栏宽度
pub const SIDEBAR_W: Pixels = px(260.);
/// 顶栏高度（红绿灯在这一条里）
pub const BAR_H: Pixels = px(52.);

const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Medium.ttf"),
];

/// gpui-kit 主题：现成组件用的颜色。键名见 gpui-component 的 theme schema。
const THEME: &str = r##"{
  "name": "Catseye",
  "mode": "dark",
  "font.family": "Geist",
  "font.size": 13,
  "mono_font.family": "Geist Mono",
  "mono_font.size": 12,
  "radius": 8,
  "radius.lg": 16,
  "shadow": true,
  "colors": {
    "background": "#000000",
    "foreground": "#f2f2f3",
    "border": "#ffffff1f",
    "input.border": "#ffffff1f",
    "ring": "#ceff1c8c",
    "caret": "#ceff1c",
    "selection.background": "#ceff1c38",
    "overlay": "#0000009e",
    "window.border": "#ffffff1f",

    "popover.background": "#18181c",
    "popover.foreground": "#f2f2f3",
    "muted.background": "#18181c",
    "muted.foreground": "#ffffff6b",
    "accent.background": "#ffffff12",
    "accent.foreground": "#f2f2f3",

    "primary.background": "#f2f2f3",
    "primary.hover.background": "#ffffff",
    "primary.active.background": "#d6d6d8",
    "primary.foreground": "#000000",
    "secondary.background": "#18181c",
    "secondary.hover.background": "#222228",
    "secondary.active.background": "#2a2a31",
    "secondary.foreground": "#f2f2f3",

    "danger.background": "#ff5c49",
    "danger.hover.background": "#ff7a6a",
    "danger.active.background": "#e5503f",
    "danger.foreground": "#000000",
    "warning.background": "#ffb224",
    "warning.foreground": "#000000",
    "success.background": "#ceff1c",
    "success.foreground": "#0c0f00",
    "info.background": "#f2f2f3",
    "info.foreground": "#000000",

    "scrollbar.background": "#00000000",
    "scrollbar.thumb.background": "#ffffff38",
    "scrollbar.thumb.hover.background": "#ffffff5c",
    "title_bar.background": "#0a0a0c",
    "title_bar.border": "#ffffff12",
    "sidebar.background": "#0a0a0c",
    "sidebar.foreground": "#f2f2f3",
    "sidebar.border": "#ffffff12",
    "sidebar.accent.background": "#18181c",
    "sidebar.accent.foreground": "#f2f2f3",
    "sidebar.primary.background": "#f2f2f3",
    "sidebar.primary.foreground": "#000000",
    "list.background": "#00000000",
    "list.hover.background": "#ffffff0a",
    "list.active.background": "#ffffff12",
    "list.active.border": "#ceff1c",
    "skeleton.background": "#18181c",
    "switch.background": "#222228",
    "link": "#ceff1c",
    "link.hover": "#e0ff70",
    "link.active": "#b8e60f",

    "base.red": "#ff5c49",
    "base.green": "#ceff1c",
    "base.yellow": "#ffb224",
    "base.blue": "#3aa8ff",
    "base.magenta": "#e07bff",
    "base.cyan": "#5ee6d0"
  }
}"##;

const THEME_MAC_LIGHT: &str = r##"{
  "name": "Apple",
  "mode": "light",
  "font.family": "PingFang SC",
  "font.size": 13,
  "mono_font.family": "Menlo",
  "mono_font.size": 12,
  "radius": 10,
  "radius.lg": 12,
  "shadow": true,
  "colors": {
    "background": "#f2f2f7",
    "foreground": "#1c1c1e",
    "border": "#3c3c434d",
    "input.border": "#3c3c434d",
    "ring": "#007aff",
    "caret": "#007aff",
    "selection.background": "#007aff38",
    "overlay": "#00000066",
    "window.border": "#3c3c432e",
    "popover.background": "#ffffff",
    "popover.foreground": "#1c1c1e",
    "muted.background": "#f2f2f7",
    "muted.foreground": "#3c3c4399",
    "accent.background": "#007aff14",
    "accent.foreground": "#1c1c1e",
    "primary.background": "#007aff",
    "primary.hover.background": "#0066d6",
    "primary.active.background": "#0055b3",
    "primary.foreground": "#ffffff",
    "secondary.background": "#ffffff",
    "secondary.hover.background": "#f2f2f7",
    "secondary.active.background": "#e5e5ea",
    "secondary.foreground": "#1c1c1e",
    "danger.background": "#ff3b30",
    "danger.foreground": "#ffffff",
    "warning.background": "#ff9500",
    "warning.foreground": "#000000",
    "success.background": "#34c759",
    "success.foreground": "#ffffff",
    "info.background": "#007aff",
    "info.foreground": "#ffffff",
    "scrollbar.background": "#00000000",
    "scrollbar.thumb.background": "#3c3c434d",
    "title_bar.background": "#f2f2f7",
    "sidebar.background": "#f2f2f7",
    "sidebar.foreground": "#1c1c1e",
    "sidebar.border": "#3c3c432e",
    "sidebar.accent.background": "#ffffff",
    "list.hover.background": "#0000000a",
    "list.active.background": "#007aff1f",
    "list.active.border": "#007aff",
    "switch.background": "#e5e5ea",
    "link": "#007aff"
  }
}"##;

const THEME_MAC_DARK: &str = r##"{
  "name": "Apple Dark",
  "mode": "dark",
  "font.family": "PingFang SC",
  "font.size": 13,
  "mono_font.family": "Menlo",
  "mono_font.size": 12,
  "radius": 10,
  "radius.lg": 12,
  "shadow": true,
  "colors": {
    "background": "#1c1c1e",
    "foreground": "#f5f5f7",
    "border": "#ffffff33",
    "input.border": "#ffffff33",
    "ring": "#0a84ff",
    "caret": "#0a84ff",
    "selection.background": "#0a84ff38",
    "overlay": "#0000009e",
    "window.border": "#ffffff1f",
    "popover.background": "#2c2c2e",
    "popover.foreground": "#f5f5f7",
    "muted.background": "#2c2c2e",
    "muted.foreground": "#ebebf599",
    "accent.background": "#0a84ff24",
    "accent.foreground": "#f5f5f7",
    "primary.background": "#0a84ff",
    "primary.foreground": "#ffffff",
    "secondary.background": "#2c2c2e",
    "secondary.foreground": "#f5f5f7",
    "danger.background": "#ff453a",
    "danger.foreground": "#ffffff",
    "success.background": "#30d158",
    "success.foreground": "#000000",
    "sidebar.background": "#1c1c1e",
    "sidebar.foreground": "#f5f5f7",
    "list.active.border": "#0a84ff",
    "switch.background": "#39393d",
    "link": "#0a84ff"
  }
}"##;

/// 装字体和主题。在 `gpui_kit::init` 之后调。
pub fn install(cx: &mut App) {
    let fonts: Vec<Cow<'static, [u8]>> = FONTS.iter().map(|b| Cow::Borrowed(*b)).collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        tracing::warn!("装字体：{e:#}");
    }
    let theme_json = if cfg!(target_os = "macos") {
        if mac_dark() {
            THEME_MAC_DARK
        } else {
            THEME_MAC_LIGHT
        }
    } else {
        THEME
    };
    let config: ThemeConfig = match serde_json::from_str(theme_json) {
        Ok(c) => c,
        Err(e) => {
            tracing::warn!("主题：{e:#}");
            return;
        }
    };
    let config = Rc::new(config);
    Theme::update(cx, |theme| {
        theme.apply_config(&config);
        theme.font_family = SANS.into();
        theme.mono_font_family = MONO.into();
        theme.mode = if cfg!(target_os = "macos") && !mac_dark() {
            gpui_kit::component::ThemeMode::Light
        } else {
            gpui_kit::component::ThemeMode::Dark
        };
        theme.font_size = T_SM;
        theme.radius = R_SM;
        theme.radius_lg = R_LG;
        // 聚焦只把 1 px 的边描成猫眼绿（ring），不在外面再画一圈
        theme.focus_ring = false;
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn theme_json_parses() {
        let c: gpui_kit::component::ThemeConfig = serde_json::from_str(super::THEME).unwrap();
        assert!(c.mode.is_dark());
        assert_eq!(c.font_family.as_deref(), Some("Geist"));
        let light: gpui_kit::component::ThemeConfig =
            serde_json::from_str(super::THEME_MAC_LIGHT).unwrap();
        assert!(!light.mode.is_dark());
    }
}
