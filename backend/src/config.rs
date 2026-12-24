use std::env;

const DEFAULT_DEV_JWT_SECRET: &str = "primera_loyalty_local_dev_jwt_secret_key_2026";

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expires_hours: i64,
    pub demo_mode: bool,
    pub frontend_origin: String,
    pub zalo_app_id: String,
    pub zalo_app_secret: String,
    pub zalo_redirect_uri: String,
    pub zalo_enable_appsecret_proof: bool,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let _ = dotenvy::dotenv();

        let app_host = env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let app_port = env::var("APP_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .map_err(|e| format!("Invalid APP_PORT: {e}"))?;

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL must be configured in .env".to_string())?;

        let jwt_secret =
            env::var("JWT_SECRET").unwrap_or_else(|_| DEFAULT_DEV_JWT_SECRET.to_string());

        let jwt_expires_hours = env::var("JWT_EXPIRES_HOURS")
            .unwrap_or_else(|_| "24".to_string())
            .parse::<i64>()
            .unwrap_or(24)
            .max(1);

        let demo_mode = env::var("DEMO_MODE")
            .unwrap_or_else(|_| "true".to_string())
            .eq_ignore_ascii_case("true");

        let frontend_origin =
            env::var("FRONTEND_ORIGIN").unwrap_or_else(|_| "http://localhost:5173".to_string());

        let zalo_app_id =
            env::var("ZALO_APP_ID").unwrap_or_else(|_| "3943211615741207291".to_string());
        let zalo_app_secret = env::var("ZALO_APP_SECRET").unwrap_or_default();
        let zalo_redirect_uri = env::var("ZALO_REDIRECT_URI")
            .unwrap_or_else(|_| "http://localhost:5173/auth/zalo/callback".to_string());
        let zalo_enable_appsecret_proof = env::var("ZALO_ENABLE_APPSECRET_PROOF")
            .unwrap_or_else(|_| "true".to_string())
            .eq_ignore_ascii_case("true");

        let config = Self {
            app_host,
            app_port,
            database_url,
            jwt_secret,
            jwt_expires_hours,
            demo_mode,
            frontend_origin,
            zalo_app_id,
            zalo_app_secret,
            zalo_redirect_uri,
            zalo_enable_appsecret_proof,
        };
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.database_url.trim().is_empty() {
            return Err("DATABASE_URL must not be empty".to_string());
        }
        if self.app_port == 0 {
            return Err("APP_PORT must be greater than 0".to_string());
        }
        let is_weak =
            self.jwt_secret.trim().len() < 24 || self.jwt_secret == DEFAULT_DEV_JWT_SECRET;
        if !self.demo_mode && is_weak {
            return Err(
                "JWT_SECRET must be at least 24 chars and not the default dev secret when DEMO_MODE=false"
                    .to_string(),
            );
        }
        if self.demo_mode && is_weak {
            tracing::warn!("Using default/short JWT_SECRET in DEMO_MODE=true");
        }
        Ok(())
    }
}
