use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

pub const SETTINGS_FILENAME: &str = "settings.json";
pub const APP_SETTINGS_KEY: &str = "app_settings";
pub const DEFAULT_SHORTCUT: &str = "CommandOrControl+G";
pub const HISTORY_LIMIT: usize = 10;

pub const CHATGPT_MODEL_ID: &str = "chatgpt";
pub const DEEPSEEK_MODEL_ID: &str = "deepseek";
pub const GROK_MODEL_ID: &str = "grok";
pub const GEMINI_MODEL_ID: &str = "gemini";
pub const QWEN_MODEL_ID: &str = "qwen";
pub const DOUBAO_MODEL_ID: &str = "doubao";

pub const CHATGPT_URL: &str = "https://chatgpt.com";
pub const DEEPSEEK_URL: &str = "https://chat.deepseek.com/";
pub const GROK_URL: &str = "https://grok.com/";
pub const GEMINI_URL: &str = "https://gemini.google.com/app";
pub const QWEN_URL: &str = "https://www.qianwen.com/chat";
pub const DOUBAO_URL: &str = "https://www.doubao.com/chat/";

const ALL_MODELS: [&str; 6] = [
    CHATGPT_MODEL_ID,
    DEEPSEEK_MODEL_ID,
    GROK_MODEL_ID,
    GEMINI_MODEL_ID,
    QWEN_MODEL_ID,
    DOUBAO_MODEL_ID,
];

pub fn default_url_for_model(model: &str) -> &'static str {
    match normalize_model_id(model) {
        DEEPSEEK_MODEL_ID => DEEPSEEK_URL,
        GROK_MODEL_ID => GROK_URL,
        GEMINI_MODEL_ID => GEMINI_URL,
        QWEN_MODEL_ID => QWEN_URL,
        DOUBAO_MODEL_ID => DOUBAO_URL,
        _ => CHATGPT_URL,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelUrls {
    pub chatgpt: String,
    pub deepseek: String,
    pub grok: String,
    pub gemini: String,
    pub qwen: String,
    pub doubao: String,
}

impl Default for ModelUrls {
    fn default() -> Self {
        Self {
            chatgpt: CHATGPT_URL.to_string(),
            deepseek: DEEPSEEK_URL.to_string(),
            grok: GROK_URL.to_string(),
            gemini: GEMINI_URL.to_string(),
            qwen: QWEN_URL.to_string(),
            doubao: DOUBAO_URL.to_string(),
        }
    }
}

impl ModelUrls {
    pub fn get(&self, model: &str) -> &str {
        match normalize_model_id(model) {
            DEEPSEEK_MODEL_ID => &self.deepseek,
            GROK_MODEL_ID => &self.grok,
            GEMINI_MODEL_ID => &self.gemini,
            QWEN_MODEL_ID => &self.qwen,
            DOUBAO_MODEL_ID => &self.doubao,
            _ => &self.chatgpt,
        }
    }

    fn field_mut(&mut self, model: &str) -> &mut String {
        match normalize_model_id(model) {
            DEEPSEEK_MODEL_ID => &mut self.deepseek,
            GROK_MODEL_ID => &mut self.grok,
            GEMINI_MODEL_ID => &mut self.gemini,
            QWEN_MODEL_ID => &mut self.qwen,
            DOUBAO_MODEL_ID => &mut self.doubao,
            _ => &mut self.chatgpt,
        }
    }

    pub fn set(&mut self, model: &str, url: String) {
        *self.field_mut(model) = url;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub model: String,
    pub urls: ModelUrls,
    pub toggle_shortcut: String,
    pub auto_launch_on_startup: bool,
    pub always_on_top: bool,
    pub menu_language: String,
    pub proxy: Option<String>,
    pub proxy_history: Vec<String>,
    pub shortcut_history: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
struct LegacyModelUrls {
    #[serde(rename = "ChatGPT")]
    chatgpt: Option<String>,
    #[serde(rename = "DeepSeek")]
    deepseek: Option<String>,
    #[serde(rename = "Grok")]
    grok: Option<String>,
    #[serde(rename = "Gemini")]
    gemini: Option<String>,
    #[serde(rename = "Qwen")]
    qwen: Option<String>,
    #[serde(rename = "Doubao")]
    doubao: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
struct LegacyAppSettings {
    model: Option<String>,
    #[serde(rename = "lastVisitedUrl")]
    last_visited_url: Option<String>,
    urls: Option<LegacyModelUrls>,
    #[serde(rename = "toggleShortcut")]
    toggle_shortcut: Option<String>,
    #[serde(rename = "autoLaunchOnStartup")]
    auto_launch_on_startup: Option<bool>,
    #[serde(rename = "alwaysOnTop")]
    always_on_top: Option<bool>,
    #[serde(rename = "menuLanguage")]
    menu_language: Option<String>,
    proxy: Option<String>,
    #[serde(rename = "proxyHistory")]
    proxy_history: Option<Vec<String>>,
    #[serde(rename = "shortcutHistory")]
    shortcut_history: Option<Vec<String>>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            model: CHATGPT_MODEL_ID.to_string(),
            urls: ModelUrls::default(),
            toggle_shortcut: DEFAULT_SHORTCUT.to_string(),
            auto_launch_on_startup: false,
            always_on_top: false,
            menu_language: "zh".to_string(),
            proxy: None,
            proxy_history: Vec::new(),
            shortcut_history: Vec::new(),
        }
    }
}

impl AppSettings {
    pub fn current_url(&self) -> String {
        let model = normalize_model_id(&self.model);
        normalized_model_url(self.urls.get(model), model)
    }

    pub fn set_model(&mut self, model: &str) {
        self.model = normalize_model_id(model).to_string();
    }

    pub fn set_current_url(&mut self, url: String) -> bool {
        let Some(url) = trim_non_empty(&url).filter(|u| is_persistable_model_url(u)) else {
            return false;
        };

        self.urls.set(&self.model, url);
        true
    }

    fn sanitize(&mut self) -> bool {
        let mut changed = false;
        let normalized_model = normalize_model_id(&self.model);

        if self.model != normalized_model {
            self.model = normalized_model.to_string();
            changed = true;
        }

        for model in ALL_MODELS {
            changed |= repair_model_url(self.urls.field_mut(model), model);
        }

        changed
    }
}

pub fn normalize_model_id(raw: &str) -> &'static str {
    match raw.to_ascii_lowercase().as_str() {
        DEEPSEEK_MODEL_ID => DEEPSEEK_MODEL_ID,
        GROK_MODEL_ID => GROK_MODEL_ID,
        GEMINI_MODEL_ID => GEMINI_MODEL_ID,
        QWEN_MODEL_ID => QWEN_MODEL_ID,
        DOUBAO_MODEL_ID => DOUBAO_MODEL_ID,
        _ => CHATGPT_MODEL_ID,
    }
}

pub fn infer_model_from_url(url: &str) -> &'static str {
    let lowered = url.to_ascii_lowercase();
    const HOST_MODELS: [(&str, &str); 5] = [
        ("deepseek.com", DEEPSEEK_MODEL_ID),
        ("grok.com", GROK_MODEL_ID),
        ("gemini.google.com", GEMINI_MODEL_ID),
        ("qianwen.com", QWEN_MODEL_ID),
        ("doubao.com", DOUBAO_MODEL_ID),
    ];

    HOST_MODELS
        .iter()
        .find_map(|(host, model)| lowered.contains(host).then_some(*model))
        .unwrap_or(CHATGPT_MODEL_ID)
}

fn is_persistable_model_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }

    let Ok(parsed) = url::Url::parse(trimmed) else {
        return false;
    };

    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }

    let host = parsed
        .host_str()
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();
    let path = parsed.path().to_ascii_lowercase();

    (match parsed.host() {
        Some(url::Host::Domain(domain)) => {
            let lowered = domain.to_ascii_lowercase();
            !matches!(lowered.as_str(), "localhost" | "tauri.localhost")
                && !lowered.ends_with(".localhost")
        }
        Some(url::Host::Ipv4(address)) => !address.is_loopback(),
        Some(url::Host::Ipv6(address)) => !address.is_loopback(),
        None => false,
    }) && !is_transient_provider_url(&host, &path)
}

fn is_transient_provider_url(host: &str, path: &str) -> bool {
    let is_openai = host == "chatgpt.com"
        || host.ends_with(".chatgpt.com")
        || host == "openai.com"
        || host.ends_with(".openai.com");

    host == "challenges.cloudflare.com"
        || path.starts_with("/cdn-cgi/challenge-platform")
        || (host == "gemini.google.com" && path.starts_with("/_/"))
        || matches!(host, "accounts.google.com" | "ogs.google.com")
        || (is_openai && path.starts_with("/auth"))
}

fn normalized_model_url(value: &str, model: &str) -> String {
    if is_persistable_model_url(value) {
        value.trim().to_string()
    } else {
        default_url_for_model(model).to_string()
    }
}

fn repair_model_url(value: &mut String, model: &str) -> bool {
    let normalized = normalized_model_url(value, model);
    if *value == normalized {
        return false;
    }

    *value = normalized;
    true
}

fn trim_non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn dedupe_history(values: Vec<String>) -> Vec<String> {
    let mut deduped = Vec::new();
    for value in values.into_iter().filter_map(|v| trim_non_empty(&v)) {
        if !deduped.contains(&value) {
            deduped.push(value);
            if deduped.len() >= HISTORY_LIMIT {
                break;
            }
        }
    }
    deduped
}

fn legacy_settings_path() -> Option<PathBuf> {
    let base = if cfg!(target_os = "macos") {
        PathBuf::from(env::var_os("HOME")?).join("Library/Application Support")
    } else if cfg!(target_os = "windows") {
        PathBuf::from(env::var_os("APPDATA")?)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?
    };

    Some(
        base.join("chathub-desktop")
            .join("config")
            .join("settings.json"),
    )
}

fn load_legacy_app_settings() -> Option<LegacyAppSettings> {
    let path = legacy_settings_path()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<LegacyAppSettings>(&raw).ok()
}

fn normalize_legacy_proxy(proxy: &str) -> Option<String> {
    match normalize_proxy(proxy) {
        Ok(Some(value)) => Some(value),
        Ok(None) => None,
        Err(_) => trim_non_empty(proxy),
    }
}

fn apply_legacy_urls(settings: &mut AppSettings, urls: LegacyModelUrls) {
    for (target, raw) in [
        (&mut settings.urls.chatgpt, urls.chatgpt),
        (&mut settings.urls.deepseek, urls.deepseek),
        (&mut settings.urls.grok, urls.grok),
        (&mut settings.urls.gemini, urls.gemini),
        (&mut settings.urls.qwen, urls.qwen),
        (&mut settings.urls.doubao, urls.doubao),
    ] {
        if let Some(url) = raw.as_deref().and_then(trim_non_empty) {
            *target = url;
        }
    }
}

fn apply_legacy_settings(settings: &mut AppSettings, legacy: LegacyAppSettings) {
    if let Some(urls) = legacy.urls {
        apply_legacy_urls(settings, urls);
    }

    if let Some(model) = legacy.model.as_deref() {
        settings.model = normalize_model_id(model).to_string();
    }

    if let Some(shortcut) = legacy.toggle_shortcut.as_deref().and_then(trim_non_empty) {
        settings.toggle_shortcut = shortcut;
    }

    if let Some(auto_launch_on_startup) = legacy.auto_launch_on_startup {
        settings.auto_launch_on_startup = auto_launch_on_startup;
    }

    if let Some(always_on_top) = legacy.always_on_top {
        settings.always_on_top = always_on_top;
    }

    if let Some(menu_language) = legacy.menu_language.as_deref() {
        settings.menu_language = if menu_language.eq_ignore_ascii_case("en") {
            "en".to_string()
        } else {
            "zh".to_string()
        };
    }

    if let Some(proxy) = legacy.proxy.as_deref().and_then(normalize_legacy_proxy) {
        settings.proxy = Some(proxy);
    }

    if let Some(proxy_history) = legacy.proxy_history {
        settings.proxy_history = dedupe_history(proxy_history);
    }

    if let Some(shortcut_history) = legacy.shortcut_history {
        settings.shortcut_history = dedupe_history(shortcut_history);
    }

    if let Some(last_visited_url) = legacy.last_visited_url.as_deref().and_then(trim_non_empty) {
        let model = infer_model_from_url(&last_visited_url);
        settings.model = model.to_string();
        settings.urls.set(model, last_visited_url);
    }
}

fn default_or_legacy_settings() -> AppSettings {
    let mut settings = AppSettings::default();
    if let Some(legacy_settings) = load_legacy_app_settings() {
        apply_legacy_settings(&mut settings, legacy_settings);
    }
    settings
}

pub fn load_app_settings(app: &AppHandle) -> AppSettings {
    // store 打开失败时退回默认配置，避免托盘/窗口初始化直接崩溃
    let Ok(store) = app.store(SETTINGS_FILENAME) else {
        log::error!("打开设置存储失败，使用默认/旧版配置");
        let mut settings = default_or_legacy_settings();
        settings.sanitize();
        return settings;
    };

    if let Some(value) = store.get(APP_SETTINGS_KEY) {
        if let Ok(mut settings) = serde_json::from_value::<AppSettings>(value) {
            if settings.sanitize() {
                save_app_settings(app, &settings);
            }
            return settings;
        }
    }

    let mut settings = default_or_legacy_settings();
    let store_str = |key: &str| store.get(key).and_then(|v| v.as_str().map(str::to_string));

    if let Some(language) = store_str("language") {
        settings.menu_language = language;
    }

    if let Some(shortcut) = store_str("shortcut") {
        settings.toggle_shortcut = shortcut;
    }

    if let Some(proxy) = store_str("proxy") {
        settings.proxy = Some(proxy);
    }

    if let Some(last_url) = store_str("last_url") {
        let model = infer_model_from_url(&last_url);
        settings.model = model.to_string();
        settings.urls.set(model, last_url);
    }

    settings.sanitize();
    save_app_settings(app, &settings);
    settings
}

pub fn save_app_settings(app: &AppHandle, settings: &AppSettings) {
    let Ok(store) = app.store(SETTINGS_FILENAME) else {
        log::error!("打开设置存储失败，本次修改不会持久化");
        return;
    };
    let value = serde_json::to_value(settings).unwrap_or_default();
    store.set(APP_SETTINGS_KEY, value);
    let _ = store.save();
}

pub fn upsert_history(history: &mut Vec<String>, value: &str) {
    if value.is_empty() {
        return;
    }

    history.retain(|item| item != value);
    history.insert(0, value.to_string());
    history.truncate(HISTORY_LIMIT);
}

pub fn remove_history(history: &mut Vec<String>, value: &str) {
    history.retain(|item| item != value);
}

pub fn normalize_proxy(raw: &str) -> Result<Option<String>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{}", trimmed)
    };

    let parsed = url::Url::parse(&candidate)
        .map_err(|_| "代理地址格式无效，请输入类似 socks5://127.0.0.1:7897 的地址".to_string())?;

    if parsed.host_str().is_none() || parsed.port().is_none() {
        return Err("代理地址格式无效，请补充主机和端口".to_string());
    }

    Ok(Some(candidate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_url_falls_back_when_internal_url_was_persisted() {
        let mut settings = AppSettings::default();
        settings.urls.chatgpt = "http://localhost:1420/".to_string();

        assert_eq!(settings.current_url(), CHATGPT_URL);
    }

    #[test]
    fn set_current_url_rejects_internal_app_urls() {
        let mut settings = AppSettings::default();

        assert!(!settings.set_current_url("tauri://localhost/".to_string()));
        assert!(!settings.set_current_url("http://localhost:1420/".to_string()));
        assert_eq!(settings.current_url(), CHATGPT_URL);
    }

    #[test]
    fn set_current_url_keeps_external_model_url() {
        let mut settings = AppSettings::default();

        assert!(settings.set_current_url("https://chatgpt.com/c/abc123".to_string()));
        assert_eq!(settings.current_url(), "https://chatgpt.com/c/abc123");
    }

    #[test]
    fn sanitize_repairs_invalid_urls() {
        let mut settings = AppSettings {
            model: "CHATGPT_URL".to_string(),
            ..Default::default()
        };
        settings.urls.chatgpt = "  http://localhost:1420/  ".to_string();
        settings.urls.deepseek = "   ".to_string();

        assert!(settings.sanitize());
        assert_eq!(settings.model, CHATGPT_MODEL_ID);
        assert_eq!(settings.urls.chatgpt, CHATGPT_URL);
        assert_eq!(settings.urls.deepseek, DEEPSEEK_URL);
    }

    #[test]
    fn current_url_falls_back_when_transient_provider_url_was_persisted() {
        let mut settings = AppSettings {
            model: GEMINI_MODEL_ID.to_string(),
            ..Default::default()
        };
        settings.urls.gemini = "https://gemini.google.com/_/bscframe".to_string();

        assert_eq!(settings.current_url(), GEMINI_URL);

        settings.model = CHATGPT_MODEL_ID.to_string();
        settings.urls.chatgpt =
            "https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/g/turnstile/test"
                .to_string();

        assert_eq!(settings.current_url(), CHATGPT_URL);
    }

    #[test]
    fn current_url_falls_back_when_chatgpt_auth_error_was_persisted() {
        let mut settings = AppSettings::default();
        settings.urls.chatgpt = "https://chatgpt.com/auth/error?error=undefined".to_string();

        assert_eq!(settings.current_url(), CHATGPT_URL);
        assert!(settings.sanitize());
        assert_eq!(settings.urls.chatgpt, CHATGPT_URL);
    }

    #[test]
    fn set_current_url_rejects_chatgpt_auth_routes() {
        let mut settings = AppSettings::default();

        assert!(
            !settings.set_current_url("https://chatgpt.com/auth/error?error=undefined".to_string())
        );
        assert_eq!(settings.current_url(), CHATGPT_URL);
    }
}
