use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// 发信：host/port/username/password/from/tls/to/subject/body
pub async fn send_mail(
    host: &str,
    port: i32,
    username: &str,
    password: &str,
    from_addr: &str,
    tls: bool,
    to: &str,
    subject: &str,
    body: &str,
) -> Result<(), String> {
    if from_addr.trim().is_empty() || to.trim().is_empty() {
        return Err("from/to required".into());
    }
    let email = Message::builder()
        .from(from_addr.parse().map_err(|e| format!("bad from: {e}"))?)
        .to(to.parse().map_err(|e| format!("bad to: {e}"))?)
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body.to_string())
        .map_err(|e| format!("build message: {e}"))?;

    let builder = if tls {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)
            .map_err(|e| format!("tls: {e}"))?
            .port(port as u16)
    } else {
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
            .port(port as u16)
    };
    let builder = if !username.is_empty() {
        builder.credentials(Credentials::new(username.to_string(), password.to_string()))
    } else {
        builder
    };

    let mailer = builder.build();
    mailer.send(email).await.map_err(|e| format!("smtp send: {e}"))?;
    Ok(())
}
