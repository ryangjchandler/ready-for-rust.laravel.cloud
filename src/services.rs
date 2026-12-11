use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::http::Request;
use laravel_lexicon::DashboardGate;
use subtle::ConstantTimeEq;

use crate::config::services::LexiconDashboard;

/// Opens Lexicon's dashboard to anyone in `local`, and elsewhere to whoever enters
/// `LEXICON_DASHBOARD_PASSWORD` at the browser's sign-in prompt. The app has no user accounts.
pub struct DashboardPassword;

impl DashboardGate for DashboardPassword {
    async fn allows(&self, request: &Request) -> laravel::Result<bool> {
        let config = laravel::config();

        if config.app.env.is_local() {
            return Ok(true);
        }

        let Some(expected) = config
            .section::<LexiconDashboard>()
            .password
            .clone()
            .filter(|password| !password.is_empty())
        else {
            return Ok(false);
        };

        if password(request).is_some_and(|given| bool::from(given.as_bytes().ct_eq(expected.as_bytes()))) {
            return Ok(true);
        }

        // A 401 with this header makes the browser ask for the password...
        Err(laravel::abort(401).with_header("www-authenticate", r#"Basic realm="Lexicon", charset="UTF-8""#))
    }
}

fn password(request: &Request) -> Option<String> {
    let encoded = request.header("authorization")?.strip_prefix("Basic ")?;
    let credentials = String::from_utf8(STANDARD.decode(encoded).ok()?).ok()?;

    credentials.split_once(':').map(|(_, password)| password.to_owned())
}
