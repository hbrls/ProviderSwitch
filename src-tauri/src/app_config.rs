use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;

/// 「启用到了哪些应用」的一组开关（Claude Desktop、OpenClaw 不参与）。
///
/// MCP 和 Skill 各生成一个同样的结构体；分成两个具名类型只是为了让 serde 的
/// 报错（`expected struct McpApps`）保持原样。
macro_rules! app_flags {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
        pub struct $name {
            #[serde(default)]
            pub mcode: bool,
            #[serde(default)]
            pub kimi: bool,
            #[serde(default)]
            pub dsh: bool,
            #[serde(default)]
            pub workbuddy: bool,
            #[serde(default)]
            pub agy: bool,
            #[serde(default)]
            pub copilot: bool,
            #[serde(default)]
            pub codebuddy: bool,
            #[serde(default)]
            pub zcode: bool,
            #[serde(default)]
            pub qoder: bool,
            #[serde(default)]
            pub claude: bool,
            #[serde(default)]
            pub codex: bool,
            #[serde(default)]
            pub gemini: bool,
            #[serde(default)]
            pub grokbuild: bool,
            #[serde(default)]
            pub opencode: bool,
            #[serde(default)]
            pub hermes: bool,
            #[serde(default)]
            pub pi: bool,
            #[serde(default)]
            pub omp: bool,
        }

        impl $name {
            /// [`Self::enabled_apps`] 的顺序：同步、移除都按它走，不要随意调整
            const ORDER: [AppType; 17] = [
                AppType::Claude,
                AppType::Codex,
                AppType::Gemini,
                AppType::GrokBuild,
                AppType::OpenCode,
                AppType::Agy,
                AppType::Copilot,
                AppType::Dsh,
                AppType::Kimi,
                AppType::WorkBuddy,
                AppType::Codebuddy,
                AppType::Mcode,
                AppType::Hermes,
                AppType::Pi,
                AppType::Omp,
                AppType::ZCode,
                AppType::Qoder,
            ];

            fn slot(&mut self, app: &AppType) -> Option<&mut bool> {
                match app {
                    AppType::Claude => Some(&mut self.claude),
                    AppType::Codex => Some(&mut self.codex),
                    AppType::Gemini => Some(&mut self.gemini),
                    AppType::GrokBuild => Some(&mut self.grokbuild),
                    AppType::OpenCode => Some(&mut self.opencode),
                    AppType::Hermes => Some(&mut self.hermes),
                    AppType::Mcode => Some(&mut self.mcode),
                    AppType::Kimi => Some(&mut self.kimi),
                    AppType::Dsh => Some(&mut self.dsh),
                    AppType::Pi => Some(&mut self.pi),
                    AppType::Omp => Some(&mut self.omp),
                    AppType::Agy => Some(&mut self.agy),
                    AppType::Copilot => Some(&mut self.copilot),
                    AppType::WorkBuddy => Some(&mut self.workbuddy),
                    AppType::Codebuddy => Some(&mut self.codebuddy),
                    AppType::ZCode => Some(&mut self.zcode),
                    AppType::Qoder => Some(&mut self.qoder),
                    AppType::OpenClaw | AppType::ClaudeDesktop | AppType::Kilo => None,
                }
            }

            /// 检查指定应用是否启用
            pub fn is_enabled_for(&self, app: &AppType) -> bool {
                // 只维护一张 `slot` 映射表；读取时复制 17 个 bool 换取不写第二张表
                self.clone().slot(app).is_some_and(|enabled| *enabled)
            }

            /// 设置指定应用的启用状态（Claude Desktop、OpenClaw 忽略）
            pub fn set_enabled_for(&mut self, app: &AppType, enabled: bool) {
                if let Some(slot) = self.slot(app) {
                    *slot = enabled;
                }
            }

            /// 获取所有启用的应用列表
            pub fn enabled_apps(&self) -> Vec<AppType> {
                Self::ORDER
                    .into_iter()
                    .filter(|app| self.is_enabled_for(app))
                    .collect()
            }

            /// 检查是否所有应用都未启用
            pub fn is_empty(&self) -> bool {
                self.enabled_apps().is_empty()
            }

            /// 仅启用指定应用（其他应用设为禁用）
            pub fn only(app: &AppType) -> Self {
                let mut apps = Self::default();
                apps.set_enabled_for(app, true);
                apps
            }
        }
    };
}

app_flags!(
    /// MCP 服务器应用状态（标记应用到哪些客户端）
    McpApps
);

/// MCP 服务器定义（v3.7.0 统一结构）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServer {
    pub id: String,
    pub name: String,
    pub server: serde_json::Value,
    pub apps: McpApps,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// MCP 配置：单客户端维度（v3.6.x 及以前，保留用于向后兼容）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct McpConfig {
    /// 以 id 为键的服务器定义（宽松 JSON 对象，包含 enabled/source 等 UI 辅助字段）
    #[serde(default)]
    pub servers: HashMap<String, serde_json::Value>,
}

impl McpConfig {
    /// 检查配置是否为空
    pub fn is_empty(&self) -> bool {
        self.servers.is_empty()
    }
}

/// MCP 根配置（v3.7.0 新旧结构并存）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRoot {
    /// 统一的 MCP 服务器存储（v3.7.0+）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servers: Option<HashMap<String, McpServer>>,

    /// 旧的分应用存储（v3.6.x 及以前，保留用于迁移）
    #[serde(default, skip_serializing_if = "McpConfig::is_empty")]
    pub claude: McpConfig,
    #[serde(
        rename = "claude-desktop",
        alias = "claudeDesktop",
        alias = "claude_desktop",
        default,
        skip_serializing_if = "McpConfig::is_empty"
    )]
    pub claude_desktop: McpConfig,
    #[serde(default, skip_serializing_if = "McpConfig::is_empty")]
    pub codex: McpConfig,
    #[serde(default, skip_serializing_if = "McpConfig::is_empty")]
    pub gemini: McpConfig,
    #[serde(default, skip_serializing_if = "McpConfig::is_empty")]
    pub grokbuild: McpConfig,
    /// OpenCode MCP 配置（v4.0.0+，实际使用 opencode.json）
    #[serde(default, skip_serializing_if = "McpConfig::is_empty")]
    pub opencode: McpConfig,
    /// OpenClaw MCP 配置（历史保留字段，OpenClaw 不通过 CC Switch 管理 MCP）
    #[serde(default, skip_serializing_if = "McpConfig::is_empty")]
    pub openclaw: McpConfig,
    /// Hermes MCP 配置（实际使用 config.yaml）
    #[serde(default, skip_serializing_if = "McpConfig::is_empty")]
    pub hermes: McpConfig,
}

impl Default for McpRoot {
    fn default() -> Self {
        Self {
            // v3.7.0+ 默认使用新的统一结构（空 HashMap）
            servers: Some(HashMap::new()),
            // 旧结构保持空，仅用于反序列化旧配置时的迁移
            claude: McpConfig::default(),
            claude_desktop: McpConfig::default(),
            codex: McpConfig::default(),
            gemini: McpConfig::default(),
            grokbuild: McpConfig::default(),
            opencode: McpConfig::default(),
            openclaw: McpConfig::default(),
            hermes: McpConfig::default(),
        }
    }
}

use crate::config::{copy_file, get_app_config_dir, get_app_config_path, write_json_file};
use crate::error::AppError;
use crate::provider::ProviderManager;

/// 应用类型。不走 serde：输出用 [`AppType::as_str`]，解析只走 [`FromStr`]（唯一的别名表）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppType {
    Claude,
    ClaudeDesktop,
    Codex,
    Gemini,
    GrokBuild,
    Kilo,
    OpenCode,
    OpenClaw,
    Hermes,
    Pi,
    Mcode,
    Kimi,
    Dsh,
    Agy,
    Omp,
    Copilot,
    WorkBuddy,
    Codebuddy,
    ZCode,
    Qoder,
}

/// 一个应用支持哪些功能。每个应用都在 [`AppType::spec`] 里写全每一项，新增应用时漏写
/// 就编译不过。前端 `src/config/appSpecs.ts` 的 `APP_SPECS` 有同样的几项，
/// `tests/config/appSpecs.json` 由这里的测试生成，前端测试拿它比对两边。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSpec {
    /// 序列化、命令参数和前端用的应用 ID
    pub id: &'static str,
    /// 累加式：供应商并存在一个 live 文件里，可以各自启用。
    ///
    /// GitHub Copilot CLI 是混合的：自带模型卡累加式写进 `providers.json`，官方登录卡仍是
    /// 启动式（只打开终端、不写文件，启动时照旧从 settings.json 导入）。
    pub additive: bool,
    /// 有完整的本地路由和故障转移（`proxy_config` 行）
    pub local_proxy: bool,
    /// 有设备级的直连 / 路由模式（`live-state.json`，`mode::controller`）。Claude Desktop 经
    /// 同一个路由服务转发，但没有 `proxy_config` 行、不做故障转移，所以只有这一项。
    pub route_mode: bool,
    /// 支持 Stack 模式（`mode::stack`）
    pub stack: bool,
    /// 支持桌面端安装探测与优雅重启（只给改了配置必须重启的桌面版做）
    pub desktop_app: bool,
    /// 改写客户端配置后要提示重启才能生效。累加式一律为 false：DSH、ZCode、WorkBuddy 和
    /// OpenCode 2.x 会自己重读配置；OpenCode 1.x 不会，由用户自己重启
    pub restart_to_apply: bool,
}

impl AppType {
    /// 这个应用的功能表。不要加 `_ =>` 分支：新增应用必须在这里写全每一项。
    pub const fn spec(&self) -> AppSpec {
        match self {
            AppType::Claude => AppSpec {
                id: "claude",
                additive: false,
                local_proxy: true,
                route_mode: true,
                stack: true,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::ClaudeDesktop => AppSpec {
                id: "claude-desktop",
                additive: false,
                local_proxy: false,
                route_mode: true,
                stack: true,
                desktop_app: true,
                restart_to_apply: true,
            },
            AppType::Codex => AppSpec {
                id: "codex",
                additive: false,
                local_proxy: true,
                route_mode: true,
                stack: true,
                desktop_app: true,
                restart_to_apply: true,
            },
            AppType::Gemini => AppSpec {
                id: "gemini",
                additive: false,
                local_proxy: true,
                route_mode: true,
                stack: false,
                desktop_app: false,
                restart_to_apply: true,
            },
            AppType::GrokBuild => AppSpec {
                id: "grokbuild",
                additive: false,
                local_proxy: true,
                route_mode: true,
                stack: false,
                desktop_app: false,
                restart_to_apply: true,
            },
            // Kilo 只提交路由状态（见 `mode::controller`），不重写客户端配置；路由数据面
            // 自带 per-provider HttpProxy，但不进故障转移队列。
            AppType::Kilo => AppSpec {
                id: "kilo",
                additive: false,
                local_proxy: false,
                route_mode: true,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::OpenCode => AppSpec {
                id: "opencode",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::OpenClaw => AppSpec {
                id: "openclaw",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Hermes => AppSpec {
                id: "hermes",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Pi => AppSpec {
                id: "pi",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Mcode => AppSpec {
                id: "mcode",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Kimi => AppSpec {
                id: "kimi",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Dsh => AppSpec {
                id: "dsh",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Agy => AppSpec {
                id: "agy",
                additive: false,
                local_proxy: true,
                route_mode: true,
                stack: true,
                desktop_app: true,
                restart_to_apply: true,
            },
            AppType::Omp => AppSpec {
                id: "omp",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Copilot => AppSpec {
                id: "copilot",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::WorkBuddy => AppSpec {
                id: "workbuddy",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::Codebuddy => AppSpec {
                id: "codebuddy",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            AppType::ZCode => AppSpec {
                id: "zcode",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
            // 国际版、国内版是同一个应用，按设备设置 `qoderEdition` 选数据目录和 CLI。
            // 累加式（同 Kimi）：卡片存库，「添加」写进所选版本 settings.json 的 providers。
            AppType::Qoder => AppSpec {
                id: "qoder",
                additive: true,
                local_proxy: false,
                route_mode: false,
                stack: false,
                desktop_app: false,
                restart_to_apply: false,
            },
        }
    }

    pub fn as_str(&self) -> &str {
        self.spec().id
    }

    /// 应用全称（产品名，不翻译）。Claude 与 Claude Desktop、Pi 与 Oh My Pi
    /// 必须能区分，用户可见的错误文案和托盘菜单都用它，不要另建映射。
    pub fn display_name(&self) -> &'static str {
        match self {
            AppType::Claude => "Claude Code",
            AppType::ClaudeDesktop => "Claude Desktop",
            AppType::Codex => "Codex",
            AppType::Gemini => "Gemini CLI",
            AppType::GrokBuild => "Grok Build",
            AppType::Kilo => "Kilo",
            AppType::OpenCode => "OpenCode",
            AppType::OpenClaw => "OpenClaw",
            AppType::Hermes => "Hermes",
            AppType::Pi => "Pi",
            AppType::Mcode => "MiniMax Code",
            AppType::Kimi => "Kimi Code",
            AppType::Dsh => "DeepSeek Harness",
            AppType::WorkBuddy => "WorkBuddy",
            AppType::Agy => "Antigravity",
            AppType::Omp => "Oh My Pi",
            AppType::Copilot => "Copilot CLI",
            AppType::Codebuddy => "CodeBuddy CLI",
            AppType::ZCode => "ZCode",
            AppType::Qoder => "Qoder CLI",
        }
    }

    /// 所有应用，按默认顺序
    pub const ALL: [AppType; 20] = [
        AppType::Claude,
        AppType::ClaudeDesktop,
        AppType::Codex,
        AppType::Gemini,
        AppType::GrokBuild,
        AppType::Kilo,
        AppType::OpenCode,
        AppType::OpenClaw,
        AppType::Hermes,
        AppType::Pi,
        AppType::Mcode,
        AppType::Kimi,
        AppType::Dsh,
        AppType::Agy,
        AppType::Omp,
        AppType::Copilot,
        AppType::WorkBuddy,
        AppType::Codebuddy,
        AppType::ZCode,
        AppType::Qoder,
    ];

    pub fn all() -> impl Iterator<Item = AppType> {
        Self::ALL.into_iter()
    }

    /// 按设置里的 `appOrder` 排好的全部应用（与前端 `orderAppIds` 同一规则）：保存的 ID
    /// 依次在前，不认识的和重复的忽略；没保存的应用插在默认顺序里它前一个应用之后，
    /// 前面都没有就放最前。
    pub fn ordered(saved: Option<&[String]>) -> Vec<AppType> {
        let mut ordered: Vec<AppType> = Vec::with_capacity(Self::ALL.len());
        for id in saved.unwrap_or_default() {
            if let Some(app) = Self::ALL.iter().find(|app| app.as_str() == id) {
                if !ordered.contains(app) {
                    ordered.push(app.clone());
                }
            }
        }
        for (index, app) in Self::ALL.iter().enumerate() {
            if ordered.contains(app) {
                continue;
            }
            let at = Self::ALL[..index]
                .iter()
                .rev()
                .find_map(|prev| ordered.iter().position(|o| o == prev))
                .map_or(0, |pos| pos + 1);
            ordered.insert(at, app.clone());
        }
        ordered
    }
}

impl std::fmt::Display for AppType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AppType {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().to_lowercase();
        match normalized.as_str() {
            "claude" => Ok(AppType::Claude),
            "claude-desktop" | "claude_desktop" | "claudedesktop" => Ok(AppType::ClaudeDesktop),
            "codex" => Ok(AppType::Codex),
            "gemini" => Ok(AppType::Gemini),
            "grokbuild" | "grok-build" | "grok_build" | "grok" => Ok(AppType::GrokBuild),
            "kilo" => Ok(AppType::Kilo),
            "opencode" => Ok(AppType::OpenCode),
            "openclaw" => Ok(AppType::OpenClaw),
            "hermes" => Ok(AppType::Hermes),
            "pi" => Ok(AppType::Pi),
            "mcode" => Ok(AppType::Mcode),
            "kimi" | "kimi-code" => Ok(AppType::Kimi),
            "dsh" | "deepseek-harness" => Ok(AppType::Dsh),
            "agy" | "antigravity" | "antigravity-cli" => Ok(AppType::Agy),
            "omp" | "oh-my-pi" | "oh_my_pi" | "ohmypi" => Ok(AppType::Omp),
            "copilot" | "copilot-cli" | "github-copilot" | "github-copilot-cli" => {
                Ok(AppType::Copilot)
            }
            "workbuddy" | "work-buddy" | "work_buddy" => Ok(AppType::WorkBuddy),
            "codebuddy" | "codebuddy-code" | "codebuddy_code" => Ok(AppType::Codebuddy),
            "zcode" | "z-code" | "z_code" => Ok(AppType::ZCode),
            "qoder" | "qoder-cli" | "qodercli" => Ok(AppType::Qoder),
            other => Err(AppError::localized(
                "unsupported_app",
                format!("不支持的应用标识: '{other}'。可选值: claude, claude-desktop, codex, gemini, grokbuild, opencode, openclaw, hermes, pi, mcode, kimi, dsh, agy, omp, copilot, workbuddy, codebuddy, zcode, qoder。"),
                format!("Unsupported app id: '{other}'. Allowed: claude, claude-desktop, codex, gemini, grokbuild, opencode, openclaw, hermes, pi, mcode, kimi, dsh, agy, omp, copilot, workbuddy, codebuddy, zcode, qoder."),
            )),
        }
    }
}

/// 通用配置片段（按应用分治）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CommonConfigSnippets {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gemini: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opencode: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openclaw: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hermes: Option<String>,
}

/// 多应用配置结构（向后兼容）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiAppConfig {
    #[serde(default = "default_version")]
    pub version: u32,
    /// 应用管理器（claude/codex）
    #[serde(flatten)]
    pub apps: HashMap<String, ProviderManager>,
    /// MCP 配置（按客户端分治）
    #[serde(default)]
    pub mcp: McpRoot,
    /// 通用配置片段（按应用分治）
    #[serde(default)]
    pub common_config_snippets: CommonConfigSnippets,
    /// Claude 通用配置片段（旧字段，用于向后兼容迁移）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_common_config_snippet: Option<String>,
}

fn default_version() -> u32 {
    2
}

impl Default for MultiAppConfig {
    fn default() -> Self {
        let mut apps = HashMap::new();
        apps.insert("claude".to_string(), ProviderManager::default());
        apps.insert("claude-desktop".to_string(), ProviderManager::default());
        apps.insert("codex".to_string(), ProviderManager::default());
        apps.insert("gemini".to_string(), ProviderManager::default());
        apps.insert("grokbuild".to_string(), ProviderManager::default());
        apps.insert("opencode".to_string(), ProviderManager::default());
        apps.insert("openclaw".to_string(), ProviderManager::default());
        apps.insert("hermes".to_string(), ProviderManager::default());
        apps.insert("agy".to_string(), ProviderManager::default());
        apps.insert("copilot".to_string(), ProviderManager::default());

        Self {
            version: 2,
            apps,
            mcp: McpRoot::default(),
            common_config_snippets: CommonConfigSnippets::default(),
            claude_common_config_snippet: None,
        }
    }
}

impl MultiAppConfig {
    /// 从文件加载配置（仅支持 v2 结构）
    pub fn load() -> Result<Self, AppError> {
        let config_path = get_app_config_path();

        if !config_path.exists() {
            log::info!("配置文件不存在，创建新的多应用配置");
            let config = Self::default();
            // 立即保存到磁盘
            config.save()?;
            return Ok(config);
        }

        // 尝试读取文件
        let content =
            std::fs::read_to_string(&config_path).map_err(|e| AppError::io(&config_path, e))?;

        // 先解析为 Value，以便严格判定是否为 v1 结构；
        // 满足：顶层同时包含 providers(object) + current(string)，且不包含 version/apps/mcp 关键键，即视为 v1
        let value: serde_json::Value =
            serde_json::from_str(&content).map_err(|e| AppError::json(&config_path, e))?;
        let is_v1 = value.as_object().is_some_and(|map| {
            let has_providers = map.get("providers").map(|v| v.is_object()).unwrap_or(false);
            let has_current = map.get("current").map(|v| v.is_string()).unwrap_or(false);
            // v1 的充分必要条件：有 providers 和 current，且 apps 不存在（version/mcp 可能存在但不作为 v2 判据）
            let has_apps = map.contains_key("apps");
            has_providers && has_current && !has_apps
        });
        if is_v1 {
            return Err(AppError::localized(
                "config.unsupported_v1",
                "检测到旧版 v1 配置格式。当前版本已不再支持运行时自动迁移。\n\n解决方案：\n1. 安装 v3.2.x 版本进行一次性自动迁移\n2. 或手动编辑 ~/.cc-switch/config.json，将顶层结构调整为：\n   {\"version\": 2, \"claude\": {...}, \"codex\": {...}, \"mcp\": {...}}\n\n",
                "Detected legacy v1 config. Runtime auto-migration is no longer supported.\n\nSolutions:\n1. Install v3.2.x for one-time auto-migration\n2. Or manually edit ~/.cc-switch/config.json to adjust the top-level structure:\n   {\"version\": 2, \"claude\": {...}, \"codex\": {...}, \"mcp\": {...}}\n\n",
            ));
        }

        // 解析 v2 结构
        let mut config: Self =
            serde_json::from_value(value).map_err(|e| AppError::json(&config_path, e))?;
        let mut updated = false;

        // 确保 gemini 应用存在（兼容旧配置文件）
        if !config.apps.contains_key("gemini") {
            config
                .apps
                .insert("gemini".to_string(), ProviderManager::default());
            updated = true;
        }

        // 执行 MCP 迁移（v3.6.x → v3.7.0）
        let migrated = config.migrate_mcp_to_unified()?;
        if migrated {
            log::info!("MCP 配置已迁移到 v3.7.0 统一结构，保存配置...");
            updated = true;
        }

        // 迁移通用配置片段：claude_common_config_snippet → common_config_snippets.claude
        if let Some(old_claude_snippet) = config.claude_common_config_snippet.take() {
            log::info!(
                "迁移通用配置：claude_common_config_snippet → common_config_snippets.claude"
            );
            config.common_config_snippets.claude = Some(old_claude_snippet);
            updated = true;
        }

        if updated {
            log::info!("配置结构已更新（包括 MCP 迁移），保存配置...");
            config.save()?;
        }

        Ok(config)
    }

    /// 保存配置到文件
    pub fn save(&self) -> Result<(), AppError> {
        let config_path = get_app_config_path();
        // 先备份旧版（若存在）到 ~/.cc-switch/config.json.bak，再写入新内容
        if config_path.exists() {
            let backup_path = get_app_config_dir().join("config.json.bak");
            if let Err(e) = copy_file(&config_path, &backup_path) {
                log::warn!("备份 config.json 到 .bak 失败: {e}");
            }
        }

        write_json_file(&config_path, self)?;
        Ok(())
    }

    /// 获取指定应用的管理器
    pub fn get_manager(&self, app: &AppType) -> Option<&ProviderManager> {
        self.apps.get(app.as_str())
    }

    /// 获取指定应用的管理器（可变引用）
    pub fn get_manager_mut(&mut self, app: &AppType) -> Option<&mut ProviderManager> {
        self.apps.get_mut(app.as_str())
    }

    /// 确保应用存在
    pub fn ensure_app(&mut self, app: &AppType) {
        if !self.apps.contains_key(app.as_str()) {
            self.apps
                .insert(app.as_str().to_string(), ProviderManager::default());
        }
    }

    /// 将 v3.6.x 的分应用 MCP 结构迁移到 v3.7.0 的统一结构
    ///
    /// 迁移策略：
    /// 1. 检查是否已经迁移（mcp.servers 是否存在）
    /// 2. 收集所有应用的 MCP，按 ID 去重合并
    /// 3. 生成统一的 McpServer 结构，标记应用到哪些客户端
    /// 4. 清空旧的分应用配置
    pub fn migrate_mcp_to_unified(&mut self) -> Result<bool, AppError> {
        // 检查是否已经是新结构
        if self.mcp.servers.is_some() {
            log::debug!("MCP 配置已是统一结构，跳过迁移");
            return Ok(false);
        }

        log::info!("检测到旧版 MCP 配置格式，开始迁移到 v3.7.0 统一结构...");

        let mut unified_servers: HashMap<String, McpServer> = HashMap::new();
        let mut conflicts = Vec::new();

        // 收集所有应用的 MCP
        for app in [
            AppType::Claude,
            AppType::Codex,
            AppType::Gemini,
            AppType::OpenCode,
        ] {
            let old_servers = match app {
                AppType::Claude => &self.mcp.claude.servers,
                AppType::ClaudeDesktop => continue, // Claude Desktop 3P profiles don't use MCP here
                AppType::Codex => &self.mcp.codex.servers,
                AppType::Gemini => &self.mcp.gemini.servers,
                AppType::GrokBuild => continue,
                AppType::Kilo => continue,
                AppType::OpenCode => &self.mcp.opencode.servers,
                AppType::OpenClaw => continue, // OpenClaw does not use CC Switch MCP management, skip
                AppType::Hermes => continue,   // Hermes didn't exist in v3.6.x, skip
                AppType::Pi
                | AppType::Mcode
                | AppType::Kimi
                | AppType::Dsh
                | AppType::ZCode
                | AppType::Qoder
                | AppType::Agy
                | AppType::Omp
                | AppType::Copilot
                | AppType::WorkBuddy
                | AppType::Codebuddy => continue, // Apps added after v3.6.x, skip
            };

            for (id, entry) in old_servers {
                let enabled = entry
                    .get("enabled")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);

                if let Some(existing) = unified_servers.get_mut(id) {
                    // 该 ID 已存在，合并 apps 字段
                    existing.apps.set_enabled_for(&app, enabled);

                    // 检测配置冲突（同 ID 但配置不同）
                    if existing.server != *entry.get("server").unwrap_or(&serde_json::json!({})) {
                        conflicts.push(format!(
                            "MCP '{id}' 在 {} 和之前的应用中配置不同，将使用首次遇到的配置",
                            app.as_str()
                        ));
                    }
                } else {
                    // 首次遇到该 MCP，创建新条目
                    let name = entry
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(id)
                        .to_string();

                    let server = entry
                        .get("server")
                        .cloned()
                        .unwrap_or(serde_json::json!({}));

                    let description = entry
                        .get("description")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());

                    let homepage = entry
                        .get("homepage")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());

                    let docs = entry
                        .get("docs")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());

                    let tags = entry
                        .get("tags")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default();

                    let mut apps = McpApps::default();
                    apps.set_enabled_for(&app, enabled);

                    unified_servers.insert(
                        id.clone(),
                        McpServer {
                            id: id.clone(),
                            name,
                            server,
                            apps,
                            description,
                            homepage,
                            docs,
                            tags,
                        },
                    );
                }
            }
        }

        // 记录冲突警告
        if !conflicts.is_empty() {
            log::warn!("MCP 迁移过程中检测到配置冲突：");
            for conflict in &conflicts {
                log::warn!("  - {conflict}");
            }
        }

        log::info!(
            "MCP 迁移完成，共迁移 {} 个服务器{}",
            unified_servers.len(),
            if !conflicts.is_empty() {
                format!("（存在 {} 个冲突）", conflicts.len())
            } else {
                String::new()
            }
        );

        // 替换为新结构
        self.mcp.servers = Some(unified_servers);

        // 清空旧的分应用配置
        self.mcp.claude = McpConfig::default();
        self.mcp.codex = McpConfig::default();
        self.mcp.gemini = McpConfig::default();

        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_type_parses_claude_desktop_aliases() {
        assert_eq!(
            "claude-desktop".parse::<AppType>().unwrap(),
            AppType::ClaudeDesktop
        );
        assert_eq!(
            "claude_desktop".parse::<AppType>().unwrap(),
            AppType::ClaudeDesktop
        );
        assert_eq!(
            "claudeDesktop".parse::<AppType>().unwrap(),
            AppType::ClaudeDesktop
        );
        assert_eq!(AppType::ClaudeDesktop.as_str(), "claude-desktop");
    }

    /// 前后端共用的应用功能表：`tests/config/appSpecs.json` 从这里生成，前端
    /// `tests/config/appSpecs.test.ts` 拿它比对 `APP_SPECS`。改了 [`AppType::spec`] 后用
    /// `CC_SWITCH_UPDATE_GOLDEN=1 cargo test app_specs_match_shared_fixture` 重新生成。
    #[test]
    fn app_specs_match_shared_fixture() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/config/appSpecs.json");
        let specs: Vec<AppSpec> = AppType::all().map(|app| app.spec()).collect();
        let expected = serde_json::to_string_pretty(&specs).unwrap() + "\n";
        if std::env::var_os("CC_SWITCH_UPDATE_GOLDEN").is_some() {
            std::fs::write(&path, &expected).unwrap();
        }
        let actual = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            actual, expected,
            "tests/config/appSpecs.json 和 AppType::spec 不一致；确认改动后用 CC_SWITCH_UPDATE_GOLDEN=1 重新生成，再同步前端 APP_SPECS"
        );
        for app in AppType::all() {
            assert_eq!(app.as_str().parse::<AppType>().unwrap(), app);
        }
    }

    #[test]
    fn app_type_parses_omp_aliases() {
        assert_eq!("omp".parse::<AppType>().unwrap(), AppType::Omp);
        assert_eq!("oh-my-pi".parse::<AppType>().unwrap(), AppType::Omp);
        assert_eq!("oh_my_pi".parse::<AppType>().unwrap(), AppType::Omp);
        assert_eq!("ohmypi".parse::<AppType>().unwrap(), AppType::Omp);
        assert_eq!("OMP".parse::<AppType>().unwrap(), AppType::Omp);
        assert_eq!(AppType::Omp.as_str(), "omp");
    }

}
