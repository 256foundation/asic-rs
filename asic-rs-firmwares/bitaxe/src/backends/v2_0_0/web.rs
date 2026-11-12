use std::{
    net::{IpAddr, SocketAddr},
    time::Duration,
};

use once_cell::sync::OnceCell;

use anyhow::{self, Context, ensure};
use asic_rs_core::{
    data::{command::MinerCommand, firmware::FirmwareImage},
    traits::miner::{APIClient, WebAPIClient},
};
use async_trait::async_trait;
use reqwest::{Client, Method, Response, header, redirect, retry};
use serde_json::{Value, from_slice};
use tokio::{sync::Mutex, time::timeout};

use crate::backends::releases;

/// Bitaxe WebAPI client for communicating with Bitaxe and similar miners
#[derive(Debug)]
pub struct BitaxeWebAPI {
    client: OnceCell<Client>,
    pub ip: IpAddr,
    port: u16,
    timeout: Duration,
    retries: u32,
    firmware_update: Mutex<()>,
}

#[async_trait]
#[allow(dead_code)]
pub(in crate::backends) trait Bitaxe200WebAPI: WebAPIClient {
    /// Get system information
    async fn system_info(&self) -> anyhow::Result<Value> {
        self.send_command("system/info", false, None, Method::GET)
            .await
    }

    /// Get swarm information
    async fn swarm_info(&self) -> anyhow::Result<Value> {
        self.send_command("swarm/info", false, None, Method::GET)
            .await
    }

    /// Restart the system
    async fn restart(&self) -> anyhow::Result<Value> {
        self.send_command("system/restart", false, None, Method::POST)
            .await
    }

    /// Update system settings
    async fn update_settings(&self, config: Value) -> anyhow::Result<Value> {
        self.send_command("system", false, Some(config), Method::PATCH)
            .await
    }
}

#[async_trait]
impl APIClient for BitaxeWebAPI {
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
impl WebAPIClient for BitaxeWebAPI {
    /// Send a command to the miner
    async fn send_command(
        &self,
        command: &str,
        _privileged: bool,
        parameters: Option<Value>,
        method: Method,
    ) -> anyhow::Result<Value> {
        let url = format!("http://{}:{}/api/{}", self.ip, self.port, command);

        for attempt in 0..=self.retries {
            let result = self
                .execute_request(&url, &method, parameters.clone())
                .await;

            match result {
                Ok(response) => {
                    if response.status().is_success() {
                        let parsed = if method == Method::PATCH {
                            // AxeOS can acknowledge a settings update with an empty body.
                            match response.bytes().await {
                                Ok(body) if body.is_empty() => Ok(Value::Null),
                                Ok(body) => from_slice(&body).map_err(|e| e.to_string()),
                                Err(e) => Err(e.to_string()),
                            }
                        } else {
                            response.json().await.map_err(|e| e.to_string())
                        };
                        match parsed {
                            Ok(json_data) => return Ok(json_data),
                            Err(e) => {
                                if attempt == self.retries {
                                    Err(BitaxeError::ParseError(e))?;
                                }
                            }
                        }
                    } else if attempt == self.retries {
                        Err(BitaxeError::HttpError(response.status().as_u16()))?;
                    }
                }
                Err(e) => {
                    if attempt == self.retries {
                        Err(e)?;
                    }
                }
            }
        }

        Err(BitaxeError::MaxRetriesExceeded)?
    }
}

impl Bitaxe200WebAPI for BitaxeWebAPI {}

impl BitaxeWebAPI {
    /// Create a new Bitaxe WebAPI client
    pub fn new(ip: IpAddr, port: u16) -> Self {
        Self {
            client: OnceCell::new(),
            ip,
            port,
            timeout: Duration::from_secs(5),
            retries: 1,
            firmware_update: Mutex::new(()),
        }
    }

    pub(in crate::backends) async fn upgrade_firmware(
        &self,
        image: FirmwareImage,
    ) -> anyhow::Result<bool> {
        let _update = self
            .firmware_update
            .try_lock()
            .context("A Bitaxe firmware update is already in progress")?;
        self.upload_firmware(image).await
    }

    pub(in crate::backends) async fn auto_upgrade_firmware(&self) -> anyhow::Result<bool> {
        let _update = self
            .firmware_update
            .try_lock()
            .context("A Bitaxe firmware update is already in progress")?;
        let Some(image) = releases::download_update(self).await? else {
            return Ok(false);
        };
        self.upload_firmware(image).await
    }

    async fn upload_firmware(&self, image: FirmwareImage) -> anyhow::Result<bool> {
        let FirmwareImage { filename, bytes } = image;
        let (endpoint, confirmation) = match filename.as_str() {
            "www.bin" => {
                // The stock AxeOS SPIFFS image fills its 3 MiB partition.
                ensure!(
                    bytes.len() == 3 * 1024 * 1024,
                    "Unexpected Bitaxe www.bin size"
                );
                ("OTAWWW", "WWW update complete")
            }
            "esp-miner.bin" => {
                // The ESP-IDF application descriptor distinguishes an app from a bootloader.
                ensure!(
                    bytes.starts_with(&[0xe9])
                        && bytes.get(32..36) == Some(0xabcd_5432_u32.to_le_bytes().as_slice()),
                    "Invalid Bitaxe application image"
                );
                ("OTA", "Firmware update complete")
            }
            _ => anyhow::bail!("Expected a Bitaxe esp-miner.bin or www.bin OTA image"),
        };

        let address = SocketAddr::new(self.ip, self.port);
        let response = Client::builder()
            .redirect(redirect::Policy::none())
            .retry(retry::never())
            .timeout(Duration::from_secs(300))
            .build()?
            .post(format!("http://{address}/api/system/{endpoint}"))
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .body(bytes)
            .send()
            .await
            .with_context(|| format!("Bitaxe did not confirm the {filename} upload"))?;
        let status = response.status();
        let body = response
            .text()
            .await
            .with_context(|| format!("Could not read the Bitaxe response for {filename}"))?;

        ensure!(
            status.is_success() && body.trim_start().starts_with(confirmation),
            "Bitaxe did not confirm the {filename} upload (HTTP {status}): {}",
            body.trim()
        );
        Ok(true)
    }

    fn build_client() -> Result<Client, BitaxeError> {
        Client::builder()
            .tcp_linger(std::time::Duration::ZERO)
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| BitaxeError::RequestError(format!("failed to create HTTP client: {e}")))
    }

    fn client(&self) -> Result<&Client, BitaxeError> {
        self.client.get_or_try_init(Self::build_client)
    }

    /// Execute the actual HTTP request
    async fn execute_request(
        &self,
        url: &str,
        method: &Method,
        parameters: Option<Value>,
    ) -> anyhow::Result<Response, BitaxeError> {
        let client = self.client()?;

        let request_builder = match *method {
            Method::GET => client.get(url),
            Method::DELETE => client.delete(url),
            Method::POST => {
                let mut builder = client.post(url);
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
            _ => return Err(BitaxeError::UnsupportedMethod(method.to_string())),
        };

        let request = request_builder
            .timeout(self.timeout)
            .build()
            .map_err(|e| BitaxeError::RequestError(e.to_string()))?;

        let response = timeout(self.timeout, client.execute(request))
            .await
            .map_err(|_| BitaxeError::Timeout)?
            .map_err(|e| BitaxeError::NetworkError(e.to_string()))?;
        Ok(response)
    }
}

/// Error types for Bitaxe WebAPI operations
#[derive(Debug, Clone)]
pub enum BitaxeError {
    /// Network error (connection issues, DNS resolution, etc.)
    NetworkError(String),
    /// HTTP error with status code
    HttpError(u16),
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
}

impl std::fmt::Display for BitaxeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BitaxeError::NetworkError(msg) => write!(f, "Network error: {msg}"),
            BitaxeError::HttpError(code) => write!(f, "HTTP error: {code}"),
            BitaxeError::ParseError(msg) => write!(f, "Parse error: {msg}"),
            BitaxeError::RequestError(msg) => write!(f, "Request error: {msg}"),
            BitaxeError::Timeout => write!(f, "Request timeout"),
            BitaxeError::UnsupportedMethod(method) => write!(f, "Unsupported method: {method}"),
            BitaxeError::MaxRetriesExceeded => write!(f, "Maximum retries exceeded"),
        }
    }
}

impl std::error::Error for BitaxeError {}

// Usage example
#[cfg(test)]
mod tests {
    /*
    #[tokio::test]
    async fn test_espminer_api() {
        let api = EspWebApi::new("192.168.1.100".into(), 80)
            .with_timeout(Duration::from_secs(5))
            .with_retries(3);

        // Test system info
        match api.system_info().await {
            Ok(info) => println!("System info: {:?}", info),
            Err(e) => println!("Error getting system info: {}", e),
        }
    }
     */
}
