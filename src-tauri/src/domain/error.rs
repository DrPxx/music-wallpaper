use serde::{Deserialize, Serialize};

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    QrExpired,
    LoginCancelled,
    SessionExpired,
    AuthenticationFailed,
    PlaylistNotFound,
    PlaylistPrivate,
    LoginRequired,
    RateLimited,
    ProviderChanged,
    NetworkUnavailable,
    PartialData,
    CacheFailed,
    WallpaperFailed,
    UnsupportedPlatform,
    Cancelled,
    Internal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppErrorDto {
    pub code: ErrorCode,
    pub message: String,
    pub next_action: String,
    pub data_kept: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{message}")]
    Coded {
        code: ErrorCode,
        message: String,
        next_action: String,
        data_kept: String,
    },
}

impl AppError {
    pub fn new(
        code: ErrorCode,
        message: impl Into<String>,
        next_action: impl Into<String>,
        data_kept: impl Into<String>,
    ) -> Self {
        Self::Coded {
            code,
            message: message.into(),
            next_action: next_action.into(),
            data_kept: data_kept.into(),
        }
    }

    pub fn qr_expired() -> Self {
        Self::new(
            ErrorCode::QrExpired,
            "二维码已过期",
            "点击刷新二维码后重新用网易云 App 扫描",
            "未登录，本地缓存未改动",
        )
    }

    pub fn login_cancelled() -> Self {
        Self::new(
            ErrorCode::LoginCancelled,
            "已取消本次扫码登录",
            "需要登录时再重新获取二维码",
            "未登录，本地缓存未改动",
        )
    }

    pub fn session_expired() -> Self {
        Self::new(
            ErrorCode::SessionExpired,
            "登录已失效",
            "重新扫码登录后即可继续同步歌单；已缓存壁纸仍可使用",
            "已缓存的歌单和封面仍保留",
        )
    }

    pub fn login_required() -> Self {
        Self::new(
            ErrorCode::LoginRequired,
            "需要先登录网易云账号",
            "使用网易云 App 扫码登录",
            "已缓存壁纸仍可离线使用",
        )
    }

    pub fn authentication_failed(message: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::AuthenticationFailed,
            message,
            "刷新二维码后重试，或稍后再试",
            "未写入新的登录会话",
        )
    }

    pub fn playlist_not_found() -> Self {
        Self::new(
            ErrorCode::PlaylistNotFound,
            "找不到这首歌单",
            "返回歌单列表重新选择",
            "其他已缓存歌单不受影响",
        )
    }

    pub fn playlist_private() -> Self {
        Self::new(
            ErrorCode::PlaylistPrivate,
            "没有权限访问这首歌单",
            "请选择当前账号创建或已收藏的歌单",
            "其他已缓存歌单不受影响",
        )
    }

    pub fn rate_limited() -> Self {
        Self::new(
            ErrorCode::RateLimited,
            "请求过于频繁，网易云暂时限制了访问",
            "等待一两分钟后再试，不要连续刷新",
            "已下载的封面会保留",
        )
    }

    pub fn provider_changed() -> Self {
        Self::new(
            ErrorCode::ProviderChanged,
            "网易云返回的数据格式与预期不符，接口可能已变化",
            "可改用演示歌单预览壁纸，或稍后再试登录",
            "已缓存内容仍可离线使用",
        )
    }

    pub fn network() -> Self {
        Self::new(
            ErrorCode::NetworkUnavailable,
            "当前无法连接网易云",
            "检查网络后重试；离线时可继续使用已缓存壁纸",
            "已缓存的歌单和封面仍保留",
        )
    }

    pub fn partial_data(message: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::PartialData,
            message,
            "可以继续生成壁纸，或稍后重试失败项",
            "已成功的封面会保留",
        )
    }

    pub fn cache(message: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::CacheFailed,
            message,
            "检查磁盘空间后重试，或清理未使用缓存",
            "已写入的有效缓存文件会保留",
        )
    }

    pub fn wallpaper(message: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::WallpaperFailed,
            message,
            "打开控制台后点击「修复壁纸」，或先使用预览模式",
            "歌单缓存未改动",
        )
    }

    pub fn unsupported() -> Self {
        Self::new(
            ErrorCode::UnsupportedPlatform,
            "当前系统不是 Windows，无法挂载桌面壁纸",
            "可在预览中查看专辑墙效果",
            "本地缓存不受影响",
        )
    }

    pub fn cancelled() -> Self {
        Self::new(
            ErrorCode::Cancelled,
            "操作已取消",
            "可以重新开始导入或登录",
            "已完成的部分会保留",
        )
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::Internal,
            message,
            "查看日志后重试，或重启应用",
            "已缓存数据通常仍可用",
        )
    }

    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Coded { code, .. } => code.clone(),
        }
    }

    pub fn into_dto(self) -> AppErrorDto {
        match self {
            Self::Coded {
                code,
                message,
                next_action,
                data_kept,
            } => AppErrorDto {
                code,
                message,
                next_action,
                data_kept,
            },
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.clone_dto().serialize(serializer)
    }
}

impl AppError {
    fn clone_dto(&self) -> AppErrorDto {
        match self {
            Self::Coded {
                code,
                message,
                next_action,
                data_kept,
            } => AppErrorDto {
                code: code.clone(),
                message: message.clone(),
                next_action: next_action.clone(),
                data_kept: data_kept.clone(),
            },
        }
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() || err.is_connect() {
            Self::network()
        } else {
            tracing::warn!(error = %sanitize(&err.to_string()), "http error");
            Self::network()
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        tracing::warn!(error = %sanitize(&err.to_string()), "io error");
        Self::cache("读写本地文件失败")
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        tracing::warn!(error = %sanitize(&err.to_string()), "json error");
        Self::provider_changed()
    }
}

pub fn sanitize(input: &str) -> String {
    let mut out = input.to_string();
    for key in [
        "MUSIC_U",
        "MUSIC_A_T",
        "MUSIC_R_T",
        "__csrf",
        "csrf",
        "Set-Cookie",
        "cookie",
        "Cookie",
        "encSecKey",
        "params=",
    ] {
        if out.to_ascii_lowercase().contains(&key.to_ascii_lowercase()) {
            out = format!("[redacted:{key}]");
            break;
        }
    }
    if out.len() > 240 {
        out.truncate(240);
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dto_never_contains_cookie_keys() {
        let err = AppError::authentication_failed("扫码失败");
        let json = serde_json::to_string(&err).unwrap();
        assert!(!json.to_ascii_lowercase().contains("cookie"));
        assert!(!json.contains("MUSIC_U"));
        let dto: AppErrorDto = serde_json::from_str(&json).unwrap();
        assert_eq!(dto.code, ErrorCode::AuthenticationFailed);
        assert!(!dto.next_action.is_empty());
    }

    #[test]
    fn sanitize_redacts_cookie_like_strings() {
        assert_eq!(
            sanitize("Cookie: MUSIC_U=secret-value"),
            "[redacted:MUSIC_U]"
        );
    }
}
