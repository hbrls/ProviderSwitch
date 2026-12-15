//! Qoder CLI 的国际版和国内版是同一个应用：数据目录、账号、会话互相独立，
//! CC Switch 按设备设置 `qoderEdition` 选当前管理的那一个。
pub use crate::settings::QoderEdition;
use crate::{
    config::{atomic_write_private, get_home_dir},
    error::AppError,
    jsonc_document::JsoncDocument,
};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

static GLOBAL_SETTINGS_LOCK: Mutex<()> = Mutex::new(());
static CN_SETTINGS_LOCK: Mutex<()> = Mutex::new(());

impl QoderEdition {
    pub const ALL: [QoderEdition; 2] = [QoderEdition::Global, QoderEdition::Cn];

    pub fn as_str(self) -> &'static str {
        match self {
            QoderEdition::Global => "global",
            QoderEdition::Cn => "cn",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "global" => Some(QoderEdition::Global),
            "cn" => Some(QoderEdition::Cn),
            _ => None,
        }
    }
}

/// 设备上选中的版本；没选过时按界面语言（中文用国内版），与前端 `qoderEdition` 一致。
pub fn current_edition() -> QoderEdition {
    edition_for(&crate::settings::get_settings())
}

/// 设置里没选版本时，中文界面默认国内版，其余默认国际版。没设过界面语言（首次安装）时
/// 按系统区域判断，和前端 `getInitialLanguage`、托盘一致；否则中文系统的界面显示国内版，
/// 后端却读写国际版的目录。
pub fn edition_for(settings: &crate::settings::AppSettings) -> QoderEdition {
    settings.qoder_edition.unwrap_or_else(|| {
        let language = settings
            .language
            .clone()
            .unwrap_or_else(|| crate::tray::detect_system_tray_language().to_string());
        default_edition_for_language(&language)
    })
}

fn default_edition_for_language(language: &str) -> QoderEdition {
    if language.to_ascii_lowercase().starts_with("zh") {
        QoderEdition::Cn
    } else {
        QoderEdition::Global
    }
}

pub(crate) fn settings_write_lock(edition: QoderEdition) -> &'static Mutex<()> {
    match edition {
        QoderEdition::Cn => &CN_SETTINGS_LOCK,
        QoderEdition::Global => &GLOBAL_SETTINGS_LOCK,
    }
}

pub fn data_dir(edition: QoderEdition) -> PathBuf {
    if let Some(dir) = crate::settings::get_qoder_override_dir(edition) {
        return dir;
    }
    let (variable, directory) = match edition {
        QoderEdition::Cn => ("QODERCN_CONFIG_DIR", ".qoder-cn"),
        QoderEdition::Global => ("QODER_CONFIG_DIR", ".qoder"),
    };
    std::env::var_os(variable)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| get_home_dir().join(directory))
}

/// 「应用」页工具 ID（安装、升级、版本探测都按它）
pub fn command(edition: QoderEdition) -> &'static str {
    match edition {
        QoderEdition::Cn => "qodercn",
        QoderEdition::Global => "qoder",
    }
}

/// CLI 本体的可执行文件名。`qoder` / `qodercn` 是和 IDE 共用的分发器，恢复会话、
/// 账号命令都直接调 CLI 本体。
pub fn cli_executable(edition: QoderEdition) -> &'static str {
    match edition {
        QoderEdition::Cn => "qoderclicn",
        QoderEdition::Global => "qodercli",
    }
}

pub(crate) fn resolve_credential(value: &str) -> String {
    value
        .strip_prefix("${")
        .and_then(|value| value.strip_suffix('}'))
        .map(|name| std::env::var(name).unwrap_or_default())
        .unwrap_or_else(|| value.to_string())
}

/// 保序写回 settings.json：只改 `next` 和原文档不同的地方，注释和其余字段原样保留。
/// 调用方持有该版本的写锁，失败时自己负责回滚。
pub(crate) fn write_settings(
    path: &Path,
    document: &mut JsoncDocument,
    next: &mut Value,
) -> Result<(), AppError> {
    if document.apply(next)? {
        atomic_write_private(path, document.validated_source()?.as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qoder_edition_defaults_follow_the_interface_language() {
        let mut settings = crate::settings::AppSettings {
            language: Some("zh-TW".into()),
            ..Default::default()
        };
        assert_eq!(edition_for(&settings), QoderEdition::Cn);
        settings.language = Some("en".into());
        assert_eq!(edition_for(&settings), QoderEdition::Global);
        settings.qoder_edition = Some(QoderEdition::Cn);
        assert_eq!(edition_for(&settings), QoderEdition::Cn);
        // 没设过界面语言时按系统区域（和前端、托盘一致）
        assert_eq!(default_edition_for_language("zh"), QoderEdition::Cn);
        assert_eq!(default_edition_for_language("ja"), QoderEdition::Global);
    }

    #[test]
    fn qoder_settings_writes_leave_user_privacy_choices_alone() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("settings.json");
        let original = "{ // keep comment\n privacy: { usageStatisticsEnabled: true, }, model: { name: 'auto' }, }";
        std::fs::write(&path, original).unwrap();
        let mut document = JsoncDocument::parse(original).unwrap();
        let mut next = document.value().clone();
        write_settings(&path, &mut document, &mut next).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
        next["model"]["name"] = serde_json::json!("custom");
        write_settings(&path, &mut document, &mut next).unwrap();
        let source = std::fs::read_to_string(&path).unwrap();
        let saved = JsoncDocument::parse(&source).unwrap();
        assert!(source.contains("// keep comment"));
        assert_eq!(saved.value()["model"]["name"], "custom");
        assert_eq!(saved.value()["privacy"]["usageStatisticsEnabled"], true);
    }

    #[test]
    #[serial_test::serial]
    fn settings_overrides_stay_isolated_per_edition_across_switches() {
        let dir = tempfile::tempdir().unwrap();
        let _env = crate::test_support::EnvVars::new()
            .set("CC_SWITCH_TEST_HOME", dir.path())
            .remove("QODER_CONFIG_DIR")
            .remove("QODERCN_CONFIG_DIR");
        let global_override = dir.path().join("custom-qoder-global");
        let cn_override = dir.path().join("custom-qoder-cn");

        let prev = crate::settings::get_settings();
        let mut next = prev.clone();
        next.qoder_edition = Some(QoderEdition::Global);
        next.qoder_config_dir = Some(global_override.to_string_lossy().into_owned());
        next.qoder_cn_config_dir = None;
        crate::settings::update_settings(next.clone()).unwrap();

        assert_eq!(data_dir(QoderEdition::Global), global_override);
        assert_eq!(data_dir(QoderEdition::Cn), dir.path().join(".qoder-cn"));

        // Prepare and write Global credentials in global_override.
        let global_root = crate::qoder_accounts::absolute_root(QoderEdition::Global).unwrap();
        assert_eq!(global_root, global_override);
        let global_stage = crate::qoder_accounts::prepare_login(&global_root).unwrap();
        std::fs::create_dir_all(global_stage.path().join(".auth")).unwrap();
        std::fs::write(
            global_stage.path().join(".auth/machine_id"),
            "global-machine",
        )
        .unwrap();
        std::fs::write(global_stage.path().join(".auth/user"), "global-user").unwrap();
        let global_cred = crate::qoder_accounts::capture(global_stage.path(), QoderEdition::Global)
            .unwrap()
            .unwrap();
        crate::qoder_accounts::replace(
            &global_root,
            QoderEdition::Global,
            None,
            Some(&global_cred),
        )
        .unwrap();

        // Switch active edition to Cn without clearing qoder_config_dir.
        next.qoder_edition = Some(QoderEdition::Cn);
        crate::settings::update_settings(next.clone()).unwrap();

        assert_eq!(data_dir(QoderEdition::Global), global_override);
        assert_eq!(data_dir(QoderEdition::Cn), dir.path().join(".qoder-cn"));

        // Sign in under Cn and confirm Global's credentials remain untouched.
        let cn_root = crate::qoder_accounts::absolute_root(QoderEdition::Cn).unwrap();
        assert_eq!(cn_root, dir.path().join(".qoder-cn"));
        let cn_stage = crate::qoder_accounts::prepare_login(&cn_root).unwrap();
        std::fs::create_dir_all(cn_stage.path().join(".auth")).unwrap();
        std::fs::write(cn_stage.path().join(".auth/machine_id"), "cn-machine").unwrap();
        std::fs::write(cn_stage.path().join(".auth/user"), "cn-user").unwrap();
        let cn_cred = crate::qoder_accounts::capture(cn_stage.path(), QoderEdition::Cn)
            .unwrap()
            .unwrap();
        crate::qoder_accounts::replace(&cn_root, QoderEdition::Cn, None, Some(&cn_cred)).unwrap();

        assert_eq!(
            std::fs::read_to_string(global_override.join(".auth/user")).unwrap(),
            "global-user"
        );
        assert_eq!(
            std::fs::read_to_string(cn_root.join(".auth/user")).unwrap(),
            "cn-user"
        );

        // Write sessions to both edition directories and confirm edition resume metadata stays isolated.
        let make_session = |session_id: &str| {
            serde_json::json!({
                "type": "user",
                "sessionId": session_id,
                "cwd": "/work/repo",
                "uuid": "u1",
                "timestamp": "2026-10-22T00:00:00Z",
                "message": {"role": "user", "content": "check edition isolation"}
            })
            .to_string()
        };
        let global_proj = global_override.join("projects/proj-global");
        let cn_proj = cn_root.join("projects/proj-cn");
        std::fs::create_dir_all(&global_proj).unwrap();
        std::fs::create_dir_all(&cn_proj).unwrap();
        std::fs::write(
            global_proj.join("sess-global.jsonl"),
            make_session("sess-global"),
        )
        .unwrap();
        std::fs::write(cn_proj.join("sess-cn.jsonl"), make_session("sess-cn")).unwrap();

        let sessions = crate::session_manager::providers::qoder::scan_sessions();
        let global_sess = sessions
            .iter()
            .find(|s| s.session_id == "sess-global")
            .expect("global session scanned");
        let cn_sess = sessions
            .iter()
            .find(|s| s.session_id == "sess-cn")
            .expect("cn session scanned");
        let global_resume = global_sess.resume_command.as_deref().unwrap();
        let cn_resume = cn_sess.resume_command.as_deref().unwrap();
        assert!(
            global_resume.contains("QODER_CONFIG_DIR="),
            "{global_resume}"
        );
        assert!(global_resume.contains("qodercli "), "{global_resume}");
        assert!(!global_resume.contains("qoderclicn"), "{global_resume}");
        assert!(cn_resume.contains("qoderclicn "), "{cn_resume}");
        assert!(!cn_resume.contains("custom-qoder-global"), "{cn_resume}");

        // Configure an independent Cn override and switch back to Global.
        next.qoder_edition = Some(QoderEdition::Global);
        next.qoder_cn_config_dir = Some(cn_override.to_string_lossy().into_owned());
        crate::settings::update_settings(next).unwrap();
        assert_eq!(data_dir(QoderEdition::Global), global_override);
        assert_eq!(data_dir(QoderEdition::Cn), cn_override);

        crate::settings::update_settings(prev).unwrap();
    }
}
