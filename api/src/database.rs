#[cfg(feature = "sqlite")]
use crate::model::dock::{DockingEventApi, DockingEventModel};
#[cfg(feature = "sqlite")]
use crate::model::port::{PortDataCollation, PortStatistics};
#[cfg(feature = "sqlite")]
use sqlx::{Pool, Sqlite, SqlitePool};
#[cfg(feature = "sqlite")]
use std::{env, ops::DerefMut};

#[cfg(feature = "sqlite")]
pub struct Database<T: sqlx::Database> {
    pool: Pool<T>,
}

#[cfg(feature = "sqlite")]
impl Clone for Database<Sqlite> {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
        }
    }
}

#[cfg(feature = "sqlite")]
impl Database<Sqlite> {
    pub async fn new() -> anyhow::Result<Self> {
        let pool = SqlitePool::connect(env::var("DATABASE_URL")?.as_str()).await?;
        Ok(Self { pool })
    }

    pub async fn get_port_statistics(&self, port_name: &str) -> anyhow::Result<PortStatistics> {
        let row = PortStatistics::query_from_db(port_name, &self.pool).await?;
        Ok(row)
    }

    pub async fn rebuild_port_data_collation(&self) -> anyhow::Result<PortDataCollation> {
        let mut port_data_collation = PortDataCollation::new();
        for stat in PortStatistics::query_from_db_all(&self.pool).await? {
            port_data_collation.insert(stat.name.clone(), stat);
        }
        Ok(port_data_collation)
    }

    pub async fn handle_docking_event(
        &self,
        event: &DockingEventApi,
        mut port_data_collation: impl DerefMut<Target = PortDataCollation>,
    ) -> anyhow::Result<DockingEventModel> {
        let model = event.insert_into_db(&self.pool).await?;
        let port = port_data_collation
            .entry(event.port_id.clone())
            .or_insert_with(|| PortStatistics::new(event.port_id.clone()));
        port.handle_docking_event(&self.pool, &model).await?;
        Ok(model)
    }
}
