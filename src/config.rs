#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub listen_addr: String,
    pub jwt_secret: String,
    pub ofd_mode: String,
    pub log_level: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set"),
            listen_addr: std::env::var("LISTEN_ADDR")
                .unwrap_or_else(|_| "0.0.0.0:3000".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .expect("JWT_SECRET must be set"),
            ofd_mode: std::env::var("OFD_MODE")
                .unwrap_or_else(|_| "mock".to_string()),
            log_level: std::env::var("LOG_LEVEL")
                .unwrap_or_else(|_| "debug".to_string()),
        }
    }
}