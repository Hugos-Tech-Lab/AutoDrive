use log::warn;
use warp::http::StatusCode;

use crate::supabase::{Role, Supabase};

/// Who sent a request, as proven by its `Authorization: Bearer …` header.
///
/// Two kinds of credential are accepted:
/// - an API key (`adk_…`), made on the SCRIPT -> API KEY page, for the CLI;
/// - a signed-in session's Supabase access token, for the website and the
///   editor.
#[derive(Debug, Clone)]
pub struct Caller {
    pub user_id: String,
    pub username: String,
    pub role: Role,
}

impl Caller {
    /// Players may act on their own runs; lab workers on anyone's.
    pub fn may_act_on_run_of(&self, owner_name: &str) -> bool {
        self.role == Role::LabWorker || self.username == owner_name
    }
}

/// Why a request was refused, ready to send back.
#[derive(Debug, Clone)]
pub struct AuthError {
    pub status: StatusCode,
    pub message: String,
}

impl AuthError {
    fn unauthorized() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            message: "Unauthorized: sign in, or send a valid API key".into(),
        }
    }

    fn unavailable() -> Self {
        Self {
            status: StatusCode::SERVICE_UNAVAILABLE,
            message: "Could not check who you are right now, try again later".into(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }
}

pub async fn authenticate(
    supabase: &Supabase,
    auth_header: Option<&str>,
) -> Result<Caller, AuthError> {
    let token = auth_header
        .and_then(|header| header.strip_prefix("Bearer "))
        .map(str::trim)
        .unwrap_or_default();

    if token.is_empty() {
        return Err(AuthError::unauthorized());
    }

    let user_id = if token.starts_with("adk_") {
        supabase.verify_api_key(token).await
    } else {
        supabase.verify_access_token(token).await
    };

    let user_id = match user_id {
        Ok(Some(user_id)) => user_id,
        Ok(None) => return Err(AuthError::unauthorized()),
        Err(err) => {
            warn!("could not verify credentials with Supabase: {err:#}");
            return Err(AuthError::unavailable());
        }
    };

    match supabase.profile(&user_id).await {
        Ok(profile) => Ok(Caller {
            user_id,
            username: profile.username,
            role: profile.role,
        }),
        Err(err) => {
            warn!("could not read the profile of {user_id}: {err:#}");
            Err(AuthError::unavailable())
        }
    }
}

/// Authenticates the caller and checks they may act on run `run_uuid`
/// (their own, or anyone's for a lab worker).
pub async fn authorize_run(
    supabase: &Supabase,
    edge: &crate::edge_client::EdgeClient,
    auth_header: Option<&str>,
    run_uuid: &str,
) -> Result<Caller, AuthError> {
    let caller = authenticate(supabase, auth_header).await?;

    let Some(owner_name) = edge.scripts.owner_of(run_uuid) else {
        return Err(AuthError::not_found(format!(
            "No run with uuid ({run_uuid})"
        )));
    };

    if !caller.may_act_on_run_of(&owner_name) {
        return Err(AuthError::forbidden(format!(
            "Run belongs to {owner_name}: only they or a lab worker can do that"
        )));
    }

    Ok(caller)
}
