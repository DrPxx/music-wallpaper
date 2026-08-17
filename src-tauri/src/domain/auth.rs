use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ProviderKind {
    Netease,
    Demo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    pub provider: ProviderKind,
    pub user_id: String,
    pub nickname: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AuthState {
    Anonymous,
    Authenticated,
    Expired,
    Demo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    pub state: AuthState,
    pub user: Option<UserProfile>,
    pub session_valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QrLoginChallenge {
    pub challenge_id: String,
    pub qr_svg: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum QrLoginPhase {
    WaitingScan,
    WaitingConfirm,
    Confirmed,
    Expired,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QrLoginStatus {
    pub phase: QrLoginPhase,
    pub user: Option<UserProfile>,
    pub hint: String,
}

impl AuthStatus {
    pub fn anonymous() -> Self {
        Self {
            state: AuthState::Anonymous,
            user: None,
            session_valid: false,
        }
    }

    pub fn demo(user: UserProfile) -> Self {
        Self {
            state: AuthState::Demo,
            user: Some(user),
            session_valid: true,
        }
    }

    pub fn authenticated(user: UserProfile) -> Self {
        Self {
            state: AuthState::Authenticated,
            user: Some(user),
            session_valid: true,
        }
    }

    pub fn expired(user: Option<UserProfile>) -> Self {
        Self {
            state: AuthState::Expired,
            user,
            session_valid: false,
        }
    }
}

impl QrLoginStatus {
    pub fn waiting_scan() -> Self {
        Self {
            phase: QrLoginPhase::WaitingScan,
            user: None,
            hint: "打开网易云音乐 App，扫描二维码".into(),
        }
    }

    pub fn waiting_confirm() -> Self {
        Self {
            phase: QrLoginPhase::WaitingConfirm,
            user: None,
            hint: "已扫码，请在手机上确认登录".into(),
        }
    }

    pub fn confirmed(user: UserProfile) -> Self {
        Self {
            phase: QrLoginPhase::Confirmed,
            user: Some(user),
            hint: "登录成功".into(),
        }
    }

    pub fn expired() -> Self {
        Self {
            phase: QrLoginPhase::Expired,
            user: None,
            hint: "二维码已过期，请刷新".into(),
        }
    }

    pub fn cancelled() -> Self {
        Self {
            phase: QrLoginPhase::Cancelled,
            user: None,
            hint: "已取消登录".into(),
        }
    }
}
