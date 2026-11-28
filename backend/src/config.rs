use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub cors_origin: String,
    pub app_pin: String,
    pub jwt_secret: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .map_err(|e| format!("Invalid PORT: {e}"))?;

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL must be set".to_string())?;

        let cors_origin = env::var("CORS_ORIGIN").unwrap_or_else(|_| "*".to_string());
        let app_pin = env::var("APP_PIN").unwrap_or_else(|_| "1234".to_string());
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "gmybro-dev-secret-change-in-production".to_string());

        Ok(Self {
            port,
            database_url,
            cors_origin,
            app_pin,
            jwt_secret,
        })
    }
}
