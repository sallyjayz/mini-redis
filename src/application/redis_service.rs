use redis::{aio::MultiplexedConnection, AsyncCommands, RedisResult};

pub struct RedisService {
    conn: MultiplexedConnection,
}

impl RedisService {
    pub fn new(conn: MultiplexedConnection) -> Self {
        Self { conn }
    }

    pub async fn set_key(&mut self, key: &str, value: &str) -> RedisResult<()> {
        let _: () = self.conn.set(key, value).await?;
        Ok(())
    }

    pub async fn set_key_with_ttl(&mut self, key: &str, value: &str, ttl_secs: usize) -> RedisResult<()> {
        let _: () = redis::cmd("SET")
            .arg(key)
            .arg(value)
            .arg("EX")
            .arg(ttl_secs)
            .query_async(&mut self.conn)
            .await?;
        Ok(())
    }

    pub async fn get_key(&mut self, key: &str) -> RedisResult<Option<String>> {
        // Option so missing key becomes None (instead of error)
        let v: Option<String> = self.conn.get(key).await?;
        Ok(v)
    }

    pub async fn del_key(&mut self, key: &str) -> RedisResult<u64> {
        let deleted: u64 = self.conn.del(key).await?;
        Ok(deleted)
    }
}