use crate::core::config::CONFIG;
use sqlx::postgres::PgPoolOptions;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Postgres {
    username: String,
    password: String,
    host: String,
    database: String,
    poolsize: u32,
}

impl Postgres {
    fn new(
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

    fn from_config() -> Self {
        let config = &CONFIG;
        Self {
            username: config.database.username.clone(),
            password: config.database.password.clone(),
            host: config.database.host.clone(),
            database: config.database.database.clone(),
            poolsize: config.database.poolsize,
        }
    }
}

impl ToString for Postgres {
    fn to_string(&self) -> String {
        format!(
            "postgres://{}:{}@{}/{}",
            self.username, self.password, self.host, self.database
        )
    }
}

pub async fn create_pool() -> sqlx::Pool<sqlx::Postgres> {
    let postgres = Postgres::from_config();
    PgPoolOptions::new()
        .max_connections(postgres.poolsize)
        .connect(&postgres.to_string())
        .await
        .unwrap()
}

static POOL: tokio::sync::OnceCell<sqlx::Pool<sqlx::Postgres>> = tokio::sync::OnceCell::const_new();

async fn pool() -> &'static sqlx::Pool<sqlx::Postgres> {
    POOL.get_or_init(create_pool).await
}

#[cfg(test)]
mod test {
    use super::pool;

    #[tokio::test]
    async fn test_create_pool() {
        assert!(pool().await.size() > 0);
    }

    #[tokio::test]
    async fn test_version() {
        let pool = pool().await;
        let v: String = sqlx::query_scalar("SELECT version()")
            .fetch_one(pool)
            .await
            .unwrap();
        assert!(!v.is_empty());
    }
}
