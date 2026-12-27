//! Outgoing email over SMTP. Without `TURMITE_SMTP_URL`, messages go to the log (testnet only).

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, header::ContentType},
};

use crate::{
    config::{Mode, Smtp},
    error::{Error, Result},
};

#[derive(Clone)]
pub struct Mailer {
    transport: Option<AsyncSmtpTransport<Tokio1Executor>>,
    from: Option<Mailbox>,
    mode: Mode,
}

/// `smtp://` with a password and without a `tls` option sends the password in clear text. Ask for
/// STARTTLS then. `?tls=none` keeps clear text for a relay on a trusted network.
fn require_tls(raw: &str) -> String {
    match url::Url::parse(raw) {
        Ok(mut u) if u.scheme() == "smtp" && u.password().is_some() && !u.query_pairs().any(|(k, _)| k == "tls") => {
            u.query_pairs_mut().append_pair("tls", "required");
            u.to_string()
        }
        _ => raw.to_string(),
    }
}

impl Mailer {
    pub fn new(smtp: Option<&Smtp>, mode: Mode) -> Result<Self> {
        let Some(smtp) = smtp else {
            return Ok(Self { transport: None, from: None, mode });
        };
        let transport = AsyncSmtpTransport::<Tokio1Executor>::from_url(&require_tls(&smtp.url))
            .map_err(|e| Error::BadRequest(format!("TURMITE_SMTP_URL: {e}")))?
            .build();
        let from = smtp.from.parse().map_err(|e| Error::BadRequest(format!("TURMITE_SMTP_FROM: {e}")))?;
        Ok(Self { transport: Some(transport), from: Some(from), mode })
    }

    pub fn is_configured(&self) -> bool {
        self.transport.is_some()
    }

    /// Send a plain-text message. On testnet without SMTP the message is logged instead.
    pub async fn send(&self, to: &str, subject: &str, body: &str) -> Result<()> {
        let (Some(transport), Some(from)) = (&self.transport, &self.from) else {
            if self.mode.is_mainnet() {
                return Err(Error::BadRequest("Email is not set up. Set TURMITE_SMTP_URL.".into()));
            }
            tracing::warn!(%to, %subject, %body, "smtp not set up; email written to the log");
            return Ok(());
        };
        let to: Mailbox = to.parse().map_err(|e| Error::BadRequest(format!("bad email address: {e}")))?;
        let message = Message::builder()
            .from(from.clone())
            .to(to)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body.to_string())
            .map_err(|e| Error::Internal(format!("build email: {e}")))?;
        transport.send(message).await.map(|_| ()).map_err(|e| Error::Internal(format!("send email: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_never_goes_out_in_clear_text() {
        assert_eq!(require_tls("smtp://u:p%40@mail.example:587"), "smtp://u:p%40@mail.example:587?tls=required");
        for same in ["smtp://u:p@h:587?tls=none", "smtp://relay:25", "smtps://u:p@h:465", "smtp://u:p@h:587?tls=opportunistic"] {
            assert_eq!(require_tls(same), same);
        }
        let smtp = Smtp { url: "smtp://u:p@mail.example:587".into(), from: "Turmite <pay@example.com>".into() };
        assert!(Mailer::new(Some(&smtp), Mode::Mainnet).unwrap().is_configured());
    }
}
