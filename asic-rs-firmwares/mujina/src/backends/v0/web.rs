use std::{net::IpAddr, time::Duration};

use anyhow::{Context, bail};
use asic_rs_core::{
    data::command::MinerCommand,
    traits::miner::{APIClient, WebAPIClient},
};
use async_trait::async_trait;
use once_cell::sync::OnceCell;
use reqwest::{Client, Method};
use serde_json::Value;

/// Client for Mujina's REST API (`/api/v0/...`).
#[derive(Debug)]
pub struct MujinaWebAPI {
    client: OnceCell<Client>,
    pub ip: IpAddr,
    port: u16,
    timeout: Duration,
}

impl MujinaWebAPI {
    pub fn new(ip: IpAddr, port: u16) -> Self {
        Self {
            client: OnceCell::new(),
            ip,
            port,
            timeout: Duration::from_secs(5),
        }
    }

    fn client(&self) -> anyhow::Result<&Client> {
        self.client.get_or_try_init(|| {
            Client::builder()
                .timeout(self.timeout)
                .build()
                .context("building HTTP client")
        })
    }
}

#[async_trait]
impl APIClient for MujinaWebAPI {
    async fn get_api_result(&self, command: &MinerCommand<&'_ str>) -> anyhow::Result<Value> {
        match command {
            MinerCommand::WebAPI {
                command,
                parameters,
            } => {
                self.send_command(command, false, parameters.clone(), Method::GET)
                    .await
            }
            _ => bail!("Cannot send a non-web command to the Mujina API"),
        }
    }
}

#[async_trait]
impl WebAPIClient for MujinaWebAPI {
    async fn send_command(
        &self,
        command: &str,
        _privileged: bool,
        parameters: Option<Value>,
        method: Method,
    ) -> anyhow::Result<Value> {
        let url = format!("http://{}:{}/api/v0/{}", self.ip, self.port, command);
        let mut request = self.client()?.request(method, &url);
        if let Some(body) = parameters {
            request = request.json(&body);
        }
        let response = request
            .send()
            .await
            .with_context(|| format!("no answer from {url}"))?;
        let status = response.status();
        if !status.is_success() {
            bail!("Mujina answered {status} for {url}");
        }
        response
            .json()
            .await
            .with_context(|| format!("unreadable answer from {url}"))
    }
}
