use once_cell::sync::OnceCell;
use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};

use anyhow;
use asic_rs_core::{
    data::{command::MinerCommand, firmware::FirmwareImage},
    traits::miner::*,
};
use async_trait::async_trait;
use reqwest::{Client, Method, Response, StatusCode, multipart};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::RwLock;

/// Braiins WebAPI client
#[derive(Debug)]
#[allow(dead_code)]
pub struct BraiinsWebAPI {
    client: OnceCell<Client>,
    pub ip: IpAddr,
    port: u16,
    timeout: Duration,
    bearer_token: RwLock<Option<String>>,
    auth: MinerAuth,
}

#[async_trait]
impl APIClient for BraiinsWebAPI {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::WebAPI {
                command,
                parameters,
            } => self
                .send_command(command, false, parameters.clone(), Method::GET)
                .await
                .map_err(|e| anyhow::anyhow!(e.to_string())),
            _ => Err(anyhow::anyhow!("Cannot send non web command to web API")),
        }
    }
}

#[async_trait]
impl WebAPIClient for BraiinsWebAPI {
    /// Send a command to the Braiins miner API
    async fn send_command(
        &self,
        command: &str,
        _privileged: bool,
        parameters: Option<Value>,
        method: Method,
    ) -> anyhow::Result<Value> {
        // Ensure we're authenticated before making the request
        if let Err(e) = self.ensure_authenticated().await {
            return Err(anyhow::anyhow!("Failed to authenticate: {}", e));
        }

        let url = format!("http://{}:{}/api/v1/{}", self.ip, self.port, command);

        let mut response = self
            .execute_request(&url, &method, parameters.clone())
            .await?;

        if response.status().as_u16() == 401 {
            *self.bearer_token.write().await = None;
            self.ensure_authenticated().await?;
            response = self.execute_request(&url, &method, parameters).await?;
        }

        let status = response.status();
        if status.is_success() {
            let body = response
                .bytes()
                .await
                .map_err(|e| BraiinsError::ParseError(e.to_string()))?;
            if body.iter().all(|byte| byte.is_ascii_whitespace()) {
                Ok(Value::Null)
            } else {
                serde_json::from_slice(&body)
                    .map_err(|e| BraiinsError::ParseError(e.to_string()).into())
            }
        } else {
            // The API reports why it rejected a request in the body.
            let status = status.as_u16();
            let body = response.text().await.unwrap_or_default();
            Err(match status {
                401 => BraiinsError::Unauthorized,
                _ => BraiinsError::HttpError { status, body },
            })?
        }
    }
}

impl BraiinsWebAPI {
    /// Create a new Braiins WebAPI client
    pub fn new(ip: IpAddr, auth: MinerAuth) -> Self {
        Self {
            client: OnceCell::new(),
            ip,
            port: 80,
            timeout: Duration::from_secs(5),
            bearer_token: RwLock::new(None),
            auth,
        }
    }

    #[cfg(test)]
    pub(super) fn new_with_port(ip: IpAddr, port: u16, auth: MinerAuth) -> Self {
        let mut api = Self::new(ip, auth);
        api.port = port;
        api
    }

    pub fn set_auth(&mut self, auth: MinerAuth) {
        self.auth = auth;
        *self.bearer_token.get_mut() = None;
    }

    pub fn username(&self) -> &str {
        self.auth.username()
    }

    fn build_client() -> Result<Client, BraiinsError> {
        Client::builder()
            .tcp_linger(std::time::Duration::ZERO)
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| BraiinsError::RequestError(format!("failed to create HTTP client: {e}")))
    }

    fn client(&self) -> Result<&Client, BraiinsError> {
        self.client.get_or_try_init(Self::build_client)
    }

    /// Ensure authentication token is present, authenticate if needed.
    ///
    /// Prefers a pre-issued bearer token from the credentials; otherwise logs in
    /// with the username/password to obtain one.
    async fn ensure_authenticated(&self) -> anyhow::Result<(), BraiinsError> {
        if self.bearer_token.read().await.is_some() {
            return Ok(());
        }

        let token = match &self.auth {
            MinerAuth::TokenAuth(token) => token.expose_secret().to_string(),
            MinerAuth::UserAndPass(creds) => {
                self.authenticate(creds.password.expose_secret()).await?
            }
        };
        *self.bearer_token.write().await = Some(token);

        Ok(())
    }
    async fn authenticate(&self, password: &str) -> anyhow::Result<String, BraiinsError> {
        let username = self.auth.username();
        let unlock_payload = serde_json::json!({ "password": password, "username": username });
        let url = format!("http://{}:{}/api/v1/auth/login", self.ip, self.port);
        let client = self.client()?;

        let response = client
            .post(&url)
            .json(&unlock_payload)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|e| BraiinsError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(BraiinsError::AuthenticationFailed);
        }

        let unlock_response: Value = response
            .json()
            .await
            .map_err(|e| BraiinsError::ParseError(e.to_string()))?;

        unlock_response
            .pointer("/token")
            .and_then(|t| t.as_str())
            .map(String::from)
            .ok_or(BraiinsError::AuthenticationFailed)
    }

    pub async fn read_logs(&self) -> anyhow::Result<String> {
        if let Err(e) = self.ensure_authenticated().await {
            return Err(anyhow::anyhow!("Failed to authenticate: {}", e));
        }
        let url = format!(
            "http://{}:{}/api/v1/{}",
            self.ip, self.port, "miner/log/bosminer"
        );
        let response = self
            .execute_request_with_timeout(&url, &Method::GET, None, Duration::from_secs(60))
            .await?;

        let logs = response.text().await?;
        Ok(logs)
    }

    /// Start restoring the manufacturer stock OS.
    ///
    /// A successful response only confirms that the background restoration
    /// task started; the miner becomes unreachable while it proceeds.
    pub async fn restore_stock_os(&self) -> anyhow::Result<()> {
        self.send_command("upgrade/restore-stock", true, None, Method::POST)
            .await?;
        Ok(())
    }

    pub(super) async fn system_upgrade(&self, image: FirmwareImage) -> anyhow::Result<()> {
        self.ensure_authenticated().await?;
        let token = self
            .bearer_token
            .read()
            .await
            .clone()
            .ok_or(BraiinsError::Unauthorized)?;
        let metadata = serde_json::json!({
            "disable_cleanup": false,
            "discard_settings": false,
            "hash": format!("{:x}", Sha256::digest(&image.bytes)),
            "size": image.bytes.len(),
        });
        let form = multipart::Form::new()
            .part(
                "metadata",
                multipart::Part::text(metadata.to_string()).mime_str("application/json")?,
            )
            .part(
                "data",
                multipart::Part::bytes(image.bytes)
                    .file_name(image.filename)
                    .mime_str("application/octet-stream")?,
            );
        let address = SocketAddr::new(self.ip, self.port);
        let response = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(Duration::from_secs(300))
            .build()?
            .post(format!("http://{address}/api/v1/upgrade/system-upgrade"))
            .bearer_auth(token)
            .multipart(form)
            .send()
            .await?;
        let status = response.status();
        if status == StatusCode::UNAUTHORIZED {
            *self.bearer_token.write().await = None;
        }
        if status != StatusCode::NO_CONTENT {
            return Err(BraiinsError::HttpError {
                status: status.as_u16(),
                body: response.text().await.unwrap_or_default(),
            }
            .into());
        }
        Ok(())
    }

    /// Execute the actual HTTP request
    async fn execute_request(
        &self,
        url: &str,
        method: &Method,
        parameters: Option<Value>,
    ) -> anyhow::Result<Response, BraiinsError> {
        let client = self.client()?;

        let request_builder = match *method {
            Method::GET => client.get(url),
            Method::POST => {
                let mut builder = client.post(url);
                if let Some(params) = parameters {
                    builder = builder.json(&params);
                }
                builder
            }
            Method::PUT => {
                let mut builder = client.put(url);
                if let Some(params) = parameters {
                    builder = builder.json(&params);
                }
                builder
            }
            Method::PATCH => {
                let mut builder = client.patch(url);
                if let Some(params) = parameters {
                    builder = builder.json(&params);
                }
                builder
            }
            _ => return Err(BraiinsError::UnsupportedMethod(method.to_string())),
        };

        let mut request_builder = request_builder.timeout(self.timeout);

        // Add authentication headers if provided
        if let Some(ref token) = *self.bearer_token.read().await {
            request_builder = request_builder.header("Authorization", token.to_string());
        }

        let request = request_builder
            .build()
            .map_err(|e| BraiinsError::RequestError(e.to_string()))?;

        let response = client
            .execute(request)
            .await
            .map_err(|e| BraiinsError::NetworkError(e.to_string()))?;

        Ok(response)
    }

    async fn execute_request_with_timeout(
        &self,
        url: &str,
        method: &Method,
        parameters: Option<Value>,
        timeout: Duration,
    ) -> anyhow::Result<Response, BraiinsError> {
        let client = self.client()?;

        let request_builder = match *method {
            Method::GET => client.get(url),
            Method::POST => {
                let mut builder = client.post(url);
                if let Some(params) = parameters {
                    builder = builder.json(&params);
                }
                builder
            }
            Method::PUT => {
                let mut builder = client.put(url);
                if let Some(params) = parameters {
                    builder = builder.json(&params);
                }
                builder
            }
            Method::PATCH => {
                let mut builder = client.patch(url);
                if let Some(params) = parameters {
                    builder = builder.json(&params);
                }
                builder
            }
            _ => return Err(BraiinsError::UnsupportedMethod(method.to_string())),
        };

        let mut request_builder = request_builder.timeout(timeout);

        // Add authentication headers if provided
        if let Some(ref token) = *self.bearer_token.read().await {
            request_builder = request_builder.header("Authorization", token.to_string());
        }

        let request = request_builder
            .build()
            .map_err(|e| BraiinsError::RequestError(e.to_string()))?;

        let response = client
            .execute(request)
            .await
            .map_err(|e| BraiinsError::NetworkError(e.to_string()))?;

        Ok(response)
    }
}

/// Error types for Braiins WebAPI operations
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum BraiinsError {
    /// Network error (connection issues, DNS resolution, etc.)
    NetworkError(String),
    /// HTTP error with status code and response body
    HttpError { status: u16, body: String },
    /// JSON parsing error
    ParseError(String),
    /// Request building error
    RequestError(String),
    /// Timeout error
    Timeout,
    /// Unsupported HTTP method
    UnsupportedMethod(String),
    /// Maximum retries exceeded
    MaxRetriesExceeded,
    /// Authentication failed
    AuthenticationFailed,
    /// Unauthorized (401)
    Unauthorized,
}

impl std::fmt::Display for BraiinsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BraiinsError::NetworkError(msg) => write!(f, "Network error: {msg}"),
            BraiinsError::HttpError { status, body } if !body.trim().is_empty() => {
                write!(f, "HTTP error: {status}: {}", body.trim())
            }
            BraiinsError::HttpError { status, .. } => write!(f, "HTTP error: {status}"),
            BraiinsError::ParseError(msg) => write!(f, "Parse error: {msg}"),
            BraiinsError::RequestError(msg) => write!(f, "Request error: {msg}"),
            BraiinsError::Timeout => write!(f, "Request timeout"),
            BraiinsError::UnsupportedMethod(method) => write!(f, "Unsupported method: {method}"),
            BraiinsError::MaxRetriesExceeded => write!(f, "Maximum retries exceeded"),
            BraiinsError::AuthenticationFailed => write!(f, "Authentication failed"),
            BraiinsError::Unauthorized => write!(f, "Unauthorized access"),
        }
    }
}

impl std::error::Error for BraiinsError {}
