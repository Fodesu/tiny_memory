use serde::Deserialize;
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Hash)]
pub struct DatabaseConfig {
    pub username: String,
    pub password: String,
    pub host: String,
    pub database: String,
    pub poolsize: u32,
}

impl DatabaseConfig {
    pub fn new(
        username: String,
        password: String,
        host: String,
        database: String,
        poolsize: u32,
    ) -> Self {
        Self {
            username,
            password,
            host,
            database,
            poolsize,
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Hash)]
pub struct Config {
    pub database: DatabaseConfig,
}

impl Config {
    pub fn new() -> Result<Self, config::ConfigError> {
        dotenvy::dotenv().ok();
        let config = config::Config::builder()
            .add_source(config::File::with_name("config/config.toml"))
            .add_source(
                config::Environment::with_prefix("TINY_MEMORY")
                    .prefix_separator("_")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?;
        config.try_deserialize()
    }
}

pub static CONFIG: once_cell::sync::Lazy<Config> =
    once_cell::sync::Lazy::new(|| Config::new().unwrap());

#[cfg(test)]
mod test {
    use super::CONFIG;

    #[test]
    fn test_config() {
        let config = &CONFIG;
        assert_eq!(config.database.username, "postgres");
        assert_eq!(config.database.password, "postgres");
        assert_eq!(config.database.host, "localhost");
        assert_eq!(config.database.database, "tiny_memory");
        assert_eq!(config.database.poolsize, 5);
    }
}
