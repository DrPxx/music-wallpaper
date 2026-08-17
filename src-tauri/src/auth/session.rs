use chrono::{Duration, Utc};
use parking_lot::Mutex;
use qrcode::render::svg;
use qrcode::QrCode;
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

use crate::auth::credential_store::{CredentialStore, SessionCookies};
use crate::domain::{
    AppError, AppResult, AuthState, AuthStatus, ProviderKind, QrLoginChallenge, QrLoginPhase,
    QrLoginStatus, UserProfile,
};
use crate::providers::Provider;

pub struct QrChallenge {
    pub id: String,
    pub unikey: String,
    pub expires_at: chrono::DateTime<Utc>,
    pub cancelled: bool,
}

pub struct AuthSession {
    pub cookies: SessionCookies,
    pub user: Option<UserProfile>,
    pub demo: bool,
    challenges: Mutex<HashMap<String, QrChallenge>>,
    store: CredentialStore,
}

impl AuthSession {
    pub fn new(store: CredentialStore) -> Self {
        Self {
            cookies: SessionCookies::default(),
            user: None,
            demo: false,
            challenges: Mutex::new(HashMap::new()),
            store,
        }
    }

    pub fn restore(&mut self) -> AppResult<AuthStatus> {
        if let Some(cookies) = self.store.load()? {
            self.cookies = cookies;
            Ok(AuthStatus::expired(None))
        } else {
            Ok(AuthStatus::anonymous())
        }
    }

    pub fn status(&self) -> AuthStatus {
        if self.demo {
            return AuthStatus::demo(self.user.clone().unwrap_or(UserProfile {
                provider: ProviderKind::Demo,
                user_id: "demo".into(),
                nickname: "演示听众".into(),
                avatar_url: None,
            }));
        }
        if self.user.is_some() && !self.cookies.is_empty() {
            AuthStatus::authenticated(self.user.clone().unwrap())
        } else if !self.cookies.is_empty() {
            AuthStatus::expired(self.user.clone())
        } else {
            AuthStatus::anonymous()
        }
    }

    pub fn begin_qr(&self, unikey: String) -> AppResult<QrLoginChallenge> {
        let id = Uuid::new_v4().to_string();
        let expires_at = Utc::now() + Duration::seconds(180);
        let url = format!("https://music.163.com/login?codekey={unikey}");
        let qr_svg = render_qr(&url)?;
        self.challenges.lock().insert(
            id.clone(),
            QrChallenge {
                id: id.clone(),
                unikey,
                expires_at,
                cancelled: false,
            },
        );
        Ok(QrLoginChallenge {
            challenge_id: id,
            qr_svg,
            expires_at: expires_at.to_rfc3339(),
        })
    }

    pub fn take_challenge(&self, challenge_id: &str) -> AppResult<QrChallenge> {
        let mut guard = self.challenges.lock();
        let challenge = guard
            .get_mut(challenge_id)
            .ok_or_else(AppError::qr_expired)?;
        if challenge.cancelled {
            return Err(AppError::login_cancelled());
        }
        if Utc::now() > challenge.expires_at {
            return Err(AppError::qr_expired());
        }
        Ok(QrChallenge {
            id: challenge.id.clone(),
            unikey: challenge.unikey.clone(),
            expires_at: challenge.expires_at,
            cancelled: challenge.cancelled,
        })
    }

    pub fn cancel(&self, challenge_id: &str) -> AppResult<()> {
        if let Some(item) = self.challenges.lock().get_mut(challenge_id) {
            item.cancelled = true;
        }
        Ok(())
    }

    pub fn apply_login(&mut self, cookies: SessionCookies, user: UserProfile) -> AppResult<()> {
        self.store.save(&cookies)?;
        self.cookies = cookies;
        self.user = Some(user);
        self.demo = false;
        Ok(())
    }

    pub fn enter_demo(&mut self, user: UserProfile) {
        self.demo = true;
        self.user = Some(user);
        self.cookies = SessionCookies::default();
    }

    pub fn logout(&mut self) -> AppResult<()> {
        self.cookies = SessionCookies::default();
        self.user = None;
        self.demo = false;
        self.challenges.lock().clear();
        self.store.clear()
    }

    pub fn require_login(&self) -> AppResult<()> {
        if self.demo || (self.user.is_some() && !self.cookies.is_empty()) {
            Ok(())
        } else {
            Err(AppError::login_required())
        }
    }
}

pub fn map_qr_code(code: i64, nickname: Option<String>) -> QrLoginStatus {
    match code {
        800 => QrLoginStatus::expired(),
        801 => QrLoginStatus::waiting_scan(),
        802 => {
            let mut status = QrLoginStatus::waiting_confirm();
            if let Some(name) = nickname {
                status.hint = format!("已扫码，请 {name} 在手机上确认登录");
            }
            status
        }
        803 => QrLoginStatus {
            phase: QrLoginPhase::Confirmed,
            user: None,
            hint: "登录成功".into(),
        },
        _ => QrLoginStatus {
            phase: QrLoginPhase::Expired,
            user: None,
            hint: "登录状态未知，请刷新二维码".into(),
        },
    }
}

pub fn profile_from_account(value: &Value) -> AppResult<UserProfile> {
    let profile = value
        .get("profile")
        .or_else(|| value.get("data").and_then(|d| d.get("profile")))
        .ok_or_else(AppError::provider_changed)?;
    let user_id = profile
        .get("userId")
        .and_then(Value::as_i64)
        .or_else(|| {
            profile
                .get("userId")
                .and_then(Value::as_u64)
                .map(|v| v as i64)
        })
        .ok_or_else(AppError::provider_changed)?;
    let nickname = profile
        .get("nickname")
        .and_then(Value::as_str)
        .unwrap_or("网易云用户")
        .to_string();
    let avatar_url = profile
        .get("avatarUrl")
        .and_then(Value::as_str)
        .map(str::to_string);
    Ok(UserProfile {
        provider: ProviderKind::Netease,
        user_id: user_id.to_string(),
        nickname,
        avatar_url,
    })
}

fn render_qr(url: &str) -> AppResult<String> {
    let code = QrCode::new(url.as_bytes()).map_err(|_| AppError::internal("无法生成二维码"))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(220, 220)
        .dark_color(svg::Color("#2a2118"))
        .light_color(svg::Color("#00000000"))
        .build())
}

pub async fn validate_or_expire(session: &mut AuthSession, provider: &Provider) -> AuthStatus {
    if session.demo {
        return session.status();
    }
    if session.cookies.is_empty() {
        return AuthStatus::anonymous();
    }
    match provider.validate_session(&session.cookies).await {
        Ok(user) => {
            session.user = Some(user.clone());
            AuthStatus::authenticated(user)
        }
        Err(err) => {
            if matches!(
                err.code(),
                crate::domain::ErrorCode::SessionExpired
                    | crate::domain::ErrorCode::AuthenticationFailed
                    | crate::domain::ErrorCode::LoginRequired
            ) {
                let _ = session.store.clear();
                session.cookies = SessionCookies::default();
                session.user = None;
                AuthStatus {
                    state: AuthState::Expired,
                    user: None,
                    session_valid: false,
                }
            } else {
                AuthStatus::expired(session.user.clone())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_qr_status_codes() {
        assert_eq!(map_qr_code(800, None).phase, QrLoginPhase::Expired);
        assert_eq!(map_qr_code(801, None).phase, QrLoginPhase::WaitingScan);
        assert_eq!(map_qr_code(802, None).phase, QrLoginPhase::WaitingConfirm);
        assert_eq!(map_qr_code(803, None).phase, QrLoginPhase::Confirmed);
    }

    #[test]
    fn qr_challenge_does_not_expose_unikey_in_dto() {
        let session = AuthSession::new(CredentialStore::memory());
        let challenge = session.begin_qr("unikey-secret".into()).unwrap();
        let json = serde_json::to_string(&challenge).unwrap();
        assert!(!json.contains("unikey-secret"));
        assert!(json.contains("challengeId") || json.contains("challenge_id"));
    }
}
