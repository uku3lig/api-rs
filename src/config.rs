use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct EnvCfg {
    #[serde(default = "default_addr")]
    pub socket_addr: String,
    pub turnstile_secret: String,
    pub channel_id: u64,
    pub bot_token: String,
    pub lastfm_key: String,
}

fn default_addr() -> String {
    "0.0.0.0:5000".into()
}
