use reqwest::blocking::Client;
use serde_json::Value;
use std::{env, error::Error, io, io::Write, time::Duration};
use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};

pub fn writer(
    service: &str,
    environment: &str,
) -> Result<(NonBlocking, WorkerGuard), Box<dyn Error>> {
    let url = env::var("OPENOBSERVE_URL").unwrap_or_else(|_| "http://127.0.0.1:5080".into());
    Ok(tracing_appender::non_blocking(OpenObserve {
        endpoint: format!(
            "{}/api/default/applications/_json",
            url.trim_end_matches('/')
        ),
        user: env::var("OPENOBSERVE_USER")?,
        password: env::var("OPENOBSERVE_PASSWORD")?,
        service: service.into(),
        environment: environment.into(),
        client: None,
    }))
}

struct OpenObserve {
    endpoint: String,
    user: String,
    password: String,
    service: String,
    environment: String,
    client: Option<Client>,
}

impl OpenObserve {
    fn send(&mut self, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
        let mut record: Value = serde_json::from_slice(bytes)?;
        record["service"] = self.service.as_str().into();
        record["environment"] = self.environment.as_str().into();
        if let Some(level) = record["level"].as_str() {
            record["level"] = level.to_ascii_lowercase().into();
        }
        if self.client.is_none() {
            self.client = Some(
                Client::builder()
                    .timeout(Duration::from_secs(2))
                    .redirect(reqwest::redirect::Policy::none())
                    .build()?,
            );
        }
        let result: Value = self
            .client
            .as_ref()
            .unwrap()
            .post(&self.endpoint)
            .basic_auth(&self.user, Some(&self.password))
            .json(&[record])
            .send()?
            .error_for_status()?
            .json()?;
        if result["status"][0]["successful"] != 1 {
            return Err("OpenObserve rejected the record".into());
        }
        Ok(())
    }
}

impl Write for OpenObserve {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.send(bytes).is_err() {
            io::stderr().write_all(bytes)?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
