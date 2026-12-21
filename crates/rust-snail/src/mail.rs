use anyhow::Result;

pub trait MailTransport: Send + Sync {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<()>;
}

#[derive(Debug, Default)]
pub struct LogMailTransport;

impl MailTransport for LogMailTransport {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<()> {
        tracing::info!(to, subject, body, "mail queued for delivery");
        Ok(())
    }
}
